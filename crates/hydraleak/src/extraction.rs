use std::collections::BTreeSet;
use std::fmt;

use serde_json::Value;

use crate::address::show_address;
use crate::framework::Framework;

pub const HIDDEN_NAME: &str = "…";
const STARTS_OF_AN_ADDRESS: [&str; 3] = ["/", "http://", "https://"];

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
    pub address_of_the_data: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LeftOut {
    pub asked_for_later: BTreeSet<String>,
    pub failed_on_the_server: BTreeSet<String>,
}

impl LeftOut {
    #[must_use]
    pub(crate) fn hiding(self, is_data: impl Fn(&str) -> bool) -> Self {
        let hide = |names: BTreeSet<String>| {
            names
                .iter()
                .map(|name| hide_data_in(name, &is_data))
                .collect()
        };
        Self {
            asked_for_later: hide(self.asked_for_later),
            failed_on_the_server: hide(self.failed_on_the_server),
        }
    }

    #[must_use]
    pub(crate) fn with_only_the_route_of_an_address(self, framework: Framework) -> Self {
        let cites_addresses = match framework {
            Framework::Nuxt => true,
            Framework::Inertia | Framework::Livewire | Framework::NextPagesRouter => false,
        };
        let show = |names: BTreeSet<String>, are_addresses: bool| {
            names
                .into_iter()
                .map(|name| {
                    if are_addresses || is_an_address(&name) {
                        show_address(&name)
                    } else {
                        name
                    }
                })
                .collect()
        };
        Self {
            asked_for_later: show(self.asked_for_later, cites_addresses),
            failed_on_the_server: show(self.failed_on_the_server, false),
        }
    }

    pub(crate) fn bytes(&self, around_a_name: usize) -> usize {
        self.asked_for_later
            .iter()
            .chain(&self.failed_on_the_server)
            .map(|name| name.len() + around_a_name)
            .sum()
    }

    pub fn append(&mut self, mut other: Self) {
        self.asked_for_later.append(&mut other.asked_for_later);
        self.failed_on_the_server
            .append(&mut other.failed_on_the_server);
    }
}

fn hide_data_in(name: &str, is_data: impl Fn(&str) -> bool) -> String {
    let hide = |text| if is_data(text) { HIDDEN_NAME } else { text };
    if !name.contains('?') && is_an_address(name) {
        name.split('/').map(hide).collect::<Vec<_>>().join("/")
    } else {
        hide(name).to_owned()
    }
}

fn is_an_address(name: &str) -> bool {
    STARTS_OF_AN_ADDRESS
        .iter()
        .any(|start| name.starts_with(start))
}

impl fmt::Debug for Payload {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Payload")
            .field("data_starts_at", &self.data_starts_at)
            .finish_non_exhaustive()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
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
    fn a_name_that_is_data_leaves_whole_and_an_address_loses_only_the_piece() {
        for (name, shown) in [
            ("orders", "orders"),
            ("users.ana.permissions", "…"),
            ("a/ana/b", "…"),
            ("/clientes/ana/_payload.json", "/clientes/…/_payload.json"),
            ("https://ana/a//b/", "https://…/a//b/"),
            ("/ana", "/…"),
            ("otpauth://ana/b", "…"),
            ("a://b/ana/c", "…"),
            ("https://loja.exemplo/?a=b/ana", "…"),
        ] {
            let names = BTreeSet::from([name.to_owned()]);
            let left_out = LeftOut {
                asked_for_later: names.clone(),
                failed_on_the_server: names,
            };
            let hidden = left_out.hiding(|name| name.contains("ana"));
            assert!(hidden.asked_for_later.iter().eq([shown]), "{name}");
            assert!(hidden.failed_on_the_server.iter().eq([shown]), "{name}");
        }
    }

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
            address_of_the_data: Some("/dados-ficticios".to_owned()),
        };
        let shown = format!("{:?}", Extraction::Recognized(vec![Ok(payload)]));
        assert!(
            !shown.contains("ficticia") && !shown.contains("ficticio"),
            "{shown}"
        );
    }
}
