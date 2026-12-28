use std::collections::HashSet;

use serde::Deserialize;

use crate::key_words::KeyWords;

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
    key_words: Vec<String>,
    whole_keys: Vec<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Rules {
    interface_text: Vec<String>,
    unless_words: Vec<String>,
    list: Vec<Rule>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum InvalidRules {
    Unreadable(String),
    UnknownVersion(u64),
    InvalidId(String),
    RepeatedId(String),
    WithoutDescription(String),
    WithoutNames(String),
    WithoutExamples(String),
    InvalidName(String),
    ExampleNotFound { rule: String, key: String },
    ExampleNotIgnored { rule: String, key: String },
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
    examples: Examples,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Examples {
    found: Vec<String>,
    ignored: Vec<String>,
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
        let rules = Self {
            interface_text: read_names(file.interface_text)?,
            unless_words: read_names(file.unless_words)?,
            list,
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

    pub(crate) fn matching(&self, key: &str, words: &KeyWords) -> impl Iterator<Item = &Rule> {
        let is_harmless = contain_any(words, &self.unless_words);
        self.list
            .iter()
            .filter(move |rule| !is_harmless && rule.matches(key, words))
    }

    pub(crate) fn hold_text_of_the_screen(&self, words: &KeyWords) -> bool {
        contain_any(words, &self.interface_text)
    }

    fn check_examples(&self, rule: &Rule, examples: &Examples) -> Result<(), InvalidRules> {
        let is_found = |key: &String| {
            self.matching(key, &KeyWords::of(key))
                .any(|found| found.id == rule.id)
        };
        if let Some(key) = examples.found.iter().find(|key| !is_found(key)) {
            return Err(InvalidRules::ExampleNotFound {
                rule: rule.id.clone(),
                key: key.clone(),
            });
        }
        if let Some(key) = examples.ignored.iter().find(|key| is_found(key)) {
            return Err(InvalidRules::ExampleNotIgnored {
                rule: rule.id.clone(),
                key: key.clone(),
            });
        }
        Ok(())
    }
}

impl Rule {
    fn matches(&self, key: &str, words: &KeyWords) -> bool {
        contain_any(words, &self.key_words)
            || self
                .whole_keys
                .iter()
                .any(|whole| whole.eq_ignore_ascii_case(key))
    }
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
    if rule.key_words.is_empty() && rule.whole_keys.is_empty() {
        return Err(InvalidRules::WithoutNames(rule.id));
    }
    if rule.examples.found.is_empty() || rule.examples.ignored.is_empty() {
        return Err(InvalidRules::WithoutExamples(rule.id));
    }
    let is_comparable = |key: &String| !key.is_empty() && key.is_ascii();
    if let Some(key) = rule.whole_keys.iter().find(|key| !is_comparable(key)) {
        return Err(InvalidRules::InvalidName(key.clone()));
    }
    let read = Rule {
        id: rule.id,
        severity: rule.severity,
        description: rule.description,
        key_words: read_names(rule.key_words)?,
        whole_keys: rule.whole_keys,
    };
    Ok((read, rule.examples))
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
            ]
        );
    }

    #[test]
    fn every_word_of_the_project_has_an_example_that_uses_it() {
        let uses = |examples: &[String], name: &str| {
            examples
                .iter()
                .any(|key| KeyWords::of(key).contain(&name.replace('_', "")))
        };
        let file: RulesFile = parse(RULES_OF_THE_PROJECT).unwrap();
        for rule in &file.rules {
            for whole in &rule.whole_keys {
                assert!(rule.examples.found.contains(whole), "{}: {whole}", rule.id);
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
                InvalidRules::WithoutNames(id()),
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

    #[test]
    fn an_example_that_does_not_match_refuses_the_whole_file() {
        assert_eq!(
            refusal("found: [password,", "found: [senhas, password,"),
            InvalidRules::ExampleNotFound {
                rule: "password".to_owned(),
                key: "senhas".to_owned()
            }
        );
        assert_eq!(
            refusal("ignored: [", "ignored: [user_password, "),
            InvalidRules::ExampleNotIgnored {
                rule: "password".to_owned(),
                key: "user_password".to_owned()
            }
        );
    }
}
