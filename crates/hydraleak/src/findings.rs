use std::cell::OnceCell;
use std::mem;

use serde_json::Value;

use crate::annotations_in_names::without_the_annotation;
use crate::data_in_names::decode_percents;
use crate::extraction::Unreadable;
use crate::found_value::{Found, FoundValue, ValueKeeper, Values};
use crate::json_in_text::{ClosedTexts, TextInside, TextOpener};
use crate::places::{Place, pick_from_places};
use crate::rules::{KeyNames, KeyReadings, Rule, Rules, Target, ValueShape};
use crate::scripts_without_spaces::has_words_without_spaces;

pub const PATH_OF_THE_ROOT: &str = "";
const MOST_BYTES_OF_NAMES_IN_A_PATH: usize = 10 * 1024;
const MOST_BYTES_OF_PATHS_IN_A_PAGE: usize = 10 * 1024 * 1024;
const MOST_TIMES_THE_SIZE_OF_THE_PAGE: usize = 10;
const BYTES_OF_THE_PAGE_FOR_EACH_FINDING: usize = 2;
const REDACTED_IN_BASE64: &str = "UkVEQUNURUQ=";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Surroundings {
    Data,
    TextOfTheScreen,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OnTheScreen {
    Nothing,
    MessagesOfAForm,
    Everything,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FindingsKept {
    #[default]
    All,
    OnlyTheFirst,
}

struct SeenStep {
    around: Surroundings,
    bytes_to_show: OnceCell<usize>,
}

impl SeenStep {
    fn inside(around: Surroundings) -> Self {
        Self {
            around,
            bytes_to_show: OnceCell::new(),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Finding<'r> {
    pub rule: &'r Rule,
    pub path: Option<String>,
    pub value: Option<Box<FoundValue>>,
}

#[derive(Clone, Copy)]
pub struct Wanted<'r> {
    pub rules: &'r Rules,
    pub values: Values,
}

impl<'r> From<&'r Rules> for Wanted<'r> {
    fn from(rules: &'r Rules) -> Self {
        Self {
            rules,
            values: Values::LeftOut,
        }
    }
}

pub struct PageSearch<'r> {
    rules: &'r Rules,
    values: ValueKeeper,
    path_bytes_left: usize,
    texts: TextOpener,
    closed_texts: ClosedTexts,
    findings_left: usize,
    findings_kept: FindingsKept,
}

impl<'r> PageSearch<'r> {
    #[must_use]
    pub fn new(Wanted { rules, values }: Wanted<'r>, bytes_of_the_page: usize) -> Self {
        let most_bytes = bytes_of_the_page.saturating_mul(MOST_TIMES_THE_SIZE_OF_THE_PAGE);
        Self {
            rules,
            values: ValueKeeper::new(values, most_bytes),
            path_bytes_left: most_bytes.min(MOST_BYTES_OF_PATHS_IN_A_PAGE),
            texts: TextOpener::default(),
            closed_texts: ClosedTexts::default(),
            findings_left: bytes_of_the_page / BYTES_OF_THE_PAGE_FOR_EACH_FINDING,
            findings_kept: FindingsKept::All,
        }
    }

    pub fn take_the_closed_texts(&mut self) -> ClosedTexts {
        mem::take(&mut self.closed_texts)
    }

    pub fn take_the_findings_kept(&mut self) -> FindingsKept {
        mem::take(&mut self.findings_kept)
    }

    pub(crate) fn rules(&self) -> &'r Rules {
        self.rules
    }

    pub fn find_in(
        &mut self,
        content: &Value,
        data_starts_at: &[&[&str]],
    ) -> Result<Vec<Finding<'r>>, Unreadable> {
        self.find(content, data_starts_at, OnTheScreen::Nothing)
    }

    pub(crate) fn find_in_an_answer(
        &mut self,
        content: &Value,
        on_the_screen: OnTheScreen,
    ) -> Result<Vec<Finding<'r>>, Unreadable> {
        self.find(content, &[], on_the_screen)
    }

    fn find(
        &mut self,
        content: &Value,
        data_starts_at: &[&[&str]],
        on_the_screen: OnTheScreen,
    ) -> Result<Vec<Finding<'r>>, Unreadable> {
        let around_the_root = match on_the_screen {
            OnTheScreen::Nothing | OnTheScreen::MessagesOfAForm => Surroundings::Data,
            OnTheScreen::Everything => Surroundings::TextOfTheScreen,
        };
        let rules = self.rules;
        let mut texts = mem::take(&mut self.texts);
        let in_the_root = texts.open(content, 0);
        if let TextInside::NotRead(failure) = in_the_root {
            let path = PATH_OF_THE_ROOT.to_owned();
            self.closed_texts.add(failure, Some(path));
        }
        let mut seen_steps: Vec<SeenStep> = Vec::new();
        let root = in_the_root.json().unwrap_or(content);
        let limit_before = (self.findings_left, self.findings_kept);
        let under_the_root = pick_from_places(root, &mut texts, |place| {
            seen_steps.truncate(place.depth() - 1);
            let around_the_place = seen_steps
                .last()
                .map_or(around_the_root, |step| step.around);
            let around_what_is_inside = look_inside(rules, place, data_starts_at, around_the_place);
            seen_steps.push(SeenStep::inside(around_what_is_inside));
            if let TextInside::NotRead(failure) = *place.inside {
                self.note_a_closed_text(failure, place, &seen_steps);
            }
            let is_a_message = match on_the_screen {
                OnTheScreen::Nothing | OnTheScreen::Everything => false,
                OnTheScreen::MessagesOfAForm => {
                    place.depth() == 1 || place.values().any(is_a_list_of_texts)
                }
            };
            let around = Around {
                the_name: around_the_place,
                the_value: if is_a_message {
                    Surroundings::TextOfTheScreen
                } else {
                    around_what_is_inside
                },
            };
            self.keep_up_to_the_limit(|| find_rules(rules, place, around))
                .into_iter()
                .map(|(rule, found)| Finding {
                    rule,
                    path: self.write_path(place, &seen_steps),
                    value: self.values.keep(found),
                })
                .collect::<Vec<_>>()
        });
        self.texts = texts;
        if under_the_root.is_err() {
            (self.findings_left, self.findings_kept) = limit_before;
        }
        Ok(rules
            .each()
            .filter_map(|rule| match &rule.target {
                Target::Value(shape) => [Some(content), in_the_root.json()]
                    .into_iter()
                    .flatten()
                    .find_map(|value| pick_a_shape(value, Surroundings::Data, shape))
                    .map(|value| (rule, value)),
                Target::Key(_) | Target::KeyWithValue(..) => None,
            })
            .map(|(rule, value)| Finding {
                rule,
                path: Some(PATH_OF_THE_ROOT.to_owned()),
                value: self.values.keep(Found::InTheValue(value)),
            })
            .chain(under_the_root?)
            .collect())
    }

    fn keep_up_to_the_limit<'p>(
        &mut self,
        find: impl FnOnce() -> Vec<(&'r Rule, Found<'p>)>,
    ) -> Vec<(&'r Rule, Found<'p>)> {
        if self.findings_kept == FindingsKept::OnlyTheFirst {
            return Vec::new();
        }
        let mut found = find();
        if found.len() > self.findings_left {
            found.truncate(self.findings_left);
            self.findings_kept = FindingsKept::OnlyTheFirst;
        }
        self.findings_left -= found.len();
        found
    }

    fn note_a_closed_text(&mut self, failure: Unreadable, place: &Place, seen_steps: &[SeenStep]) {
        let path = if self.closed_texts.count == 0 {
            self.write_path(place, seen_steps)
        } else {
            None
        };
        self.closed_texts.add(failure, path);
    }

    fn write_path(&mut self, place: &Place, seen_steps: &[SeenStep]) -> Option<String> {
        if self.path_bytes_left == 0 || place.bytes_of_names() > MOST_BYTES_OF_NAMES_IN_A_PATH {
            return None;
        }
        let path = place.path_showing(|depth, name| {
            let bytes_to_show = &seen_steps[depth].bytes_to_show;
            &name[..*bytes_to_show.get_or_init(|| self.rules.part_to_show(name).len())]
        });
        self.path_bytes_left = self.path_bytes_left.saturating_sub(path.len());
        Some(path)
    }
}

#[derive(Clone, Copy)]
struct Around {
    the_name: Surroundings,
    the_value: Surroundings,
}

fn look_inside(
    rules: &Rules,
    place: &Place,
    data_starts_at: &[&[&str]],
    around_the_place: Surroundings,
) -> Surroundings {
    match place.key() {
        None => Surroundings::Data,
        Some(key)
            if rules.hold_text_of_the_screen(key) && !place.is_on_the_way_to(data_starts_at) =>
        {
            Surroundings::TextOfTheScreen
        }
        Some(_) => around_the_place,
    }
}

fn find_rules<'r, 'p>(
    rules: &'r Rules,
    place: &'p Place,
    around: Around,
) -> Vec<(&'r Rule, Found<'p>)> {
    let Some(key) = place.key() else {
        return rules
            .each()
            .filter_map(|rule| match &rule.target {
                Target::Value(shape) => {
                    let value = pick_a_shape(place.inside.json()?, around.the_value, shape)?;
                    Some((rule, Found::InTheValue(value)))
                }
                Target::Key(_) | Target::KeyWithValue(..) => None,
            })
            .collect();
    };
    let readings = KeyReadings::of(key);
    let decoded_key = decode_percents(key);
    let ways_to_read_the_key = [Some(key), decoded_key.as_deref()];
    let is_named_in = |names: &KeyNames| rules.match_the_key(names, &readings);
    let gives_away = |value: &Value| gives_something_away(value, around.the_value);
    rules
        .each()
        .filter_map(|rule| {
            let found = match &rule.target {
                Target::Key(names) if is_named_in(names) => place
                    .values()
                    .find_map(|value| pick(value, &gives_away))
                    .map(Found::InTheValue),
                Target::Value(shape) => place
                    .values()
                    .find_map(|value| pick_a_shape(value, around.the_value, shape))
                    .map(Found::InTheValue)
                    .or_else(|| {
                        ways_to_read_the_key
                            .into_iter()
                            .flatten()
                            .map(without_the_annotation)
                            .any(|text| has_shape(text, around.the_name, shape))
                            .then_some(Found::InTheName(key))
                    }),
                Target::KeyWithValue(names, shape) if is_named_in(names) => {
                    let is_wanted = |value: &Value| match value.as_str() {
                        Some(text) => has_shape(text, around.the_value, shape),
                        None => shape.accepts(&value.to_string()),
                    };
                    place
                        .values()
                        .find_map(|value| pick(value, &is_wanted))
                        .map(Found::InTheValue)
                }
                Target::Key(_) | Target::KeyWithValue(..) => None,
            };
            Some((rule, found?))
        })
        .collect()
}

fn pick<'v>(value: &'v Value, is_wanted: &impl Fn(&Value) -> bool) -> Option<&'v Value> {
    match value {
        Value::Null | Value::Object(_) => None,
        Value::Array(items) => items.iter().find_map(|item| pick(item, is_wanted)),
        Value::Bool(_) | Value::Number(_) | Value::String(_) => is_wanted(value).then_some(value),
    }
}

fn pick_a_shape<'v>(
    value: &'v Value,
    around: Surroundings,
    shape: &ValueShape,
) -> Option<&'v Value> {
    pick(value, &|value| {
        value
            .as_str()
            .is_some_and(|text| has_shape(text, around, shape))
    })
}

fn is_a_list_of_texts(value: &Value) -> bool {
    value
        .as_array()
        .is_some_and(|items| items.iter().all(Value::is_string))
}

fn has_shape(text: &str, around: Surroundings, shape: &ValueShape) -> bool {
    !(around == Surroundings::TextOfTheScreen && has_no_number(text)) && shape.accepts(text)
}

fn gives_something_away(value: &Value, around: Surroundings) -> bool {
    match value {
        Value::String(text) => !(says_nothing(text) || is_masked(text) || is_label(text, around)),
        Value::Number(number) => ![Some(0.0), Some(1.0)].contains(&number.as_f64()),
        Value::Null | Value::Bool(_) | Value::Object(_) | Value::Array(_) => false,
    }
}

fn says_nothing(text: &str) -> bool {
    [
        "1",
        "true",
        "false",
        "null",
        "undefined",
        "REDACTED",
        "[REDACTED]",
        REDACTED_IN_BASE64,
    ]
    .iter()
    .any(|word| text.trim().eq_ignore_ascii_case(word))
}

fn is_masked(text: &str) -> bool {
    let has_something_to_show = |letter: char| letter.is_alphanumeric() && letter != '0';
    !text.contains(has_something_to_show) || text.contains("***") || text.contains("•••")
}

fn is_label(text: &str, around: Surroundings) -> bool {
    around == Surroundings::TextOfTheScreen
        && (text.trim().contains(char::is_whitespace)
            || has_no_number(text)
            || has_words_without_spaces(text))
}

fn has_no_number(text: &str) -> bool {
    !text.contains(char::is_numeric)
}

#[cfg(test)]
mod tests {
    use base64::Engine;
    use base64::engine::general_purpose::STANDARD;
    use serde_json::{Map, json};

    use super::*;
    use crate::found_value::{KeptValue, NameOrValue};

    const A_LARGE_PAGE: usize = 10 * 1024 * 1024;
    const SHORTEST_SEED: &str = "EXEMPLO2EXEMPLO7";
    const LINE_OF_A_KEY: &str = "Y2hhdmUtZGUtZXhlbXBsby1kby1oeWRyYWxlYWsh";

    fn found_in(content: &Value) -> Vec<(String, String)> {
        let rules = Rules::of_the_project().unwrap();
        PageSearch::new((&rules).into(), A_LARGE_PAGE)
            .find_in(content, &[])
            .unwrap()
            .into_iter()
            .map(|finding| (finding.rule.id.clone(), finding.path.unwrap()))
            .collect()
    }

    fn is_found(content: &Value) -> bool {
        !found_in(content).is_empty()
    }

    fn object(key: String, value: Value) -> Value {
        Value::Object(Map::from_iter([(key, value)]))
    }

    #[test]
    fn a_finding_says_the_rule_and_the_place() {
        let content = json!({"props": {
            "user": {"name": "Ana Exemplo", "password": "a1", "cpf": "529.982.247-25"},
            "accounts": [{"apiToken": "a1"}, {"two_factor_secret": "a1", "token": "a1"}],
        }});
        let found = found_in(&content);
        let found: Vec<_> = found
            .iter()
            .map(|(rule, path)| (rule.as_str(), path.as_str()))
            .collect();
        assert_eq!(
            found,
            [
                ("access-token", "props.accounts[0].apiToken"),
                ("token", "props.accounts[1].token"),
                ("two-factor", "props.accounts[1].two_factor_secret"),
                ("cpf", "props.user.cpf"),
                ("cpf-value", "props.user.cpf"),
                ("password", "props.user.password"),
            ]
        );
    }

    #[test]
    fn a_name_that_is_data_comes_out_as_its_position() {
        let content = json!({
            "clientes": {
                "Zeca": {"password": "a1"},
                "ana@loja.exemplo": {"contas": [{"cpf": "a1", "52998224725": {"cpf": "a1"}}]},
                "bia": {"password": "a1"},
            },
            "password de ana@loja.exemplo": "a1",
        });
        let paths: Vec<_> = found_in(&content)
            .into_iter()
            .map(|(_, path)| path)
            .collect();
        assert_eq!(
            paths,
            [
                "clientes.Zeca.password",
                r#"clientes["…1"]"#,
                r#"clientes["…1"].contas[0]["…0"].cpf"#,
                r#"clientes["…1"].contas[0].cpf"#,
                "clientes.bia.password",
                r#"["…1"]"#,
            ]
        );
    }

    #[test]
    fn the_parameters_in_a_name_come_out_as_its_position() {
        for (name, shown) in [
            (
                "/api/clientes?nome=maria&placa=ABC1D23",
                r#"["/api/clientes…0"]"#,
            ),
            ("https://a.exemplo/b?maria", r#"["https://a.exemplo/b…0"]"#),
            (
                "$inf$/api/clientes?nome=maria",
                r#"["$inf$/api/clientes…0"]"#,
            ),
            (r#"clientes({"nome":"maria silva"})"#, r#"["clientes…0"]"#),
            (r#"Cliente:{"placa":"ABC1D23"}"#, r#"["Cliente…0"]"#),
            (r#"getCliente("maria")"#, r#"["getCliente…0"]"#),
            (
                r#"client:root:conta(nome:"maria"):dono"#,
                r#"["client:root:conta…0"]"#,
            ),
            (r#"@"/api/clientes",#nome:"maria",,"#, r#"["…0"]"#),
            (r#"["clientes",{"nome":"maria"}]"#, r#"["…0"]"#),
            ("/api/clientes?cpf=52998224725", r#"["/api/clientes…0"]"#),
            ("/api/52998224725?nome=maria", r#"["…0"]"#),
            ("https://ana:maria@a.exemplo/b?c=d", r#"["…0"]"#),
            (
                "otpauth://totp/Loja:maria?secret=JBSWY3DPEHPK3PXP",
                r#"["…0"]"#,
            ),
            (
                "/api/maria silva?placa=ABC1D23",
                r#"["/api/maria silva…0"]"#,
            ),
            (r#"#nome completo:"maria","#, r#"["…0"]"#),
            (
                "/api/clientes?email=ana@loja.exemplo",
                r#"["/api/clientes…0"]"#,
            ),
            (
                "https://a.exemplo/b?email=ana@loja.exemplo",
                r#"["https://a.exemplo/b…0"]"#,
            ),
            (
                r#"Cliente:{"email":"ana@loja.exemplo"}"#,
                r#"["Cliente…0"]"#,
            ),
            ("clientes({})@upper", r#"["clientes…0"]"#),
            ("/a?import=/@fs/b", r#"["/a…0"]"#),
            (r#"getCliente("ana@loja.exemplo")"#, r#"["getCliente…0"]"#),
            ("a\u{1b}\\?nome=maria", r#"["a\u{1b}\\…0"]"#),
            ("/api/clientes", r#"["/api/clientes"]"#),
            ("/clientes/{id}", r#"["/clientes/{id}"]"#),
            ("Esqueceu a senha?", r#"["Esqueceu a senha?"]"#),
            ("Cliente:7", r#"["Cliente:7"]"#),
        ] {
            let found = found_in(&object(name.to_owned(), json!({"cpf": "a1"})));
            let (_, path) = found.last().unwrap();
            assert_eq!(*path, format!("{shown}.cpf"), "{name}");
        }
    }

    #[test]
    fn a_key_of_a_provider_inside_a_name_never_is_in_the_path() {
        let stripe = ["sk", "_live_", "exemploinventado"].concat();
        let aws = ["AK", "IA", "EXEMPLOINVENTADO"].concat();
        for key in [stripe, aws] {
            for (name, shown) in [
                (key.clone(), r#"["…0"]"#),
                (format!("cache:{key}"), r#"["…0"]"#),
                (format!("cache%3A{key}%2Fuso"), r#"["…0"]"#),
                (format!("{key}.json"), r#"["…0"]"#),
                (format!("/v1/chaves/{key}/uso"), r#"["…0"]"#),
                (format!("/v1/chave-{key}?nome=maria"), r#"["…0"]"#),
                (format!("https://{key}.loja.exemplo/v1"), r#"["…0"]"#),
                (format!("/v1/clientes?chave={key}"), r#"["/v1/clientes…0"]"#),
                (format!(r#"chaves({{"id":"{key}"}})"#), r#"["chaves…0"]"#),
            ] {
                let found = found_in(&object(name, json!({"cpf": "a1"})));
                assert_eq!(found.last().unwrap().1, format!("{shown}.cpf"));
            }
        }
    }

    #[test]
    fn a_name_cut_inside_an_email_or_a_password_is_hidden_whole() {
        for name in [
            r#"https://ana:flamengo@a.exemplo/b?filtro={"a":"b"}"#,
            r#"/api/ana.souza@loja.exemplo?filtro={"a":"b"}"#,
            "client:ana.souza@loja.exemplo:pedidos(first:10)",
            r#"ana.souza@loja.exemplo("x")"#,
            "ana.souza?@loja.exemplo",
            "ana:flamengo?@loja.exemplo",
            "ana:flamengo?%40loja.exemplo",
            "ana:flamengo?a=1@loja.exemplo",
            "ana%3Aflamengo?a=1@loja.exemplo",
            "ana:flamengo?(@loja.exemplo",
            "ana:flamengo?a=/@loja.exemplo",
            "clientes?/@a,ana@loja.exemplo",
            "postgres://ana:flamengo?1@db.exemplo/loja",
            "postgres://ana:flamengo?a=1@db.exemplo/loja",
            "redis://:flamengo(1@db.exemplo?a=1",
        ] {
            let found = found_in(&object(name.to_owned(), json!({"cpf": "a1"})));
            assert_eq!(found.last().unwrap().1, r#"["…0"].cpf"#, "{name}");
        }
    }

    #[test]
    fn two_queries_of_the_same_name_have_two_paths() {
        let content = json!({
            r#"clientes({"nome":"ana"})"#: {"cpf": "a1"},
            r#"clientes({"nome":"bia"})"#: {"cpf": "a1"},
            "clientes…0": {"cpf": "a1"},
            "clientes…1": {"cpf": "a1"},
        });
        let paths: Vec<_> = found_in(&content)
            .into_iter()
            .map(|(_, path)| path)
            .collect();
        assert_eq!(
            paths,
            [
                r#"["clientes…0"].cpf"#,
                r#"["clientes…1"].cpf"#,
                r#"["clientes\u{2026}0"].cpf"#,
                r#"["clientes\u{2026}1"].cpf"#,
            ]
        );
    }

    #[test]
    fn a_thousand_clients_under_their_email_give_a_thousand_places() {
        let clients: Map<_, _> = (0..1000)
            .map(|number| (format!("ana{number:03}@loja.exemplo"), json!({"cpf": "a1"})))
            .collect();
        let paths: Vec<_> = found_in(&json!({ "clientes": clients }))
            .into_iter()
            .map(|(_, path)| path)
            .collect();
        let expected: Vec<_> = (0..1000)
            .map(|position| format!(r#"clientes["…{position}"]"#))
            .flat_map(|client| [client.clone(), format!("{client}.cpf")])
            .collect();
        assert_eq!(paths, expected);
    }

    #[test]
    fn a_place_that_two_rules_match_gives_two_findings() {
        let found = found_in(&json!({"private_key_file_password": "a1"}));
        let rules: Vec<_> = found.iter().map(|(rule, _)| rule.as_str()).collect();
        assert_eq!(rules, ["password", "secret"]);
    }

    #[test]
    fn a_value_that_gives_nothing_away_is_not_a_finding() {
        for value in [
            json!(null),
            json!(true),
            json!(false),
            json!(0),
            json!(0.0),
            json!(1),
            json!(""),
            json!("  "),
            json!("-"),
            json!("0"),
            json!("1"),
            json!(" True "),
            json!("false"),
            json!("NULL"),
            json!("undefined"),
            json!(["undefined"]),
            json!("********"),
            json!("••••••"),
            json!("000.000.000-00"),
            json!("***.982.247-**"),
            json!("ab•••yz"),
            json!([]),
            json!({}),
            json!([null, "", 0]),
            json!([[], [null, "", 0]]),
            json!([{"name": "a1"}]),
            json!({"value": "a1"}),
        ] {
            assert!(!is_found(&json!({"password": value})), "{value}");
        }
    }

    #[test]
    fn a_secret_the_server_replaced_by_a_mark_is_not_a_finding_and_the_secret_is() {
        for mark in [
            "REDACTED",
            "[REDACTED]",
            "[Redacted]",
            " redacted\n",
            "UkVEQUNURUQ=",
        ] {
            for key in ["passwordHash", "access_token", "client_secret", "cpf"] {
                let alone = object(key.to_owned(), json!(mark));
                let in_a_list = object(key.to_owned(), json!([mark, null]));
                assert!(!is_found(&alone), "{key}: {mark:?}");
                assert!(!is_found(&in_a_list), "{key}: {mark:?} in a list");
            }
        }
        for given_away in [
            json!("REDACTED1"),
            json!("[REDACTED] a1"),
            json!("[FILTERED]"),
            json!("<redacted>"),
            json!("hidden"),
            json!("xxxxx"),
            json!("UkVEQUNURUQ"),
            json!("fakeHash:salt=a1:password=REDACTED"),
            json!(["REDACTED", "a1"]),
        ] {
            assert!(
                is_found(&json!({ "passwordHash": given_away })),
                "{given_away}"
            );
        }
    }

    #[test]
    fn a_field_the_application_hid_with_superjson_is_not_a_finding() {
        let page = json!({
            "json": {"user": {"name": "Ana", "password": null, "remember_token": null}},
            "meta": {"values": {
                "user.password": ["undefined"],
                "user.remember_token": ["undefined"]
            }}
        });
        assert_eq!(found_in(&page), []);
    }

    #[test]
    fn a_value_that_gives_something_away_is_a_finding() {
        for value in [
            json!("$2y$12$exemplo"),
            json!("flamengo"),
            json!("undefined1"),
            json!("Senha"),
            json!("minha senha"),
            json!("10"),
            json!("a"),
            json!("a**b"),
            json!(123_456),
            json!(-1),
            json!(0.5),
            json!(["a1", "b2"]),
            json!([null, 7]),
            json!([["a1", "b2"], ["c3"]]),
        ] {
            assert!(is_found(&json!({"password": value})), "{value}");
        }
    }

    #[test]
    fn the_flag_of_an_administrator_is_a_finding_only_when_it_is_on() {
        for value in [
            json!(true),
            json!(1),
            json!("1"),
            json!("true"),
            json!(" true\n"),
            json!([true]),
            json!([false, [1]]),
        ] {
            assert_eq!(
                found_in(&json!({"is_admin": value})),
                [("admin-flag".to_owned(), "is_admin".to_owned())],
                "{value}"
            );
        }
        for value in [
            json!(false),
            json!(0),
            json!("0"),
            json!("false"),
            json!(""),
            json!(null),
            json!(2),
            json!(1.5),
            json!("10"),
            json!("sim"),
            json!("yes"),
            json!("N"),
            json!([]),
            json!([false, 0, null]),
            json!([{"value": true}]),
            json!({"value": true}),
        ] {
            assert!(!is_found(&json!({"is_admin": value})), "{value}");
        }
    }

    #[test]
    fn the_flag_of_an_administrator_is_found_anywhere_in_the_page() {
        let content = json!({
            "auth": {"user": {"name": "Ana", "isAdmin": true}},
            "by_id": {"7": {"is_superuser": 1}},
            "profile": {"SUPERADMIN": true},
            "users": {"data": [{"is_admin": false}, {"is_admin": true}]},
        });
        let paths: Vec<_> = found_in(&content)
            .into_iter()
            .map(|(_, path)| path)
            .collect();
        assert_eq!(
            paths,
            [
                "auth.user.isAdmin",
                "by_id[\"7\"].is_superuser",
                "profile.SUPERADMIN",
                "users.data[1].is_admin",
            ]
        );
    }

    #[test]
    fn a_word_that_explains_the_name_silences_the_rules_of_name() {
        for key in ["password_reset_url", "totpSecretUri", "access_token_type"] {
            assert!(!is_found(&object(key.to_owned(), json!("a1"))), "{key}");
        }
    }

    #[test]
    fn the_number_of_a_token_is_not_a_finding() {
        for key in [
            "api_token_id",
            "apiTokenIdBeingDeleted",
            "personal_access_token_id",
            "refreshTokenId",
            "password_reset_token_id",
        ] {
            for value in [json!(7), json!("0b9f2c1e-7d1a-4e5b-9a53-3c1f8e2d7a60")] {
                assert!(!is_found(&object(key.to_owned(), value)), "{key}");
            }
        }
    }

    #[test]
    fn each_secret_is_a_finding_of_its_own_rule_and_the_field_beside_it_is_not() {
        let content = json!({
            "flash": {"plainTextToken": "a1"},
            "mux": {"tokenId": "a1", "tokenSecret": "a1"},
            "setup": {"manualSetupKey": "A1", "qrCodeSvg": "<svg></svg>"},
        });
        let found = found_in(&content);
        let found: Vec<_> = found
            .iter()
            .map(|(rule, path)| (rule.as_str(), path.as_str()))
            .collect();
        assert_eq!(
            found,
            [
                ("access-token", "flash.plainTextToken"),
                ("secret", "mux.tokenSecret"),
                ("two-factor", "setup.manualSetupKey"),
            ]
        );
    }

    #[test]
    fn the_address_of_a_secret_is_not_a_finding() {
        for key in [
            "tokenSecretArn",
            "access_token_secret_arn",
            "db_password_secret_arn",
            "totp_secret_arn",
        ] {
            let address = json!("arn:aws:secretsmanager:us-east-1:123456789012:secret:exemplo");
            assert!(!is_found(&object(key.to_owned(), address)), "{key}");
        }
    }

    #[test]
    fn the_identifier_of_a_key_is_not_a_finding_and_the_key_beside_it_is() {
        for key in ["private_key", "encryption_key"] {
            let mut content = object(key.to_owned(), json!("a1"));
            content[format!("{key}_id")] = json!("a2");
            assert_eq!(found_in(&content), [("secret".to_owned(), key.to_owned())]);
        }
    }

    #[test]
    fn where_a_token_is_in_an_answer_is_not_a_finding_and_the_token_is() {
        let content = json!({
            "signInResponseRefreshTokenPointer": "/refreshToken",
            "accessTokenPointer": "/access_token",
            "refreshToken": "a1",
        });
        assert_eq!(
            found_in(&content),
            [("access-token".to_owned(), "refreshToken".to_owned())]
        );
    }

    #[test]
    fn what_a_login_provider_supports_is_not_a_finding_and_the_token_is() {
        let content = json!({
            "issuer": "https://conta.loja.exemplo",
            "id_token_signing_alg_values_supported": ["RS256"],
            "id_token_encryption_alg_values_supported": ["RSA-OAEP"],
            "id_token_encryption_enc_values_supported": ["A256GCM"],
            "id_token_types_supported": ["subject_signed_id_token"],
            "id_token": "a1",
            "supportedLoginPassword": "a1",
        });
        assert_eq!(
            found_in(&content),
            [
                ("access-token".to_owned(), "id_token".to_owned()),
                ("password".to_owned(), "supportedLoginPassword".to_owned()),
            ]
        );
    }

    fn pem(label: &str, content: &str) -> String {
        format!("-----BEGIN {label}-----\n{content}\n-----END {label}-----\n")
    }

    fn rules_in(value: &str) -> Vec<String> {
        rules_that_find(&json!({ "signer": value }))
    }

    #[test]
    fn a_private_key_is_found_by_its_shape_however_it_is_written() {
        let other_block = pem("CERTIFICATE", LINE_OF_A_KEY);
        let old_format = format!(
            "Proc-Type: 4,ENCRYPTED\nDEK-Info: AES-128-CBC,{}\n\n{LINE_OF_A_KEY}",
            "0A".repeat(16)
        );
        for (label, content) in [
            ("PRIVATE KEY", LINE_OF_A_KEY),
            ("RSA PRIVATE KEY", LINE_OF_A_KEY),
            ("RSA PRIVATE KEY", &old_format),
            ("EC PRIVATE KEY", LINE_OF_A_KEY),
            ("OPENSSH PRIVATE KEY", LINE_OF_A_KEY),
            ("ENCRYPTED PRIVATE KEY", LINE_OF_A_KEY),
            ("PGP PRIVATE KEY BLOCK", LINE_OF_A_KEY),
        ] {
            let key = pem(label, content);
            for (way, written) in [
                ("as it is", key.clone()),
                ("CRLF", key.replace('\n', "\r\n")),
                ("indented", key.replace('\n', "\n\t  ")),
                ("escaped LF", key.replace('\n', r"\n")),
                ("escaped CRLF", key.replace('\n', r"\r\n")),
                ("spaces", key.replace('\n', " ")),
                ("one line", key.replace('\n', "")),
                ("double quotes", format!("\"{}\"", key.trim())),
                ("quotes and comma", format!("'{}',", key.trim())),
                ("after another block", format!("{other_block}{key}")),
                ("before another block", format!("{key}{other_block}")),
                ("cut", key.split("-----END").next().unwrap().to_owned()),
            ] {
                assert_eq!(rules_in(&written), ["private-key-value"], "{label}, {way}");
            }
        }
    }

    #[test]
    fn a_private_key_is_found_when_the_whole_of_it_is_in_base64() {
        let two_lines = format!("{LINE_OF_A_KEY}\n{LINE_OF_A_KEY}");
        for before in [
            "",
            &pem("EC PARAMETERS", "BggqhkjOPQMBBw=="),
            &pem("CERTIFICATE", &two_lines),
        ] {
            for label in [
                "PRIVATE KEY",
                "RSA PRIVATE KEY",
                "DSA PRIVATE KEY",
                "EC PRIVATE KEY",
                "OPENSSH PRIVATE KEY",
                "ENCRYPTED PRIVATE KEY",
                "PGP PRIVATE KEY BLOCK",
            ] {
                let encoded = STANDARD.encode(format!("{before}{}", pem(label, &two_lines)));
                let (almost_all, last_line) = encoded.split_at(encoded.len() - 20);
                for written in [
                    format!("{almost_all}\n{last_line}\n"),
                    format!("\"{encoded}\""),
                    encoded,
                ] {
                    assert_eq!(rules_in(&written), ["private-key-value"], "{label}");
                }
            }
        }
    }

    #[test]
    fn what_only_looks_like_a_private_key_is_not_a_finding() {
        let first_line = pem("PRIVATE KEY", "").lines().next().unwrap().to_owned();
        for value in [
            pem("PUBLIC KEY", LINE_OF_A_KEY),
            pem("CERTIFICATE", LINE_OF_A_KEY),
            pem("PRIVATE KEY", ""),
            pem("PRIVATE KEY", "..."),
            pem("PRIVATE KEY", "YOUR_PRIVATE_KEY"),
            pem("PRIVATE KEY", "[REDACTED]"),
            pem("PRIVATE KEY", &LINE_OF_A_KEY[1..]),
            format!("Cole a chave, que começa por {first_line}"),
            format!("Exemplo: {}", pem("PRIVATE KEY", LINE_OF_A_KEY)),
            STANDARD.encode(pem("PUBLIC KEY", LINE_OF_A_KEY)),
            STANDARD.encode(&first_line),
            STANDARD.encode(pem("PRIVATE KEY", "YOUR_PRIVATE_KEY_GOES_HERE")),
            first_line,
        ] {
            assert!(rules_in(&value).is_empty(), "{value:?}");
        }
    }

    #[test]
    fn the_shape_of_a_private_key_counts_where_the_name_is_silent() {
        let key = pem("PRIVATE KEY", LINE_OF_A_KEY);
        let content = json!({
            "errors": {"signer": key},
            "private_key": key,
            "private_key_id": key,
        });
        let found = found_in(&content);
        let found: Vec<_> = found
            .iter()
            .map(|(rule, path)| (rule.as_str(), path.as_str()))
            .collect();
        assert_eq!(
            found,
            [
                ("private-key-value", "errors.signer"),
                ("secret", "private_key"),
                ("private-key-value", "private_key"),
                ("private-key-value", "private_key_id"),
            ]
        );
    }

    fn setup_address() -> String {
        format!("otpauth://totp/Loja:ana@loja.exemplo?secret={SHORTEST_SEED}&issuer=Loja&digits=6")
    }

    fn encode(text: &str) -> String {
        [
            (':', "%3A"),
            ('/', "%2F"),
            ('?', "%3F"),
            ('=', "%3D"),
            ('&', "%26"),
        ]
        .into_iter()
        .fold(text.to_owned(), |text, (sign, code)| {
            text.replace(sign, code)
        })
    }

    #[test]
    fn the_address_that_sets_up_the_second_factor_is_found_however_it_is_written() {
        let address = setup_address();
        let encoded = encode(&address);
        for (way, written) in [
            ("as it is", address.clone()),
            ("hotp", address.replace("totp", "hotp")),
            (
                "other parameters first",
                format!("otpauth://totp/Loja:ana?issuer=Loja&secret={SHORTEST_SEED}"),
            ),
            ("space in the label", address.replace("Loja:", "Loja Boa:")),
            (
                "lowercase",
                address.replace(SHORTEST_SEED, &SHORTEST_SEED.to_lowercase()),
            ),
            ("HTML entities", address.replace('&', "&amp;")),
            ("quotes", format!("\"{address}\"")),
            ("text after it", format!("{address} e cole no aplicativo")),
            ("encoded", encoded.clone()),
            (
                "encoded in lowercase",
                encoded
                    .replace("%3A", "%3a")
                    .replace("%2F", "%2f")
                    .replace("%3D", "%3d"),
            ),
            ("all encoded but the slashes", encoded.replace("%2F", "/")),
            ("only the slashes encoded", address.replace('/', "%2F")),
            (
                "link of an image",
                format!("https://qr.exemplo/?chld=M|0&data={encoded}"),
            ),
        ] {
            assert_eq!(rules_in(&written), ["two-factor-value"], "{way}");
        }
    }

    #[test]
    fn what_only_looks_like_the_address_of_the_second_factor_is_not_a_finding() {
        let address = setup_address();
        for (way, value) in [
            (
                "nothing to generate codes with",
                "otpauth://totp/Loja:ana?issuer=Loja".to_owned(),
            ),
            ("fifteen letters", address.replace("EXEMPLO7&", "EXEMPLO&")),
            (
                "digits that base32 does not have",
                address.replace(SHORTEST_SEED, "EXEMPLO1EXEMPLO8"),
            ),
            ("dots", address.replace(SHORTEST_SEED, "...")),
            (
                "words with underscores",
                address.replace(SHORTEST_SEED, "YOUR_SECRET_KEY_HERE"),
            ),
            ("masked", address.replace(SHORTEST_SEED, &"*".repeat(16))),
            ("text before it", format!("Copie: {address}")),
            (
                "another address",
                format!("https://loja.exemplo/?secret={SHORTEST_SEED}"),
            ),
            (
                "page about it",
                "https://loja.exemplo/ajuda?tema=otpauth".to_owned(),
            ),
        ] {
            assert!(rules_in(&value).is_empty(), "{way}");
        }
    }

    #[test]
    fn the_address_of_the_second_factor_counts_where_the_name_is_silent() {
        let address = setup_address();
        let content = json!({
            "errors": {"qr": address},
            "totp_secret_uri": address,
            "two_factor_secret": address,
        });
        let found = found_in(&content);
        let found: Vec<_> = found
            .iter()
            .map(|(rule, path)| (rule.as_str(), path.as_str()))
            .collect();
        assert_eq!(
            found,
            [
                ("two-factor-value", "errors.qr"),
                ("two-factor-value", "totp_secret_uri"),
                ("two-factor", "two_factor_secret"),
                ("two-factor-value", "two_factor_secret"),
            ]
        );
    }

    #[test]
    fn a_name_that_only_looks_like_the_flag_is_not_a_finding() {
        for key in [
            "admin",
            "isAdminRoute",
            "is_admin_panel",
            "is_admin_url",
            "site_admin",
            "enforce_admins",
            "can_admin_group",
            "show_in_admin_bar",
            "administrator",
        ] {
            assert!(!is_found(&object(key.to_owned(), json!(true))), "{key}");
        }
    }

    #[test]
    fn only_the_flag_counts_true_and_one() {
        for key in [
            "password",
            "api_token",
            "token",
            "secret",
            "two_factor_secret",
            "cpf",
        ] {
            for value in [json!(true), json!(1), json!("1"), json!("true")] {
                assert!(
                    !is_found(&object(key.to_owned(), value.clone())),
                    "{key}: {value}"
                );
            }
        }
    }

    #[test]
    fn a_number_only_has_a_shape_when_the_rule_also_names_the_key() {
        let rules = |names: &str| {
            let (found, ignored) = if names.is_empty() {
                ("['7']", "['8']")
            } else {
                ("[{code: 7}]", "[{code: 8}]")
            };
            Rules::read(&format!(
                "
version: 1
interface_text: []
unless_words: []
rules:
  - id: seven
    severity: low
    description: Um sete.
    value_patterns: ['7']
    {names}
    examples:
      found: {found}
      ignored: {ignored}
"
            ))
            .unwrap()
        };
        let count = |rules: &Rules, value: Value| {
            let content = json!({"code": value});
            PageSearch::new(rules.into(), A_LARGE_PAGE)
                .find_in(&content, &[])
                .unwrap()
                .len()
        };
        let (of_value, of_both) = (rules(""), rules("whole_keys: [code]"));
        assert_eq!(count(&of_value, json!("7")), 1);
        assert_eq!(count(&of_value, json!(7)), 0);
        assert_eq!(count(&of_both, json!("7")), 1);
        assert_eq!(count(&of_both, json!(7)), 1);
    }

    #[test]
    fn under_a_label_the_flag_is_silent_only_when_it_is_a_word() {
        let under = |value: Value| json!({"translations": {"is_admin": value}});
        assert!(is_found(&under(json!(true))));
        assert!(is_found(&under(json!("1"))));
        assert!(!is_found(&under(json!("true"))));
    }

    #[test]
    fn the_keys_inside_an_object_are_looked_at_one_by_one() {
        let content = json!({"password": {"label": "Senha", "token": "a1"}});
        assert_eq!(
            found_in(&content),
            [("token".to_owned(), "password.token".to_owned())]
        );
        let content = json!({"password": [{"cpf": "52998224725"}]});
        assert_eq!(
            found_in(&content),
            [("cpf".to_owned(), "password[0].cpf".to_owned())]
        );
    }

    #[test]
    fn a_label_of_the_screen_is_not_a_finding() {
        for content in [
            json!({"translations": {"login": {"password": "Senha"}}}),
            json!({"_nextI18Next": {"store": {"pt": {"senha": "Digite a senha de 8 letras"}}}}),
            json!({"errors": {"password": ["A senha está errada."], "cpf": "Obrigatório"}}),
            json!({"messages": {"Login": {"password": "Passwort"}}}),
            json!({"password_label": "Senha"}),
            json!({"placeholders": {"cpf": "cpf do titular"}}),
        ] {
            assert!(!is_found(&content), "{content}");
        }
    }

    #[test]
    fn each_of_these_keys_holds_text_of_the_screen() {
        for key in [
            "translation",
            "translations",
            "i18n",
            "i18next",
            "lang",
            "locale",
            "locales",
            "dictionary",
            "textos",
            "messages",
            "label",
            "labels",
            "placeholder",
            "placeholders",
            "error",
            "errors",
            "validation",
        ] {
            assert!(
                !is_found(&object(key.to_owned(), json!({"password": "Senha"}))),
                "{key}"
            );
        }
    }

    #[test]
    fn a_name_with_a_space_or_an_email_does_not_make_text_of_the_screen() {
        let under = |name: &str, value: Value| {
            rules_that_find(&json!({"clientes": object(name.to_owned(), value)}))
        };
        for name in [
            "Ana Lang",
            " Ana\u{a0}Lang ",
            "Ana%20Lang",
            "ana.lang@loja.exemplo",
            "ana.lang%40loja.exemplo",
            "user:ana_lang@loja",
        ] {
            let found = under(name, json!({"password": "flamengo"}));
            assert!(found.contains(&"password".to_owned()), "{name}");
            let found = under(name, json!({"contato": "bia@loja.exemplo"}));
            assert!(found.contains(&"email-value".to_owned()), "{name}");
            let found = under(name, json!("bia@loja.exemplo"));
            assert!(found.contains(&"email-value".to_owned()), "{name}");
        }
        for name in [
            "lang",
            " lang ",
            "ana_lang",
            "ana.lang",
            "AnaLang",
            "100%lang",
            "pageI18nKeys",
            "translations-1735516800",
            "pacotes/@lang",
        ] {
            assert_eq!(
                under(name, json!({"password": "flamengo"})),
                [""; 0],
                "{name}"
            );
        }
    }

    #[test]
    fn the_parameters_in_a_name_do_not_make_text_of_the_screen() {
        let under = |name: &str| {
            let customer = json!({"password": "flamengo", "contato": "bia@loja.exemplo"});
            rules_that_find(&object(name.to_owned(), customer))
        };
        for name in [
            r#"clientes({"lang":"pt"})"#,
            r#"clientes({"messages":true})"#,
            r#"clientes({"tipo":"i18n"})"#,
            r#"clientes:{"locale":"pt"}"#,
            r#"clientes(lang:"pt")"#,
            "clientes(messages:true)",
            r#"getClientes("lang")"#,
            r#"["clientes",{"lang":"pt"}]"#,
            r#"@"/api/clientes",#lang:"pt",,"#,
            r#"#url:"/api/clientes",lang:"pt","#,
            "/api/clientes?locale=pt",
            "api/clientes?locale=pt",
            "$inf$/api/clientes?locale=pt&page=1",
            "#messages:true,page:1,",
            "@7,#lang:null,,",
            r#"messages({"autor":"Ana Exemplo"})"#,
        ] {
            assert_eq!(under(name), ["email-value", "password"], "{name}");
        }
        for name in [
            r#"messages({"lang":"pt"})"#,
            r#"getLabels("clientes")"#,
            r#"labels(tela:"clientes")"#,
            r#"errors:{"tela":"clientes"}"#,
            "translations?lang=pt",
            "/api/translations?page=1",
        ] {
            assert_eq!(under(name), [""; 0], "{name}");
        }
    }

    #[test]
    fn the_parameters_in_a_name_do_not_turn_a_rule_off() {
        for (name, value, rule) in [
            (r#"password({"type":"hash"})"#, json!("a1"), "password"),
            ("password?name=a", json!("a1"), "password"),
            (r#"accessToken(name:"app")"#, json!("a1"), "access-token"),
            (r#"token({"app":"a"})"#, json!("a1"), "token"),
            (r#"token:{"app":"a"}"#, json!("a1"), "token"),
            (r#"isAdmin({"name":"a"})"#, json!(true), "admin-flag"),
            ("token({})", json!("a1"), "token"),
            (r#"nome({"senha":"a1"})"#, json!("Ana"), "password"),
        ] {
            let found = rules_that_find(&object(name.to_owned(), value));
            assert_eq!(found, [rule], "{name}");
        }
        for name in [
            r#"password_type({"app":"a"})"#,
            r#"total({"campo":"password_changed"})"#,
            "/forgot-password?name=a",
        ] {
            let found = rules_that_find(&object(name.to_owned(), json!("a1")));
            assert_eq!(found, [""; 0], "{name}");
        }
    }

    #[test]
    fn the_name_of_a_person_under_text_of_the_screen_is_still_text_of_the_screen() {
        for name in ["Ana Lang", "Error messages", "Password error"] {
            for value in [json!({"password": "Senha"}), json!("Senha")] {
                let content = json!({"translations": object(name.to_owned(), value)});
                assert!(!is_found(&content), "{content}");
            }
        }
    }

    #[test]
    fn a_message_of_a_script_without_spaces_is_a_label_even_with_a_number() {
        for message in [
            "パスワードは8文字以上にしてください。",
            "8ｶﾞﾂ",
            "无效8",
            "密碼至少８位",
            "รหัสผ่านต้องมีอย่างน้อย8ตัว",
            "ຢ່າງໜ້ອຍ8ຕົວ",
            "យ៉ាងហោចណាស់8តួ",
            "အနည်းဆုံး8လုံး",
        ] {
            assert!(
                !is_found(&json!({"errors": {"password": message}})),
                "{message}"
            );
            assert!(is_found(&json!({"password": message})), "{message}");
        }
    }

    #[test]
    fn a_password_without_two_of_those_letters_under_a_label_is_still_a_finding() {
        for password in [
            "inventada-1",
            "açaí81",
            "пароль81",
            "κωδικός81",
            "비밀81",
            "๑๒๓๔",
            "８１",
            "Senha1龯",
        ] {
            assert!(
                is_found(&json!({"errors": {"password": password}})),
                "{password}"
            );
        }
    }

    #[test]
    fn a_leak_under_a_label_is_still_a_finding() {
        for content in [
            json!({"translations": {"login": {"password": "$2y$12$exemplo"}}}),
            json!({"errors": {"user": {"remember_token": "a1b2"}}}),
            json!({"messages": [{"user": {"password": "flamengo"}}]}),
            json!({"messages": [{"user": {"password": "minha senha secreta"}}]}),
            json!({"errors": {"cpf": 52_998_224_725_u64}}),
            json!({"fields": {"password": "flamengo"}}),
        ] {
            assert!(is_found(&content), "{content}");
        }
    }

    #[test]
    fn the_label_ends_where_its_object_ends() {
        let content = json!({"a": {"errors": {"b": {"password": "Senha"}}, "password": "flamengo"}, "password": "flamengo"});
        let paths: Vec<_> = found_in(&content)
            .into_iter()
            .map(|(_, path)| path)
            .collect();
        assert_eq!(paths, ["a.password", "password"]);
    }

    fn rules_that_find(content: &Value) -> Vec<String> {
        found_in(content)
            .into_iter()
            .map(|(rule, _)| rule)
            .collect()
    }

    const HASH: &str = "$2y$12$KzOTNyrnp2V2ZiIpxTLHreZzhwCizqA.YeIuDy0Nm7f/dWABlQXoS";
    const JWT: &str = "eyJhbGciOiJub25lIn0.eyJzdWIiOiI3In0.";

    #[test]
    fn a_value_with_a_known_shape_is_found_under_any_key() {
        for (value, rule) in [
            (HASH, "password-hash-value"),
            (JWT, "jwt-value"),
            ("529.982.247-25", "cpf-value"),
            ("ana@loja.exemplo", "email-value"),
            (" \t\r\nana@loja.exemplo\n", "email-value"),
        ] {
            for key in ["document", "user_name", "password_hint", "", "campo"] {
                let content = json!({"props": object(key.to_owned(), json!(value))});
                assert!(
                    rules_that_find(&content).contains(&rule.to_owned()),
                    "{key}: {value}"
                );
            }
        }
    }

    #[test]
    fn a_key_of_a_provider_is_found_under_any_key_in_each_form() {
        let letters = "exemploinventado".repeat(8);
        let capitals = letters[..16].to_uppercase();
        let jwt = format!("ghs_1234567_{JWT}{}", &letters[..36]);
        for (value, rule) in [
            (format!("sk_live_{}", &letters[..24]), "stripe-key-value"),
            (format!("sk_live_{}", &letters[..99]), "stripe-key-value"),
            (format!("rk_live_{}", &letters[..24]), "stripe-key-value"),
            (
                format!("sk_org_live_{}", &letters[..24]),
                "stripe-key-value",
            ),
            (format!("ghp_{}", &letters[..36]), "github-token-value"),
            (format!("gho_{}", &letters[..36]), "github-token-value"),
            (format!("ghu_{}", &letters[..36]), "github-token-value"),
            (format!("ghr_{}", &letters[..76]), "github-token-value"),
            (format!("ghs_{}", &letters[..36]), "github-token-value"),
            (jwt, "github-token-value"),
            (
                format!("github_pat_{}_{}", &letters[..22], &letters[..59]),
                "github-token-value",
            ),
            (format!("AKIA{capitals}"), "aws-key-id-value"),
            (format!("ASIA{capitals}"), "aws-key-id-value"),
        ] {
            for key in ["campo", "key_name", ""] {
                let content = json!({"props": object(key.to_owned(), json!(value))});
                assert_eq!(rules_that_find(&content), [rule], "{key}: {value}");
            }
        }
    }

    #[test]
    fn what_only_looks_like_a_key_of_a_provider_is_not_found() {
        let letters = "exemploinventado".repeat(8);
        let capitals = letters[..16].to_uppercase();
        for value in [
            format!("pk_live_{}", &letters[..24]),
            format!("sk_test_{}", &letters[..24]),
            format!("sk_live_{}", &letters[..15]),
            "sk_live_YOUR_SECRET_KEY_GOES_HERE".to_owned(),
            format!("Chave: sk_live_{}", &letters[..24]),
            format!("ghp_{}", &letters[..35]),
            format!("ghx_{}", &letters[..36]),
            "ghp_your_personal_access_token_goes_right_here".to_owned(),
            "ghs_your_installation_access_token_goes_right_here".to_owned(),
            format!("ghs_1234567_{}.{}.a", &letters[..36], &letters[..36]),
            format!("ghs_{}", ".".repeat(36)),
            "github_pat_your_token_here_replace_it_with_a_real_one".to_owned(),
            format!("AKIA{}", &capitals[..15]),
            format!("AKIA{capitals}S"),
            format!("AKIA{}", &letters[..16]),
            format!("akia{}", &letters[..16]),
            format!("AIDA{capitals}"),
        ] {
            let content = json!({"props": {"campo": value}});
            assert!(rules_that_find(&content).is_empty(), "{value}");
        }
    }

    #[test]
    fn an_address_with_a_password_is_found_with_any_scheme_and_under_any_key() {
        for address in [
            "postgres://loja:inventada-1@banco.exemplo/loja",
            "postgresql+psycopg2://loja:inventada-1@banco.exemplo:5432/loja?sslmode=require",
            "mongodb+srv://loja:inventada-1@banco.exemplo",
            "mongodb://loja:inventada-1@a.exemplo:27017,b.exemplo:27017/loja?replicaSet=c",
            "redis://:inventada-1@cache.exemplo:6379",
            "jdbc:mysql://loja:inventada-1@banco.exemplo/loja",
            "https://ana:inventada-1@api.loja.exemplo/v1",
            "smtp://ana@loja.exemplo:inventada-1@smtp.exemplo:587",
            "smtp://ana%40loja.exemplo:p%40ss@smtp.exemplo",
            "amqp://loja:p@ss:1^2|3@[2001:db8::1]:5672",
            "redis://:*1@cache.exemplo",
            "redis://:a:b^c|d@cache.exemplo",
            "mysql://loja:Inventada@123!@banco.exemplo",
            "redis://:1234@[2001:db8::1]:6379",
            "postgres://loja:Inventada#1@banco.exemplo/loja",
            "postgres://loja:inventada?1@banco.exemplo/loja",
            "postgresql://loja:inventada-1@/loja?host=/var/run/postgresql",
            "postgresql://loja:inventada-1@%2Fvar%2Frun%2Fpostgresql/loja",
            "mysqlx://loja:inventada-1@[(address=a.exemplo:1111),(address=b.exemplo:2222)]",
            "oracle://loja:inventada-1@(DESCRIPTION=(ADDRESS=(HOST=a)))",
            "sqs://chave:inventada-1@",
            "sqlserver://loja:inventada-1@banco.exemplo;database=loja",
            "https://ana:inventada-1@loja.exemplo?pagina=1",
            "https://ana:inventada-1@loja.exemplo#inicio",
            "jdbc:mysql:loadbalance://loja:inventada-1@a.exemplo,b.exemplo/loja",
            "r2dbc:postgresql://loja:inventada-1@meu_banco:5432/loja",
        ] {
            for key in ["databaseUrl", "campo", ""] {
                let content = json!({"props": object(key.to_owned(), json!(address))});
                let found = rules_that_find(&content);
                assert_eq!(found, ["url-password-value"], "{key}: {address}");
            }
        }
    }

    #[test]
    fn what_is_not_an_address_with_a_password_in_the_known_form_is_not_found() {
        for address in [
            "https://loja.exemplo/conta",
            "https://ana@loja.exemplo/app.git",
            "https://loja.exemplo:8080/@escopo/pacote",
            "https://loja.exemplo:8080/contas/ana@loja.exemplo",
            "https://ana@loja.exemplo:8443/a@b",
            "https://cdn.exemplo/a:b@2x.png",
            "https://loja.exemplo?de=10:30&para=ana@loja.exemplo",
            "https://loja.exemplo:8080?para=ana@loja.exemplo",
            "https://loja.exemplo:8080#ana@loja.exemplo",
            "docker://nginx:1.25@sha256:0a1b2c3d4e5f60718293a4b5c6d7e8f9",
            "postgres://USER:PASSWORD@HOST:PORT/DATABASE",
            "ssh://git@loja.exemplo:22/app.git",
            "git@loja.exemplo:loja/app.git",
            "mysql://root:@localhost/loja",
            "postgres://loja:***@banco.exemplo/loja",
            "postgres://loja:[YOUR-PASSWORD]@banco.exemplo/loja",
            "postgres://loja:<senha>@banco.exemplo/loja",
            "postgres://loja:${SENHA}@banco.exemplo/loja",
            "postgres://loja:{senha}@banco.exemplo/loja",
            "postgres://loja:inventada/1@banco.exemplo/loja",
            "://loja:inventada-1@banco.exemplo",
            "Use postgres://loja:inventada-1@banco.exemplo",
        ] {
            let content = json!({"props": {"campo": address}});
            assert!(rules_that_find(&content).is_empty(), "{address}");
        }
    }

    #[test]
    fn a_connection_with_the_password_in_a_parameter_is_found_under_any_key() {
        for connection in [
            "jdbc:postgresql://banco.exemplo/loja?user=loja&password=inventada-1",
            "jdbc:postgresql://banco.exemplo/loja?user=loja&password=inventada-1&ssl=true",
            "jdbc:mysql://banco.exemplo/loja?password=inventada-1#a",
            "postgresql:///loja?host=/tmp&password=%2Finventada",
            "https://loja.exemplo/entrar?usuario=ana&amp;senha=inventada",
            "/entrar?senha=inventada",
            "usuario=ana&senha=inventada",
            "password=inventada&user=ana",
            "Use GET /entrar?senha=inventada",
            "/entrar?passwd=inventada",
            "usuario=ana&senha=inventada&nome=Ana Exemplo",
            "jdbc:postgresql://banco.exemplo/loja?password=inventada&ApplicationName=Minha Loja",
            "jdbc:sqlserver://banco.exemplo:1433;user=loja;password=inventada-1",
            "jdbc:h2:mem:loja;USER=sa;PASSWORD=inventada-1",
            "Server=banco.exemplo;Uid=loja;Pwd=inventada-1",
            "Server=banco.exemplo;Uid=loja;Pwd=$inventada&1;",
            "Server=banco.exemplo;Uid=loja;Passwd=inventada?1#2;Port=3306",
            "Data Source=banco.exemplo; User ID=loja; Password=inventada-1; Encrypt=true",
            "Driver={ODBC Driver 18 for SQL Server};Server=banco;UID=loja;PWD=7",
            "Server=banco.exemplo;Uid=loja;Pwd=#inventada1;Port=3306",
            "Driver={SQL Server};Server=banco;Uid=loja;Pwd={inven;tada};Encrypt=yes",
            "Pwd={inven=tada};Server=banco.exemplo",
            r#"jdbc:sqlserver://banco.exemplo;user=loja;password={inven";{}}tada};"#,
            "Password=inventada-1;Server=banco.exemplo",
            "pwd = inventada-1 ; Initial Catalog = loja",
            r#"Server=banco.exemplo;Password="inventada;1";Database=loja"#,
        ] {
            for key in ["connectionString", "campo", ""] {
                let content = json!({"props": object(key.to_owned(), json!(connection))});
                let found = rules_that_find(&content);
                assert_eq!(found, ["connection-value"], "{key}: {connection}");
            }
        }
    }

    #[test]
    fn what_is_not_a_password_in_a_parameter_is_not_found() {
        for text in [
            "https://loja.exemplo/conta?tema=password",
            "https://loja.exemplo/conta?password",
            "https://loja.exemplo/conta?password=",
            "https://loja.exemplo/conta?password=&user=ana",
            "https://loja.exemplo/conta?password=#inicio",
            "https://loja.exemplo/conta?password_reset=1",
            "https://loja.exemplo/conta?reset_password=1",
            "https://reuniao.exemplo/j/85012345678?pwd=aW52ZW50YWRv",
            "/vagas?categoria=ti&pwd=yes",
            "https://loja.exemplo/conta?password=<senha>",
            "https://loja.exemplo/conta?user={user}&password={password}",
            "https://loja.exemplo/conta?password=[YOUR-PASSWORD]",
            "https://loja.exemplo/conta?password=${SENHA}",
            "https://loja.exemplo/conta?password=***&user=ana",
            "https://loja.exemplo/senha=inventada",
            "https://loja.exemplo/ajuda; veja a senha",
            "Server=banco.exemplo;Uid=loja;Pwd=",
            "Server=banco.exemplo;Uid=loja;Pwd=;Port=3306",
            "Server=banco.exemplo;Uid=loja;Pwd=****;Port=3306",
            "Server=banco.exemplo;Uid=loja;Pwd=***1;Port=3306",
            "Server={servidor};Uid={usuario};Pwd={senha};Database={banco}",
            "Server={0};Uid={1};Pwd={2};Database={3}",
            "Server=banco.exemplo;Uid=loja;Pwd=<senha>;Port=3306",
            "Server=banco.exemplo;Uid=loja;Pwd=[senha];Port=3306",
            "Server=banco.exemplo;Uid=loja;Pwd={{db.password}};Port=3306",
            "Server=banco.exemplo;Uid=loja;Pwd=#{senha};Port=3306",
            "Server=banco.exemplo;Uid=loja;Pwd=...;Port=3306",
            "Server=banco.exemplo;Integrated Security=true;passwordless=sim",
            "Server=banco.exemplo;Password Policy=forte",
            "password=inventada-1",
            "password=inventada-1;",
            "a senha=inventada-1",
            "Entre na conta; senha = a que chegou por e-mail",
        ] {
            let content = json!({"props": {"campo": text}});
            assert!(rules_that_find(&content).is_empty(), "{text}");
        }
    }

    #[test]
    fn the_password_of_a_connection_in_the_name_of_a_key_never_is_in_the_path() {
        for (name, rules) in [
            (
                "Server=banco.exemplo;Uid=loja;Pwd=inventada-1",
                vec!["connection-value", "password"],
            ),
            (
                "Password=inventada-1;Server=banco.exemplo",
                vec!["connection-value", "password"],
            ),
            (
                "Server=banco.exemplo;Pwd={inven?tada-1};Port=3306",
                vec!["connection-value", "password"],
            ),
            (
                "jdbc:postgresql://banco.exemplo/loja?user=loja&password=inventada-1",
                vec!["connection-value", "password"],
            ),
            (
                "conexão: Server=banco.exemplo;Pwd=inventada-1;Port=3306",
                vec!["password"],
            ),
        ] {
            let found = found_in(&object(name.to_owned(), json!({"password": "a1"})));
            let (found_rules, paths): (Vec<_>, Vec<_>) = found.into_iter().unzip();
            assert_eq!(found_rules, rules, "{name}");
            for path in paths {
                assert!(!path.contains("tada"), "{path}");
            }
        }
    }

    #[test]
    fn a_cpf_without_punctuation_is_found_under_the_name_of_a_document() {
        for key in [
            "document",
            "customerDocument",
            "documentNumber",
            "documento",
            "numeroDocumento",
            "tax_id",
            "TaxIdNumber",
            "taxpayer_id",
            "registry_code",
            "contact_identification",
            "Identity",
            "id_number",
            "sub",
            "preferred_username",
        ] {
            for value in [
                json!("52998224725"),
                json!(" 52998224725"),
                json!(52_998_224_725_u64),
                json!(["11222333000181", "52998224725"]),
            ] {
                let content = json!({"props": object(key.to_owned(), value.clone())});
                assert_eq!(
                    rules_that_find(&content),
                    ["cpf-document"],
                    "{key}: {value}"
                );
            }
        }
    }

    #[test]
    fn a_number_that_is_not_a_cpf_of_a_document_is_not_found() {
        for (key, value) in [
            ("pedido", json!("52998224725")),
            ("phone_number", json!("52998224725")),
            ("documents", json!("52998224725")),
            ("documentation", json!("52998224725")),
            ("sub_id", json!("52998224725")),
            ("number", json!("52998224725")),
            ("username", json!("52998224725")),
            ("document_type", json!("52998224725")),
            ("document_url", json!("52998224725")),
            ("document", json!("52998224724")),
            ("document", json!("11111111111")),
            ("document", json!("5299822472")),
            ("document", json!("052998224725")),
            ("document", json!("11222333000181")),
            ("document", json!("N52998224725")),
            ("document", json!("***98224725")),
            ("document", json!("529 982 247 25")),
            ("document", json!("529982247-25")),
            ("document", json!(null)),
            ("document", json!({"numero": "52998224725"})),
        ] {
            let content = json!({"props": object(key.to_owned(), value.clone())});
            assert!(rules_that_find(&content).is_empty(), "{key}: {value}");
        }
    }

    #[test]
    fn a_cpf_with_punctuation_in_a_document_is_only_one_finding() {
        let content = json!({"props": {"document": "529.982.247-25"}});
        assert_eq!(rules_that_find(&content), ["cpf-value"]);
    }

    #[test]
    fn a_value_that_is_only_similar_is_not_found() {
        for value in [
            json!(52_998_224_725_u64),
            json!("52998224725"),
            json!("529.982.247-24"),
            json!("111.111.111-11"),
            json!("(00) 90000-1234"),
            json!("00900001234"),
            json!(&HASH[..59]),
            json!("$2y$12$exemplo"),
            json!("Fale com ana@loja.exemplo"),
            json!("git@github.com:loja/app.git"),
            json!("\u{a0}ana@loja.exemplo"),
            json!(format!("Bearer {JWT}")),
            json!("eyJhbGciOiJub25lIn0"),
            json!({"a": null}),
            json!(["só texto", 7]),
        ] {
            assert_eq!(
                rules_that_find(&json!({"campo": value})),
                [""; 0],
                "{value}"
            );
        }
    }

    #[test]
    fn a_list_gives_one_finding_for_each_rule_at_its_key() {
        let content =
            json!({"contatos": ["ana@loja.exemplo", ["bia@loja.exemplo", "529.982.247-25"], 7]});
        let expected = [("cpf-value", "contatos"), ("email-value", "contatos")];
        assert_eq!(
            found_in(&content),
            expected.map(|(rule, path)| (rule.to_owned(), path.to_owned()))
        );
    }

    #[test]
    fn data_without_any_key_is_found_at_the_root() {
        for (content, expected) in [
            (json!("ana@loja.exemplo"), vec![("email-value", "")]),
            (json!(JWT), vec![("jwt-value", "")]),
            (
                json!([
                    "ana@loja.exemplo",
                    ["bia@loja.exemplo", "529.982.247-25"],
                    7
                ]),
                vec![("cpf-value", ""), ("email-value", "")],
            ),
            (
                json!([{"password": "a1"}, "ana@loja.exemplo", {"email": "bia@loja.exemplo"}]),
                vec![
                    ("email-value", ""),
                    ("password", "[0].password"),
                    ("email-value", "[2].email"),
                ],
            ),
        ] {
            let found = found_in(&content);
            let found: Vec<_> = found
                .iter()
                .map(|(rule, path)| (rule.as_str(), path.as_str()))
                .collect();
            assert_eq!(found, expected, "{content}");
        }
    }

    #[test]
    fn a_root_without_the_shape_of_data_gives_nothing() {
        for content in [
            json!("flamengo"),
            json!("Fale com ana@loja.exemplo"),
            json!("ana%40loja.exemplo"),
            json!(52_998_224_725_u64),
            json!(true),
            json!(null),
            json!([]),
            json!({}),
            json!(["flamengo", 1, [null]]),
            json!([{"nome": "Ana Exemplo"}]),
        ] {
            assert!(!is_found(&content), "{content}");
        }
    }

    #[test]
    fn data_that_is_only_the_name_of_a_key_is_found_in_the_place_of_the_key() {
        let content = json!({
            "acessos": [object(HASH.to_owned(), json!(null)), {" ana@loja.exemplo\n": {}}],
            "pedidos": {"ana@loja.exemplo": [1, 2], "529.982.247-25": [3], "bia": [4]},
        });
        let found = found_in(&content);
        let found: Vec<_> = found
            .iter()
            .map(|(rule, path)| (rule.as_str(), path.as_str()))
            .collect();
        assert_eq!(
            found,
            [
                ("password-hash-value", r#"acessos[0]["…0"]"#),
                ("email-value", r#"acessos[1]["…0"]"#),
                ("cpf-value", r#"pedidos["…0"]"#),
                ("email-value", r#"pedidos["…1"]"#),
            ]
        );
    }

    #[test]
    fn the_same_rule_in_a_name_and_in_its_value_gives_one_finding() {
        let content = json!({
            "a": {"ana@loja.exemplo": ["bia@loja.exemplo"]},
            "b": {"ana@loja.exemplo": "529.982.247-25"},
        });
        let found = found_in(&content);
        let found: Vec<_> = found
            .iter()
            .map(|(rule, path)| (rule.as_str(), path.as_str()))
            .collect();
        assert_eq!(
            found,
            [
                ("email-value", r#"a["…0"]"#),
                ("cpf-value", r#"b["…0"]"#),
                ("email-value", r#"b["…0"]"#),
            ]
        );
    }

    #[test]
    fn a_name_is_decoded_once_before_the_rules_look_at_it_and_a_value_is_not() {
        for name in ["ana%40loja.exemplo", "529%2E982%2e247%2D25"] {
            let as_a_name = object(name.to_owned(), json!(null));
            assert_eq!(found_in(&as_a_name).len(), 1, "{name}");
            assert!(!is_found(&json!({ "campo": name })), "{name}");
        }
        assert!(!is_found(&json!({"ana%2540loja.exemplo": null})));
    }

    #[test]
    fn a_name_that_loses_its_shape_when_decoded_is_found_as_it_came_and_never_shown() {
        for name in [
            "otpauth://totp/Caf%C3%A9:ana?secret=SEGREDODEEXEMPLO",
            "otpauth://totp/Caf%C3%A9:ana%40loja.exemplo?secret=SEGREDODEEXEMPLO",
            "https://qr.exemplo/?titulo=Leia%20isto&data=otpauth%3A//totp/Loja%3Fsecret%3DSEGREDODEEXEMPLO",
        ] {
            let found = found_in(&object(name.to_owned(), json!({"password": "a1"})));
            let found: Vec<_> = found
                .iter()
                .map(|(rule, path)| (rule.as_str(), path.as_str()))
                .collect();
            assert_eq!(
                found,
                [
                    ("two-factor-value", r#"["…0"]"#),
                    ("password", r#"["…0"].password"#),
                ],
                "{name}"
            );
        }
    }

    #[test]
    fn an_annotation_of_odata_in_a_name_is_not_an_email_and_stays_in_the_path() {
        for name in [
            "pedidos@odata.count",
            "pedidos@odata.nextLink",
            "pedidos@count",
            "membros@delta",
            "_dono@Microsoft.Dynamics.CRM.lookuplogicalname",
            "contato.situacao@OData.Community.Display.V1.FormattedValue",
            "situação@OData.Community.Display.V1.FormattedValue",
            "pedidos%40odata.count",
        ] {
            assert_eq!(found_in(&json!({name: 3})), []);
            let inside = found_in(&json!({name: {"password": "a1"}}));
            let path = format!(r#"["{name}"].password"#);
            assert_eq!(inside, [("password".to_owned(), path)]);
        }
    }

    #[test]
    fn what_comes_before_an_annotation_of_odata_is_looked_at_by_itself() {
        let key = ["AK", "IA", "EXEMPLOINVENTADO"].concat();
        for (name, rules) in [
            ("ana@odata.exemplo", vec!["email-value"]),
            ("ana.exemplo@odata.count", vec!["email-value"]),
            ("52998224725@odata.count", vec!["email-value"]),
            (&format!("{key}@odata.count"), vec!["aws-key-id-value"]),
            ("aB3dE5fG7hJ9@odata.count", vec![]),
            (
                &format!("a@Microsoft.Dynamics.CRM.{key}"),
                vec!["email-value"],
            ),
            ("ana@loja.exemplo@odata.count", vec![]),
        ] {
            let found = found_in(&json!({name: 3}));
            let of_the_name: Vec<_> = found.iter().map(|(rule, _)| rule.as_str()).collect();
            assert_eq!(of_the_name, rules, "{name}");
            let inside = found_in(&json!({name: {"cpf": "a1"}}));
            assert_eq!(inside.last().unwrap().1, r#"["…0"].cpf"#, "{name}");
        }
    }

    #[test]
    fn a_rule_of_name_and_the_text_of_the_screen_read_the_annotation_of_odata_too() {
        assert_eq!(found_in(&json!({"senha@odata.type": "#String"})), []);
        let address = "https://api.loja.exemplo/$metadata#contas";
        let found = found_in(&json!({"access_token@odata.context": address}));
        assert_eq!(found[0].0, "access-token");
        let label = json!({"password": "Digite a senha"});
        assert!(!is_found(&json!({"messages": label})));
        assert!(is_found(&json!({"messages@odata.context": label})));
    }

    #[test]
    fn a_name_that_only_looks_like_data_is_not_a_finding() {
        for name in [
            "Fale com ana@loja.exemplo",
            "ana@localhost",
            "pacotes/@loja",
            "vue@3.4.1",
            "52998224725",
            "529.982.247-24",
            "cliente 529.982.247-25",
            "0b9f2c1e-7d1a-4e5b-9a53-3c1f8e2d7a60",
            "aB3dE5fG7hJ9",
        ] {
            assert!(!is_found(&object(name.to_owned(), json!("a1"))), "{name}");
        }
    }

    #[test]
    fn a_name_is_silent_only_if_what_is_around_its_object_is_text_of_the_screen() {
        let around = |key: &str, name: &str| {
            rules_that_find(&object(
                key.to_owned(),
                object(name.to_owned(), json!("Senha")),
            ))
        };
        for name in ["ana@loja.exemplo", "ana%40loja.exemplo"] {
            assert_eq!(around("translations", name), [""; 0], "{name}");
        }
        assert_eq!(around("errors", "529.982.247-25"), ["cpf-value"]);
        for name in ["ana.lang@loja.exemplo", "error@loja.exemplo"] {
            assert_eq!(around("clientes", name), ["email-value"], "{name}");
        }
        assert_eq!(
            rules_that_find(&json!({"messages": [{"ana@loja.exemplo": null}]})),
            ["email-value"]
        );
    }

    #[test]
    fn a_hash_in_a_key_with_the_name_of_a_password_gives_two_findings() {
        assert_eq!(
            rules_that_find(&json!({"password": HASH})),
            ["password", "password-hash-value"]
        );
    }

    #[test]
    fn the_names_that_lead_to_the_data_do_not_make_them_text_of_the_screen() {
        let user = json!({"email": "ana@loja.exemplo"});
        let content = json!({
            "error": {"email": "ana@loja.exemplo", "errors": user},
            "messages": {"data": user, "errors": user},
            "labels": user,
            "props": {"error": user},
        });
        let rules = Rules::of_the_project().unwrap();
        let paths: Vec<_> = PageSearch::new((&rules).into(), A_LARGE_PAGE)
            .find_in(&content, &[&["error"], &["messages", "data"]])
            .unwrap()
            .into_iter()
            .map(|finding| finding.path.unwrap())
            .collect();
        assert_eq!(paths, ["error.email", "messages.data.email"]);
    }

    #[test]
    fn a_value_under_a_label_is_found_only_if_it_does_not_look_like_text_of_the_screen() {
        assert_eq!(
            rules_that_find(&json!({"errors": {"campo": "ana@loja.exemplo"}})),
            [""; 0]
        );
        assert_eq!(
            rules_that_find(&json!({"email_placeholder": "ana@loja.exemplo"})),
            [""; 0]
        );
        assert_eq!(
            rules_that_find(&json!({"errors": {"campo": "529.982.247-25"}})),
            ["cpf-value"]
        );
        assert_eq!(
            rules_that_find(&json!({"translations": {"campo": HASH}})),
            ["password-hash-value"]
        );
    }

    #[test]
    fn a_huge_name_hides_the_path_and_never_the_finding() {
        let many = Value::Array(vec![json!({"password": "a1"}); 200]);
        let content = json!({"props": {"user": {"password": "a1"}, "z": object("k".repeat(5 * 1024 * 1024), many)}});
        let rules = Rules::of_the_project().unwrap();
        let findings = PageSearch::new((&rules).into(), A_LARGE_PAGE)
            .find_in(&content, &[])
            .unwrap();
        let paths: Vec<_> = findings.into_iter().map(|finding| finding.path).collect();
        assert_eq!(paths.len(), 201);
        assert_eq!(paths[0].as_deref(), Some("props.user.password"));
        assert!(paths[1..].iter().all(Option::is_none));
    }

    #[test]
    fn the_names_in_a_path_go_up_to_ten_kibibytes() {
        let rules = Rules::of_the_project().unwrap();
        for (length, is_shown) in [(10 * 1024, true), (10 * 1024 + 1, false)] {
            let content = object(
                "k".repeat(length - "password".len()),
                json!([{"password": "a1"}]),
            );
            let findings = PageSearch::new((&rules).into(), A_LARGE_PAGE)
                .find_in(&content, &[])
                .unwrap();
            assert_eq!(findings[0].path.is_some(), is_shown, "{length}");
        }
    }

    fn values_in(content: &Value) -> Vec<(NameOrValue, Value)> {
        let rules = Rules::of_the_project().unwrap();
        let wanted = Wanted {
            rules: &rules,
            values: Values::Kept,
        };
        PageSearch::new(wanted, A_LARGE_PAGE)
            .find_in(content, &[])
            .unwrap()
            .into_iter()
            .map(|finding| {
                let found = *finding.value.unwrap();
                let KeptValue::Whole(value) = found.kept else {
                    panic!("o valor não saiu inteiro");
                };
                (found.found_in, value)
            })
            .collect()
    }

    #[test]
    fn a_finding_keeps_what_the_rule_accepted() {
        for (content, value) in [
            (json!({"password": "a1"}), json!("a1")),
            (json!({"password": 81_234}), json!(81_234)),
            (json!({"isAdmin": true}), json!(true)),
            (json!({"password": [null, ["", "a1"], "b2"]}), json!("a1")),
            (
                json!({"contatos": ["Ana", "ana@loja.exemplo", "bia@loja.exemplo"]}),
                json!("ana@loja.exemplo"),
            ),
            (
                json!({"a": r#"["Ana","ana@loja.exemplo"]"#}),
                json!("ana@loja.exemplo"),
            ),
            (
                json!([r#"["ana@loja.exemplo"]"#]),
                json!("ana@loja.exemplo"),
            ),
            (json!("ana@loja.exemplo"), json!("ana@loja.exemplo")),
            (
                json!(["Ana", "ana@loja.exemplo"]),
                json!("ana@loja.exemplo"),
            ),
            (
                json!({"ana@loja.exemplo": "bia@loja.exemplo"}),
                json!("bia@loja.exemplo"),
            ),
        ] {
            assert_eq!(
                values_in(&content),
                [(NameOrValue::Value, value)],
                "{content}"
            );
        }
        let name = "ana%40loja.exemplo";
        assert_eq!(
            values_in(&object(name.to_owned(), json!([7]))),
            [(NameOrValue::Name, json!(name))]
        );
    }

    #[test]
    fn the_values_of_a_page_stop_at_ten_mebibytes_counting_every_payload() {
        let rules = Rules::of_the_project().unwrap();
        let wanted = Wanted {
            rules: &rules,
            values: Values::Kept,
        };
        let mut search = PageSearch::new(wanted, A_LARGE_PAGE);
        let content = Value::Array(vec![json!({"password": "a".repeat(8 * 1024)}); 700]);
        let fits: Vec<_> = (0..2)
            .flat_map(|_| search.find_in(&content, &[]).unwrap())
            .map(|finding| finding.value.unwrap().kept != KeptValue::AboveTheLimit)
            .collect();
        assert_eq!(fits.len(), 1400);
        assert!(fits[..1280].iter().all(|fits| *fits));
        assert!(!fits[1280..].iter().any(|fits| *fits));
    }

    #[test]
    fn the_paths_of_a_page_stop_near_ten_mebibytes_counting_every_payload() {
        let rules = Rules::of_the_project().unwrap();
        let mut search = PageSearch::new((&rules).into(), A_LARGE_PAGE);
        let content = object(
            "k".repeat(10_000),
            Value::Array(vec![json!({"password": "a1"}); 600]),
        );
        let findings: Vec<_> = (0..2)
            .flat_map(|_| search.find_in(&content, &[]).unwrap())
            .collect();
        let shown: usize = findings
            .iter()
            .filter_map(|finding| finding.path.as_ref())
            .map(String::len)
            .sum();
        assert_eq!(findings.len(), 1200);
        assert!(
            (10 * 1024 * 1024..10 * 1024 * 1024 + 20_000).contains(&shown),
            "{shown}"
        );
        assert!(
            PageSearch::new((&rules).into(), A_LARGE_PAGE)
                .find_in(&content, &[])
                .unwrap()[0]
                .path
                .is_some()
        );
    }

    #[test]
    fn a_small_page_gives_paths_and_values_up_to_ten_times_its_size() {
        let rules = Rules::of_the_project().unwrap();
        let wanted = Wanted {
            rules: &rules,
            values: Values::Kept,
        };
        let mut search = PageSearch::new(wanted, 5_000);
        let secret = "a".repeat(1_000);
        let content = object(
            "k".repeat(989),
            Value::Array(vec![json!({"password": secret}); 50]),
        );
        let findings: Vec<_> = (0..2)
            .flat_map(|_| search.find_in(&content, &[]).unwrap())
            .collect();
        let shown: Vec<_> = findings
            .iter()
            .filter_map(|finding| finding.path.as_ref())
            .map(String::len)
            .collect();
        assert_eq!(findings.len(), 100);
        assert_eq!((shown.len(), shown[0]), (50, 1_001));
        let values = findings
            .iter()
            .map(|finding| &finding.value.as_ref().unwrap().kept)
            .filter(|kept| **kept != KeptValue::AboveTheLimit);
        assert_eq!(values.count(), 50);
    }

    #[test]
    fn long_names_above_many_findings_are_read_once() {
        let many = Value::Array(vec![json!({"password": "a1"}); 20_000]);
        let content = (0..100).fold(many, |inside, _| object("k".repeat(20_000), inside));
        let rules = Rules::of_the_project().unwrap();
        assert_eq!(
            PageSearch::new((&rules).into(), A_LARGE_PAGE)
                .find_in(&content, &[])
                .unwrap()
                .len(),
            20_000
        );
    }

    #[test]
    fn a_payload_that_is_too_deep_gives_a_failure_and_no_findings() {
        let deep = (0..200).fold(json!(1), |inside, _| Value::Array(vec![inside]));
        let content = Value::Object(Map::from_iter([
            ("password".to_owned(), json!("a1")),
            ("z".to_owned(), deep),
        ]));
        let rules = Rules::of_the_project().unwrap();
        assert_eq!(
            PageSearch::new((&rules).into(), A_LARGE_PAGE).find_in(&content, &[]),
            Err(Unreadable::TooDeep)
        );
    }

    #[test]
    fn what_is_around_a_text_counts_for_the_json_inside_it() {
        let of_the_screen = json!({"password": "Senha"}).to_string();
        assert!(!is_found(&json!({"translations": of_the_screen})));
        assert!(is_found(&json!({"value": of_the_screen})));
        let names = json!({"errors": {"password": "Senha"}}).to_string();
        assert!(!is_found(&json!({"value": names})));
        let of_a_person = json!({"ana@loja.exemplo": {"cpf": "529.982.247-25"}}).to_string();
        let found = found_in(&json!({"d": of_a_person}));
        assert_ne!(found, []);
        for (rule, path) in found {
            assert!(path.starts_with("d[\"…0\"]"), "{rule} {path}");
        }
    }

    #[test]
    fn the_texts_of_all_the_payloads_of_a_page_have_only_one_limit() {
        let rules = Rules::of_the_project().unwrap();
        let mut search = PageSearch::new((&rules).into(), A_LARGE_PAGE);
        let text = json!({"password": "a1", "b": "b".repeat(6 * 1024 * 1024)}).to_string();
        let content = object("ana@loja.exemplo".to_owned(), Value::from(text));
        let mut count = || search.find_in(&content, &[]).unwrap().len();
        let (first, second) = (count(), count());
        assert_eq!((first, second), (2, 1));
        let closed = search.take_the_closed_texts();
        assert_eq!(closed.first.as_deref(), Some("[\"…0\"]"));
        assert_eq!(closed.count, 1);
        assert!(closed.failures.into_iter().eq([Unreadable::TooLarge]));
        assert_eq!(search.take_the_closed_texts(), ClosedTexts::default());
    }

    #[test]
    fn a_page_gives_up_to_one_finding_for_every_two_bytes() {
        let rules = Rules::of_the_project().unwrap();
        let content = json!({"a": [{"cpf": 2}, {"cpf pwd": 2}, {"cpf": 2}], "b": {"cpf": 2}});
        for (bytes, found, kept) in [
            (0, 0, FindingsKept::OnlyTheFirst),
            (3, 1, FindingsKept::OnlyTheFirst),
            (4, 2, FindingsKept::OnlyTheFirst),
            (9, 4, FindingsKept::OnlyTheFirst),
            (10, 5, FindingsKept::All),
            (100, 5, FindingsKept::All),
        ] {
            let mut search = PageSearch::new((&rules).into(), bytes);
            assert_eq!(search.find_in(&content, &[]).unwrap().len(), found);
            assert_eq!(search.take_the_findings_kept(), kept, "{bytes}");
            assert_eq!(search.take_the_findings_kept(), FindingsKept::All);
        }
    }

    #[test]
    fn the_findings_of_all_the_payloads_of_a_page_have_only_one_limit() {
        let rules = Rules::of_the_project().unwrap();
        let mut search = PageSearch::new((&rules).into(), 6);
        let content = json!({"cpf": 2, "b": {"cpf": 2}});
        for (found, kept) in [
            (2, FindingsKept::All),
            (1, FindingsKept::OnlyTheFirst),
            (0, FindingsKept::OnlyTheFirst),
        ] {
            assert_eq!(search.find_in(&content, &[]).unwrap().len(), found);
            assert_eq!(search.take_the_findings_kept(), kept);
        }
    }

    #[test]
    fn a_payload_that_was_refused_does_not_spend_the_limit_of_the_others() {
        let rules = Rules::of_the_project().unwrap();
        let too_deep = (0..127).fold(json!({"a": 2}), |inside, _| json!([inside]));
        let refused = json!({"cpf": [2], "pwd": 2, "z": too_deep});
        let content = json!({"cpf": 2, "pwd": 2});
        let mut search = PageSearch::new((&rules).into(), 4);
        assert_eq!(search.find_in(&content, &[]).unwrap().len(), 2);
        for (bytes, kept) in [(2, FindingsKept::OnlyTheFirst), (4, FindingsKept::All)] {
            let mut search = PageSearch::new((&rules).into(), bytes);
            assert!(search.find_in(&refused, &[]).is_err());
            assert_eq!(search.take_the_findings_kept(), FindingsKept::All);
            assert_eq!(search.find_in(&content, &[]).unwrap().len(), bytes / 2);
            assert_eq!(search.take_the_findings_kept(), kept);
        }
    }

    #[test]
    fn a_json_that_repeats_nothing_never_reaches_the_limit_of_findings() {
        let of_every_name = "cpf pwd id_token otp_secret_key";
        let of_every_shape = [
            HASH,
            JWT,
            "529.982.247-25",
            "a@b.exemplo",
            "a://:b@c",
            "pwd=a;b=",
        ];
        for item in [
            json!({"cpf": 2}),
            json!({"cpf pwd": 2}),
            json!({of_every_name: 22}),
            json!({of_every_name: of_every_shape}),
            json!({"a@b.exemplo": 2}),
            json!({";pwd=cpf": 2, ";PWD=cpf": 2, ";pwd=CPF": 2, ";Pwd=Cpf": 2}),
            json!({"a": "{\"cpf\":2}"}),
            json!({"a": "{\"a\":\"{\\\"cpf\\\":2}\"}"}),
        ] {
            let content = Value::from(vec![item; 300]);
            let rules = Rules::of_the_project().unwrap();
            let mut search = PageSearch::new((&rules).into(), content.to_string().len());
            assert!(search.find_in(&content, &[]).unwrap().len() >= 300);
            assert_eq!(
                search.take_the_findings_kept(),
                FindingsKept::All,
                "{}",
                content[0]
            );
        }
    }

    #[test]
    fn a_list_of_messages_kept_as_a_text_is_still_text_of_the_screen() {
        let rules = Rules::of_the_project().unwrap();
        let mut search = PageSearch::new((&rules).into(), A_LARGE_PAGE);
        let messages = json!(["ana@loja.exemplo"]).to_string();
        let content = json!({"a": {"b": messages}});
        let mut count = |on_the_screen| {
            let found = search.find_in_an_answer(&content, on_the_screen);
            found.unwrap().len()
        };
        assert_eq!(count(OnTheScreen::Nothing), 1);
        assert_eq!(count(OnTheScreen::MessagesOfAForm), 0);
    }

    #[test]
    fn many_closed_texts_leave_the_paths_of_the_findings() {
        let rules = Rules::of_the_project().unwrap();
        let closed = vec![Value::from(r#"{"a"#); 1100];
        let content = json!({"k".repeat(10_000): closed, "z": {"password": "a1"}});
        let found = PageSearch::new((&rules).into(), A_LARGE_PAGE)
            .find_in(&content, &[])
            .unwrap();
        assert_eq!(found[0].path.as_deref(), Some("z.password"));
    }
}
