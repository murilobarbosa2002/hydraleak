use std::borrow::Cow;
use std::path::Path;

use hydraleak::address::{show_address, show_method};
use hydraleak::har::Response;
use hydraleak::rules::Rules;
use hydraleak::visible_text::escape_what_the_terminal_would_obey;
use serde::Serialize;

use crate::reading::STANDARD_INPUT;

const WITHOUT_AN_ADDRESS: &str = "(sem endereço)";

pub struct Source<'s> {
    pub name: Cow<'s, str>,
    pub response: Option<PlaceInAFile>,
    shown_file: Option<String>,
}

#[derive(Default, Serialize)]
pub struct PlaceInAFile {
    method: Option<String>,
    url: Option<String>,
    pub entry: usize,
}

#[derive(Clone, Copy)]
pub enum Files {
    One,
    Many,
}

impl PlaceInAFile {
    pub fn of(response: &Response, rules: &Rules) -> Self {
        Self {
            method: response
                .method
                .as_deref()
                .map(show_method)
                .map(str::to_owned),
            url: response.url.as_deref().map(|url| show_address(url, rules)),
            entry: response.position,
        }
    }

    pub fn request(&self) -> (Option<&str>, Option<&str>) {
        (self.method.as_deref(), self.url.as_deref())
    }

    fn show(&self) -> [String; 2] {
        let request = match self.request() {
            (Some(method), Some(url)) => format!("{method} {url}"),
            (Some(method), None) => format!("{method} {WITHOUT_AN_ADDRESS}"),
            (None, url) => url.unwrap_or(WITHOUT_AN_ADDRESS).to_owned(),
        };
        [format!("resposta {}", self.entry), request]
    }
}

impl<'s> From<&'s Path> for Source<'s> {
    fn from(file: &'s Path) -> Self {
        let name = file.to_string_lossy();
        let shown = if file.as_os_str() == STANDARD_INPUT {
            "(entrada padrão)".to_owned()
        } else {
            escape_what_the_terminal_would_obey(&name)
        };
        Self {
            name,
            response: None,
            shown_file: Some(shown),
        }
    }
}

impl<'s> Source<'s> {
    pub fn of_a_response(file: &'s Path, files: Files, response: PlaceInAFile) -> Self {
        let whole_file = Self::from(file);
        Self {
            response: Some(response),
            shown_file: match files {
                Files::One => None,
                Files::Many => whole_file.shown_file,
            },
            name: whole_file.name,
        }
    }

    pub fn in_a_line(&self) -> String {
        self.show_with("  ")
    }

    pub fn in_a_message(&self) -> String {
        self.show_with(", ")
    }

    fn show_with(&self, between: &str) -> String {
        let response = self.response.iter().flat_map(PlaceInAFile::show);
        let parts: Vec<_> = self.shown_file.iter().cloned().chain(response).collect();
        parts.join(between)
    }
}
