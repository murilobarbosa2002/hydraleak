use serde_json::Value;

use crate::extraction::Unreadable;
use crate::key_words::KeyWords;
use crate::places::{Place, pick_from_places};
use crate::rules::{Rule, Rules};

const MOST_BYTES_OF_NAMES_IN_A_PATH: usize = 10 * 1024;
const MOST_BYTES_OF_PATHS_IN_A_PAGE: usize = 10 * 1024 * 1024;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Surroundings {
    Data,
    TextOfTheScreen,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Finding<'r> {
    pub rule: &'r Rule,
    pub path: Option<String>,
}

pub struct PageSearch<'r> {
    rules: &'r Rules,
    path_bytes_left: usize,
}

impl<'r> PageSearch<'r> {
    #[must_use]
    pub fn new(rules: &'r Rules) -> Self {
        Self {
            rules,
            path_bytes_left: MOST_BYTES_OF_PATHS_IN_A_PAGE,
        }
    }

    pub fn find_in(&mut self, content: &Value) -> Result<Vec<Finding<'r>>, Unreadable> {
        let rules = self.rules;
        let mut around_each_step = Vec::new();
        pick_from_places(content, |place| {
            around_each_step.truncate(place.depth() - 1);
            let Some(key) = place.key() else {
                around_each_step.push(Surroundings::Data);
                return Vec::new();
            };
            let words = KeyWords::of(key);
            let around = match around_each_step.last() {
                Some(Surroundings::TextOfTheScreen) => Surroundings::TextOfTheScreen,
                _ if rules.hold_text_of_the_screen(&words) => Surroundings::TextOfTheScreen,
                Some(Surroundings::Data) | None => Surroundings::Data,
            };
            around_each_step.push(around);
            let is_worth_naming = gives_something_away(place.value, around);
            let by_the_key = rules
                .that_find_the_key(key, &words)
                .filter(|_| is_worth_naming);
            let by_the_value = rules.each().filter(|rule| {
                holds_a_text(place.value, &|text| {
                    !is_label(text, around) && rule.finds_the_value(text)
                })
            });
            by_the_key
                .chain(by_the_value)
                .map(|rule| Finding {
                    rule,
                    path: self.write_path(place),
                })
                .collect()
        })
    }

    fn write_path(&mut self, place: &Place) -> Option<String> {
        if self.path_bytes_left == 0 || place.bytes_of_names() > MOST_BYTES_OF_NAMES_IN_A_PATH {
            return None;
        }
        let path = place.path();
        self.path_bytes_left = self.path_bytes_left.saturating_sub(path.len());
        Some(path)
    }
}

fn gives_something_away(value: &Value, around: Surroundings) -> bool {
    match value {
        Value::Null | Value::Bool(_) | Value::Object(_) => false,
        Value::Number(number) => ![Some(0.0), Some(1.0)].contains(&number.as_f64()),
        Value::String(text) => !(says_nothing(text) || is_masked(text) || is_label(text, around)),
        Value::Array(items) => items.iter().any(|item| gives_something_away(item, around)),
    }
}

fn says_nothing(text: &str) -> bool {
    ["1", "true", "false", "null"]
        .iter()
        .any(|word| text.trim().eq_ignore_ascii_case(word))
}

fn is_masked(text: &str) -> bool {
    let has_something_to_show = |letter: char| letter.is_alphanumeric() && letter != '0';
    !text.contains(has_something_to_show) || text.contains("***") || text.contains("•••")
}

fn is_label(text: &str, around: Surroundings) -> bool {
    around == Surroundings::TextOfTheScreen
        && (text.trim().contains(char::is_whitespace) || !text.contains(char::is_numeric))
}

fn holds_a_text(value: &Value, is_wanted: &impl Fn(&str) -> bool) -> bool {
    match value {
        Value::String(text) => is_wanted(text),
        Value::Array(items) => items.iter().any(|item| holds_a_text(item, is_wanted)),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::Object(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Map, json};

    use super::*;

    fn found_in(content: &Value) -> Vec<(String, String)> {
        let rules = Rules::of_the_project().unwrap();
        PageSearch::new(&rules)
            .find_in(content)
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
    fn a_value_that_gives_something_away_is_a_finding() {
        for value in [
            json!("$2y$12$exemplo"),
            json!("flamengo"),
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
    fn a_hash_in_a_key_with_the_name_of_a_password_gives_two_findings() {
        assert_eq!(
            rules_that_find(&json!({"password": HASH})),
            ["password", "password-hash-value"]
        );
    }

    #[test]
    fn a_value_under_a_label_is_found_only_if_it_does_not_look_like_text_of_the_screen() {
        assert_eq!(
            rules_that_find(&json!({"errors": {"campo": "ana@loja.exemplo"}})),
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
        let findings = PageSearch::new(&rules).find_in(&content).unwrap();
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
            let findings = PageSearch::new(&rules).find_in(&content).unwrap();
            assert_eq!(findings[0].path.is_some(), is_shown, "{length}");
        }
    }

    #[test]
    fn the_paths_of_a_page_stop_near_ten_mebibytes_counting_every_payload() {
        let rules = Rules::of_the_project().unwrap();
        let mut search = PageSearch::new(&rules);
        let content = object(
            "k".repeat(10_000),
            Value::Array(vec![json!({"password": "a1"}); 600]),
        );
        let findings: Vec<_> = (0..2)
            .flat_map(|_| search.find_in(&content).unwrap())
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
            PageSearch::new(&rules).find_in(&content).unwrap()[0]
                .path
                .is_some()
        );
    }

    #[test]
    fn long_names_above_many_findings_are_read_once() {
        let many = Value::Array(vec![json!({"password": "a1"}); 20_000]);
        let content = (0..100).fold(many, |inside, _| object("k".repeat(20_000), inside));
        let rules = Rules::of_the_project().unwrap();
        assert_eq!(
            PageSearch::new(&rules).find_in(&content).unwrap().len(),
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
            PageSearch::new(&rules).find_in(&content),
            Err(Unreadable::TooDeep)
        );
    }
}
