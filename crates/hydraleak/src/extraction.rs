use std::collections::BTreeSet;
use std::fmt;

use serde_json::Value;

#[derive(Debug, Clone, PartialEq)]
pub enum Extraction {
    AnotherFramework,
    Recognized(Vec<Result<Payload, Unreadable>>),
}

impl Extraction {
    pub(crate) fn of(readings: Vec<Result<Payload, Unreadable>>) -> Self {
        if readings.is_empty() {
            Self::AnotherFramework
        } else {
            Self::Recognized(readings)
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Payload {
    pub content: Value,
    pub route: Option<String>,
    pub data_starts_at: &'static [&'static [&'static str]],
    pub left_out: LeftOut,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LeftOut {
    pub asked_for_later: BTreeSet<String>,
    pub failed_on_the_server: BTreeSet<String>,
}

impl LeftOut {
    pub fn append(&mut self, mut other: Self) {
        self.asked_for_later.append(&mut other.asked_for_later);
        self.failed_on_the_server
            .append(&mut other.failed_on_the_server);
    }
}

impl fmt::Debug for Payload {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Payload")
            .field("data_starts_at", &self.data_starts_at)
            .finish_non_exhaustive()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unreadable {
    CutShort,
    InvalidJson,
    UnexpectedShape,
    TooLarge,
    TooDeep,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn debugging_a_payload_does_not_show_what_the_page_has() {
        let payload = Payload {
            content: json!({"props": {"password": "senha-ficticia"}}),
            route: Some("/conta/token-ficticio".to_owned()),
            data_starts_at: &[&["props"]],
            left_out: LeftOut {
                asked_for_later: BTreeSet::from(["nome-ficticio".to_owned()]),
                failed_on_the_server: BTreeSet::from(["falha-ficticia".to_owned()]),
            },
        };
        let shown = format!("{:?}", Extraction::Recognized(vec![Ok(payload)]));
        assert!(
            !shown.contains("ficticia") && !shown.contains("ficticio"),
            "{shown}"
        );
    }
}
