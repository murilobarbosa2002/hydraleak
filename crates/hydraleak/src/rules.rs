use std::collections::HashSet;
use std::fmt;
use std::iter;

use serde::Deserialize;
use serde_json::{Map, Value};

use crate::annotations_in_names::without_the_annotation;
use crate::cpf;
use crate::data_in_names::{cut_an_address, decode_percents, looks_like_data, may_name_a_person};
use crate::findings::PageSearch;
use crate::key_words::KeyWords;
use crate::parameters_in_names::before_the_parameters;
use crate::value_pattern::{AnyPattern, ValuePattern};

const KNOWN_VERSION: u64 = 1;
const RULES_OF_THE_PROJECT: &str = include_str!("../../../rules/rules.yaml");

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    High,
    Medium,
    Low,
}

impl Severity {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::High => "high",
            Self::Medium => "medium",
            Self::Low => "low",
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Rule {
    pub id: String,
    pub severity: Severity,
    pub description: String,
    pub(crate) target: Target,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Target {
    Key(KeyNames),
    Value(ValueShape),
    KeyWithValue(KeyNames, ValueShape),
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct KeyNames {
    words: Vec<String>,
    whole: Vec<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct ValueShape {
    patterns: Vec<ValuePattern>,
    check: Option<ValueCheck>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum ValueCheck {
    Cpf,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Rules {
    interface_text: Vec<String>,
    unless_words: Vec<String>,
    list: Vec<Rule>,
    any_shape: AnyPattern,
}

pub(crate) struct KeyReadings<'k> {
    whole: (&'k str, KeyWords),
    without_parameters: Option<(&'k str, KeyWords)>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum InvalidRules {
    Unreadable(String),
    UnknownVersion(u64),
    InvalidId(String),
    RepeatedId(String),
    WithoutDescription(String),
    WithoutTarget(String),
    WithoutExamples(String),
    InvalidName(String),
    InvalidPattern(String),
    CheckWithoutPatterns(String),
    ExampleOfAnotherKind(String),
    ExampleNotFound { rule: String, example: String },
    ExampleNotIgnored { rule: String, example: String },
}

#[derive(Deserialize)]
struct FileVersion {
    version: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RulesFile {
    #[serde(rename = "version")]
    _version: u64,
    interface_text: Vec<String>,
    unless_words: Vec<String>,
    rules: Vec<RuleInFile>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RuleInFile {
    id: String,
    severity: Severity,
    description: String,
    #[serde(default)]
    key_words: Vec<String>,
    #[serde(default)]
    whole_keys: Vec<String>,
    #[serde(default)]
    value_patterns: Vec<String>,
    value_check: Option<ValueCheck>,
    examples: Examples,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Examples {
    found: Vec<Example>,
    ignored: Vec<Example>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Example {
    Text(String),
    Content(Map<String, Value>),
}

impl fmt::Display for Example {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Text(text) => formatter.write_str(text),
            Self::Content(content) => write!(formatter, "{}", Value::Object(content.clone())),
        }
    }
}

impl Rules {
    pub fn read(text: &str) -> Result<Self, InvalidRules> {
        let FileVersion { version } = parse(text)?;
        if version != KNOWN_VERSION {
            return Err(InvalidRules::UnknownVersion(version));
        }
        let file: RulesFile = parse(text)?;
        let mut list = Vec::new();
        let mut examples = Vec::new();
        let mut ids = HashSet::new();
        for rule in file.rules {
            if !ids.insert(rule.id.clone()) {
                return Err(InvalidRules::RepeatedId(rule.id));
            }
            let (rule, examples_of_the_rule) = read_rule(rule)?;
            list.push(rule);
            examples.push(examples_of_the_rule);
        }
        let patterns = shapes_of_a_value(&list).flat_map(|shape| &shape.patterns);
        let any_shape = AnyPattern::of(patterns).map_err(InvalidRules::InvalidPattern)?;
        let rules = Self {
            interface_text: read_names(file.interface_text)?,
            unless_words: read_names(file.unless_words)?,
            list,
            any_shape,
        };
        for (rule, examples) in rules.list.iter().zip(&examples) {
            rules.check_examples(rule, examples)?;
        }
        Ok(rules)
    }

    pub fn of_the_project() -> Result<Self, InvalidRules> {
        Self::read(RULES_OF_THE_PROJECT)
    }

    #[must_use]
    pub fn longest_id(&self) -> usize {
        self.list
            .iter()
            .map(|rule| rule.id.len())
            .max()
            .unwrap_or(0)
    }

    pub(crate) fn each(&self) -> impl Iterator<Item = &Rule> {
        self.list.iter()
    }

    pub(crate) fn match_the_key(&self, names: &KeyNames, readings: &KeyReadings) -> bool {
        readings.each().any(|(name, words)| {
            names.include(name, words) && !contain_any(words, &self.unless_words)
        })
    }

    pub(crate) fn part_to_show<'n>(&self, name: &'n str) -> &'n str {
        let start = before_the_parameters(name);
        let parameters = &name[start.len()..];
        let is_hidden = self.take_for_data(start)
            || !parameters.is_empty()
                && (self.is_wholly_a_known_shape(name) || cut_an_address(start, parameters));
        if is_hidden { "" } else { start }
    }

    pub(crate) fn take_for_data(&self, name: &str) -> bool {
        let decoded = decode_percents(name);
        looks_like_data(without_the_annotation(decoded.as_deref().unwrap_or(name)))
            || is_so_as_it_came_or_decoded(name, |text| {
                self.know_a_shape_inside(without_the_annotation(text))
            })
    }

    pub(crate) fn know_a_shape_inside(&self, text: &str) -> bool {
        self.any_shape.is_inside(text)
    }

    fn is_wholly_a_known_shape(&self, name: &str) -> bool {
        is_so_as_it_came_or_decoded(name, |text| {
            shapes_of_a_value(&self.list).any(|shape| shape.accepts(text))
        })
    }

    pub(crate) fn hold_text_of_the_screen(&self, key: &str) -> bool {
        let words = KeyWords::of(before_the_parameters(key));
        contain_any(&words, &self.interface_text) && !may_name_a_person(key)
    }

    fn check_examples(&self, rule: &Rule, examples: &Examples) -> Result<(), InvalidRules> {
        for example in &examples.found {
            if !self.finds_the_example(rule, example)? {
                return Err(InvalidRules::ExampleNotFound {
                    rule: rule.id.clone(),
                    example: example.to_string(),
                });
            }
        }
        for example in &examples.ignored {
            if self.finds_the_example(rule, example)? {
                return Err(InvalidRules::ExampleNotIgnored {
                    rule: rule.id.clone(),
                    example: example.to_string(),
                });
            }
        }
        Ok(())
    }

    fn finds_the_example(&self, rule: &Rule, example: &Example) -> Result<bool, InvalidRules> {
        match (&rule.target, example) {
            (Target::Key(names), Example::Text(key)) => {
                Ok(self.match_the_key(names, &KeyReadings::of(key)))
            }
            (Target::Value(shape), Example::Text(value)) => Ok(shape.accepts(value)),
            (Target::KeyWithValue(..), Example::Content(content)) => {
                let content = Value::Object(content.clone());
                let findings =
                    PageSearch::new(self.into(), content.to_string().len()).find_in(&content, &[]);
                Ok(findings
                    .into_iter()
                    .flatten()
                    .any(|finding| finding.rule.id == rule.id))
            }
            (Target::Key(_) | Target::Value(_), Example::Content(_))
            | (Target::KeyWithValue(..), Example::Text(_)) => {
                Err(InvalidRules::ExampleOfAnotherKind(rule.id.clone()))
            }
        }
    }
}

impl<'k> KeyReadings<'k> {
    pub(crate) fn of(key: &'k str) -> Self {
        let name = before_the_parameters(key);
        Self {
            whole: (key, KeyWords::of(key)),
            without_parameters: (name != key).then(|| (name, KeyWords::of(name))),
        }
    }

    fn each(&self) -> impl Iterator<Item = &(&'k str, KeyWords)> {
        iter::once(&self.whole).chain(&self.without_parameters)
    }
}

impl KeyNames {
    fn include(&self, key: &str, words: &KeyWords) -> bool {
        contain_any(words, &self.words)
            || self.whole.iter().any(|name| name.eq_ignore_ascii_case(key))
    }
}

impl ValueShape {
    pub(crate) fn accepts(&self, value: &str) -> bool {
        let value = value.trim_matches([' ', '\t', '\r', '\n']);
        self.patterns
            .iter()
            .any(|pattern| pattern.matches_the_whole(value))
            && self.check.is_none_or(|check| check.accepts(value))
    }
}

impl ValueCheck {
    fn accepts(self, value: &str) -> bool {
        match self {
            Self::Cpf => cpf::is_valid(value),
        }
    }
}

fn is_so_as_it_came_or_decoded(name: &str, is_so: impl Fn(&str) -> bool) -> bool {
    is_so(name) || decode_percents(name).is_some_and(|decoded| is_so(&decoded))
}

fn contain_any(words: &KeyWords, names: &[String]) -> bool {
    names.iter().any(|name| words.contain(name))
}

fn parse<'a, T: Deserialize<'a>>(text: &'a str) -> Result<T, InvalidRules> {
    yaml_serde::from_str(text).map_err(|error| InvalidRules::Unreadable(error.to_string()))
}

fn read_rule(rule: RuleInFile) -> Result<(Rule, Examples), InvalidRules> {
    if !is_easy_to_filter_by(&rule.id) {
        return Err(InvalidRules::InvalidId(rule.id));
    }
    if rule.description.trim().is_empty() {
        return Err(InvalidRules::WithoutDescription(rule.id));
    }
    if rule.examples.found.is_empty() || rule.examples.ignored.is_empty() {
        return Err(InvalidRules::WithoutExamples(rule.id));
    }
    let target = read_target(&rule)?;
    let read = Rule {
        id: rule.id,
        severity: rule.severity,
        description: rule.description,
        target,
    };
    Ok((read, rule.examples))
}

fn read_target(rule: &RuleInFile) -> Result<Target, InvalidRules> {
    let has_names = !rule.key_words.is_empty() || !rule.whole_keys.is_empty();
    let has_patterns = !rule.value_patterns.is_empty();
    match (has_names, has_patterns) {
        (_, false) if rule.value_check.is_some() => {
            Err(InvalidRules::CheckWithoutPatterns(rule.id.clone()))
        }
        (false, false) => Err(InvalidRules::WithoutTarget(rule.id.clone())),
        (true, false) => Ok(Target::Key(read_key_names(rule)?)),
        (false, true) => Ok(Target::Value(read_value_shape(rule)?)),
        (true, true) => Ok(Target::KeyWithValue(
            read_key_names(rule)?,
            read_value_shape(rule)?,
        )),
    }
}

fn read_key_names(rule: &RuleInFile) -> Result<KeyNames, InvalidRules> {
    Ok(KeyNames {
        words: read_names(rule.key_words.clone())?,
        whole: read_whole_keys(&rule.whole_keys)?,
    })
}

fn read_value_shape(rule: &RuleInFile) -> Result<ValueShape, InvalidRules> {
    Ok(ValueShape {
        patterns: read_patterns(&rule.value_patterns)?,
        check: rule.value_check,
    })
}

fn shapes_of_a_value(rules: &[Rule]) -> impl Iterator<Item = &ValueShape> {
    rules.iter().filter_map(|rule| match &rule.target {
        Target::Value(shape) => Some(shape),
        Target::Key(_) | Target::KeyWithValue(..) => None,
    })
}

fn read_whole_keys(keys: &[String]) -> Result<Vec<String>, InvalidRules> {
    let is_comparable = |key: &String| !key.is_empty() && key.is_ascii();
    match keys.iter().find(|key| !is_comparable(key)) {
        Some(key) => Err(InvalidRules::InvalidName(key.clone())),
        None => Ok(keys.to_vec()),
    }
}

fn read_patterns(patterns: &[String]) -> Result<Vec<ValuePattern>, InvalidRules> {
    patterns
        .iter()
        .map(|text| {
            ValuePattern::read(text).ok_or_else(|| InvalidRules::InvalidPattern(text.clone()))
        })
        .collect()
}

fn is_easy_to_filter_by(id: &str) -> bool {
    id.starts_with(|letter: char| letter.is_ascii_lowercase())
        && id
            .chars()
            .all(|letter| letter.is_ascii_lowercase() || letter.is_ascii_digit() || letter == '-')
}

fn read_names(names: Vec<String>) -> Result<Vec<String>, InvalidRules> {
    names
        .into_iter()
        .map(|name| {
            let is_a_word = |word: &str| {
                !word.is_empty()
                    && word
                        .chars()
                        .all(|letter| letter.is_ascii_lowercase() || letter.is_ascii_digit())
            };
            if name.split('_').all(is_a_word) {
                Ok(name.replace('_', ""))
            } else {
                Err(InvalidRules::InvalidName(name))
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const VALID: &str = "
version: 1
interface_text: [translations]
unless_words: [url]
rules:
  - id: password
    severity: high
    description: Uma senha.
    key_words: [password, nova_senha]
    whole_keys: [_senha]
    examples:
      found: [password, novaSenha, _senha]
      ignored: [passwordless, password_url, senha]
";

    fn refusal(old: &str, new: &str) -> InvalidRules {
        assert_eq!(VALID.matches(old).count(), 1, "{old}");
        Rules::read(&VALID.replace(old, new)).unwrap_err()
    }

    #[test]
    fn an_example_with_parameters_is_read_as_the_search_reads_it() {
        let found = "found: [password, novaSenha, _senha]";
        let with_parameters =
            "found: [password, novaSenha, _senha, 'password({\"url\":1})', '_senha({\"a\":1})']";
        assert!(Rules::read(&VALID.replace(found, with_parameters)).is_ok());
        let error = refusal("password_url, senha]", "password_url, 'password?url=1']");
        assert!(matches!(error, InvalidRules::ExampleNotIgnored { .. }));
    }

    #[test]
    fn the_rules_of_the_project_are_valid_and_these() {
        let rules = Rules::of_the_project().unwrap();
        let listed: Vec<_> = rules
            .list
            .iter()
            .map(|rule| (rule.id.as_str(), rule.severity))
            .collect();
        assert_eq!(
            listed,
            [
                ("password", Severity::High),
                ("access-token", Severity::High),
                ("token", Severity::Medium),
                ("secret", Severity::High),
                ("two-factor", Severity::High),
                ("cpf", Severity::Medium),
                ("cpf-document", Severity::Medium),
                ("admin-flag", Severity::Low),
                ("password-hash-value", Severity::High),
                ("private-key-value", Severity::High),
                ("two-factor-value", Severity::High),
                ("stripe-key-value", Severity::High),
                ("github-token-value", Severity::High),
                ("aws-key-id-value", Severity::Low),
                ("url-password-value", Severity::High),
                ("connection-value", Severity::High),
                ("jwt-value", Severity::Medium),
                ("cpf-value", Severity::Medium),
                ("email-value", Severity::Medium),
            ]
        );
    }

    fn keys_of(examples: &[Example]) -> Vec<&str> {
        examples
            .iter()
            .flat_map(|example| match example {
                Example::Text(key) => vec![key.as_str()],
                Example::Content(content) => content.keys().map(String::as_str).collect(),
            })
            .collect()
    }

    #[test]
    fn every_word_of_the_project_has_an_example_that_uses_it() {
        let uses = |examples: &[Example], name: &str| {
            keys_of(examples)
                .iter()
                .any(|key| KeyWords::of(key).contain(&name.replace('_', "")))
        };
        let file: RulesFile = parse(RULES_OF_THE_PROJECT).unwrap();
        for rule in &file.rules {
            for whole in &rule.whole_keys {
                assert!(
                    keys_of(&rule.examples.found).contains(&whole.as_str()),
                    "{}: {whole}",
                    rule.id
                );
            }
            for name in &rule.key_words {
                assert!(uses(&rule.examples.found, name), "{}: {name}", rule.id);
            }
        }
        for name in &file.unless_words {
            let is_used = |rule: &RuleInFile| uses(&rule.examples.ignored, name);
            assert!(file.rules.iter().any(is_used), "unless_words: {name}");
        }
    }

    #[test]
    fn a_rule_keeps_what_the_file_says() {
        let rules = Rules::read(VALID).unwrap().list;
        assert_eq!(rules[0].id, "password");
        assert_eq!(rules[0].severity, Severity::High);
        assert_eq!(rules[0].description, "Uma senha.");
    }

    #[test]
    fn a_file_that_does_not_have_the_format_is_refused() {
        for (old, new) in [
            ("version: 1\n", ""),
            ("version: 1", "version: um"),
            ("severity: high", "severity: critical"),
            ("severity: high\n", "severity: high\n    level: 3\n"),
            ("unless_words: [url]", "unles_words: [url]"),
            ("      ignored:", "      ignore:"),
            ("    description: Uma senha.\n", ""),
            ("rules:\n", "rules:\n  - ["),
        ] {
            let refused = refusal(old, new);
            assert!(
                matches!(refused, InvalidRules::Unreadable(_)),
                "{new}: {refused:?}"
            );
        }
        assert!(matches!(Rules::read(""), Err(InvalidRules::Unreadable(_))));
    }

    #[test]
    fn a_version_of_the_future_is_refused_even_with_fields_nobody_knows() {
        let future = VALID.replace("version: 1", "version: 2\nnew_field: 7");
        assert_eq!(Rules::read(&future), Err(InvalidRules::UnknownVersion(2)));
    }

    #[test]
    fn an_id_is_unique_and_easy_to_filter_by() {
        for id in [
            "Password",
            "pass word",
            "2fa",
            "senha_antiga",
            "-a",
            "ação",
            "\"\"",
        ] {
            let refused = refusal("id: password", &format!("id: {id}"));
            assert_eq!(
                refused,
                InvalidRules::InvalidId(id.replace('"', "")),
                "{id}"
            );
        }
        let rule = VALID.split("rules:\n").nth(1).unwrap();
        assert_eq!(
            Rules::read(&format!("{VALID}{rule}")),
            Err(InvalidRules::RepeatedId("password".to_owned()))
        );
    }

    #[test]
    fn a_rule_says_what_it_is_what_it_finds_and_what_it_ignores() {
        let id = || "password".to_owned();
        for (old, new, expected) in [
            (
                "description: Uma senha.",
                "description: \" \"",
                InvalidRules::WithoutDescription(id()),
            ),
            (
                "found: [password, novaSenha, _senha]",
                "found: []",
                InvalidRules::WithoutExamples(id()),
            ),
            (
                "ignored: [passwordless, password_url, senha]",
                "ignored: []",
                InvalidRules::WithoutExamples(id()),
            ),
            (
                "    key_words: [password, nova_senha]\n    whole_keys: [_senha]\n",
                "",
                InvalidRules::WithoutTarget(id()),
            ),
        ] {
            assert_eq!(refusal(old, new), expected);
        }
    }

    #[test]
    fn a_name_that_could_never_be_compared_is_refused() {
        for name in [
            "Password",
            "\"\"",
            "nova senha",
            "nova-senha",
            "_senha",
            "senha_",
            "nova__senha",
            "endereço",
        ] {
            for (old, field) in [
                ("[password, nova_senha]", "[password, nova_senha, NAME]"),
                ("[translations]", "[translations, NAME]"),
                ("[url]", "[url, NAME]"),
            ] {
                let refused = refusal(old, &field.replace("NAME", name));
                assert_eq!(
                    refused,
                    InvalidRules::InvalidName(name.replace('"', "")),
                    "{field}"
                );
            }
        }
        for whole in ["\"\"", "código"] {
            assert_eq!(
                refusal("[_senha]", &format!("[_senha, {whole}]")),
                InvalidRules::InvalidName(whole.replace('"', ""))
            );
        }
    }

    const VALID_FOR_VALUES: &str = r"
version: 1
interface_text: []
unless_words: []
rules:
  - id: cpf-value
    severity: medium
    description: Um CPF.
    value_patterns: ['[0-9]{3}-[0-9]{8}', '[0-9]{11}']
    value_check: cpf
    examples:
      found: ['529-98224725', '52998224725']
      ignored: ['52998224724', '529.98224725']
";

    #[test]
    fn a_rule_of_value_has_patterns_and_examples_of_values() {
        assert_eq!(
            Rules::read(VALID_FOR_VALUES).unwrap().list[0].id,
            "cpf-value"
        );
        let id = || "cpf-value".to_owned();
        for (old, new, expected) in [
            (
                "    severity: medium\n",
                "    severity: medium\n    key_words: [cpf]\n",
                InvalidRules::ExampleOfAnotherKind(id()),
            ),
            (
                "ignored: [",
                "ignored: [{cpf: '1'},",
                InvalidRules::ExampleOfAnotherKind(id()),
            ),
            (
                "['[0-9]{3}-[0-9]{8}', '[0-9]{11}']",
                "[]",
                InvalidRules::CheckWithoutPatterns(id()),
            ),
            (
                "'[0-9]{11}'",
                r"'\d{11}'",
                InvalidRules::InvalidPattern(r"\d{11}".to_owned()),
            ),
            (
                "found: [",
                "found: ['1',",
                InvalidRules::ExampleNotFound {
                    rule: id(),
                    example: "1".to_owned(),
                },
            ),
            (
                "ignored: [",
                "ignored: ['52998224725',",
                InvalidRules::ExampleNotIgnored {
                    rule: id(),
                    example: "52998224725".to_owned(),
                },
            ),
        ] {
            assert_eq!(VALID_FOR_VALUES.matches(old).count(), 1, "{old}");
            assert_eq!(
                Rules::read(&VALID_FOR_VALUES.replace(old, new)),
                Err(expected),
                "{new}"
            );
        }
    }

    const VALID_FOR_BOTH: &str = r"
version: 1
interface_text: []
unless_words: [mask]
rules:
  - id: document
    severity: medium
    description: Um CPF numa chave de documento.
    key_words: [document]
    whole_keys: [_doc]
    value_patterns: ['[0-9]{11}']
    value_check: cpf
    examples:
      found: [{document: '52998224725'}, {userDocument: 52998224725}, {_doc: [null, '52998224725']}]
      ignored: [{document: '52998224724'}, {number: '52998224725'}, {document_mask: '52998224725'}]
";

    #[test]
    fn a_rule_of_key_and_value_needs_the_two_and_shows_them_in_the_examples() {
        assert_eq!(Rules::read(VALID_FOR_BOTH).unwrap().list[0].id, "document");
        let id = || "document".to_owned();
        for (old, new, expected) in [
            (
                "found: [",
                "found: [document, ",
                InvalidRules::ExampleOfAnotherKind(id()),
            ),
            (
                "ignored: [",
                "ignored: ['52998224724', ",
                InvalidRules::ExampleOfAnotherKind(id()),
            ),
            (
                "found: [",
                "found: [{number: '52998224725'}, ",
                InvalidRules::ExampleNotFound {
                    rule: id(),
                    example: r#"{"number":"52998224725"}"#.to_owned(),
                },
            ),
            (
                "ignored: [",
                "ignored: [{list: [{document: 52998224725}]}, ",
                InvalidRules::ExampleNotIgnored {
                    rule: id(),
                    example: r#"{"list":[{"document":52998224725}]}"#.to_owned(),
                },
            ),
        ] {
            assert_eq!(VALID_FOR_BOTH.matches(old).count(), 1, "{old}");
            assert_eq!(
                Rules::read(&VALID_FOR_BOTH.replace(old, new)),
                Err(expected),
                "{new}"
            );
        }
        assert_eq!(
            refusal("found: [password,", "found: [{password: a1}, password,"),
            InvalidRules::ExampleOfAnotherKind("password".to_owned())
        );
    }

    #[test]
    fn an_example_counts_only_for_the_rule_that_has_it() {
        let with_a_flag = |found: &str, ignored: &str| {
            format!(
                "{VALID}  - id: flag
    severity: low
    description: Uma flag.
    whole_keys: [is_on]
    value_patterns: ['1']
    examples:
      found: [{found}]
      ignored: [{ignored}]
"
            )
        };
        assert!(Rules::read(&with_a_flag("{is_on: 1}", "{password: a1}")).is_ok());
        assert_eq!(
            Rules::read(&with_a_flag("{password: a1}", "{is_on: 0}")),
            Err(InvalidRules::ExampleNotFound {
                rule: "flag".to_owned(),
                example: r#"{"password":"a1"}"#.to_owned(),
            })
        );
    }

    #[test]
    fn a_check_is_known_and_only_goes_with_patterns() {
        let unknown = VALID_FOR_VALUES.replace("value_check: cpf", "value_check: cnpj");
        assert!(matches!(
            Rules::read(&unknown),
            Err(InvalidRules::Unreadable(_))
        ));
        assert_eq!(
            refusal(
                "    whole_keys: [_senha]\n",
                "    whole_keys: [_senha]\n    value_check: cpf\n"
            ),
            InvalidRules::CheckWithoutPatterns("password".to_owned())
        );
    }

    fn texts_of(example: &Example) -> Vec<String> {
        match example {
            Example::Text(text) => vec![text.clone()],
            Example::Content(content) => content
                .values()
                .map(|value| {
                    value
                        .as_str()
                        .map_or_else(|| value.to_string(), str::to_owned)
                })
                .collect(),
        }
    }

    #[test]
    fn every_pattern_of_the_project_has_an_example_that_only_it_finds() {
        let file: RulesFile = parse(RULES_OF_THE_PROJECT).unwrap();
        for rule in &file.rules {
            let patterns: Vec<_> = rule
                .value_patterns
                .iter()
                .map(|text| ValuePattern::read(text).unwrap())
                .collect();
            for (pattern, text) in patterns.iter().zip(&rule.value_patterns) {
                let is_its_own = |example: String| {
                    pattern.matches_the_whole(&example)
                        && patterns
                            .iter()
                            .filter(|other| other.matches_the_whole(&example))
                            .count()
                            == 1
                };
                assert!(
                    rule.examples
                        .found
                        .iter()
                        .flat_map(texts_of)
                        .any(is_its_own),
                    "{}: {text}",
                    rule.id
                );
            }
        }
    }

    #[test]
    fn a_name_that_a_rule_of_value_finds_is_data() {
        let file: RulesFile = parse(RULES_OF_THE_PROJECT).unwrap();
        let rules = Rules::of_the_project().unwrap();
        let mut examples = 0;
        let looks_only_at_the_value =
            |rule: &&RuleInFile| rule.key_words.is_empty() && rule.whole_keys.is_empty();
        for rule in file.rules.iter().filter(looks_only_at_the_value) {
            for example in &rule.examples.found {
                let name = example.to_string();
                let in_an_address = name.replace('%', "%25").replace('/', "%2F");
                assert!(rules.take_for_data(&name), "{}: {name}", rule.id);
                assert!(rules.take_for_data(&in_an_address), "{in_an_address}");
                let content = json!({name: null, in_an_address: null});
                let found = PageSearch::new((&rules).into(), content.to_string().len())
                    .find_in(&content, &[])
                    .unwrap();
                let paths: Vec<_> = found
                    .iter()
                    .filter(|finding| finding.rule.id == rule.id)
                    .map(|finding| finding.path.as_deref())
                    .collect();
                let positions = [Some(r#"["…0"]"#), Some(r#"["…1"]"#)];
                assert_eq!(paths, positions[..content.as_object().unwrap().len()]);
                examples += 1;
            }
        }
        assert!(examples > 10, "{examples}");
    }

    #[test]
    fn a_name_is_compared_with_the_percents_undone_once() {
        let rules = Rules::of_the_project().unwrap();
        for name in [
            "ana%40loja.exemplo",
            "529%2E982%2E247-25",
            "jos%E9%40loja.exemplo",
            "12%3345678",
            "ana@loja.exemplo%",
            "Leia: otpauth://totp/Caf%C3%A9?secret=SEGREDODEEXEMPLO",
        ] {
            assert!(rules.take_for_data(name), "{name}");
        }
        for name in [
            "ana%2540loja.exemplo",
            "100%",
            "desconto_%",
            "Pedidos%20%2810%29",
            "Loja%20%E2%80%94%20Pedidos",
        ] {
            assert!(!rules.take_for_data(name), "{name}");
        }
    }

    #[test]
    fn what_a_rule_with_a_key_looks_for_is_not_data() {
        let rules = Rules::of_the_project().unwrap();
        for name in [
            "password",
            "cpf",
            "access_token",
            "is_admin",
            "user.email",
            "true",
            "1",
        ] {
            assert!(!rules.take_for_data(name), "{name}");
        }
    }

    #[test]
    fn an_example_that_does_not_match_refuses_the_whole_file() {
        assert_eq!(
            refusal("found: [password,", "found: [senhas, password,"),
            InvalidRules::ExampleNotFound {
                rule: "password".to_owned(),
                example: "senhas".to_owned()
            }
        );
        assert_eq!(
            refusal("ignored: [", "ignored: [user_password, "),
            InvalidRules::ExampleNotIgnored {
                rule: "password".to_owned(),
                example: "user_password".to_owned()
            }
        );
    }
}
