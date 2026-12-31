use std::borrow::Cow;
use std::collections::BTreeSet;

use serde::Deserialize;
use serde::de::IgnoredAny;
use serde_json::Value;

use crate::extraction::Unreadable;
use crate::json_reader::LARGEST_PAYLOADS_OF_A_FRAMEWORK;
use crate::places::MOST_STEPS_IN_A_PATH;
use crate::whole_field::{ends_in_the_middle, has_a_whole_field};

const MOST_BYTES_OPENED_IN_A_PAGE: usize = LARGEST_PAYLOADS_OF_A_FRAMEWORK;
const STARTS_OF_JSON: [char; 2] = ['{', '['];
const QUOTE: char = '"';
const DIGITS_OF_A_CODE: usize = 4;
const SIGNS_THAT_SOME_FILES_ADD: [char; 2] = ['\u{feff}', '\0'];

#[derive(Debug, PartialEq)]
pub enum TextInside {
    NoJson,
    Json(Value),
    NotRead(Unreadable),
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct ClosedTexts {
    pub first: Option<String>,
    pub count: usize,
    pub failures: BTreeSet<Unreadable>,
}

impl TextInside {
    #[must_use]
    pub fn json(&self) -> Option<&Value> {
        match self {
            Self::Json(content) => Some(content),
            Self::NoJson | Self::NotRead(_) => None,
        }
    }
}

impl ClosedTexts {
    pub(crate) fn add(&mut self, failure: Unreadable, path: Option<String>) {
        if self.count == 0 {
            self.first = path;
        }
        self.count += 1;
        self.failures.insert(failure);
    }
}

pub struct TextOpener {
    bytes_left: usize,
}

impl Default for TextOpener {
    fn default() -> Self {
        Self {
            bytes_left: MOST_BYTES_OPENED_IN_A_PAGE,
        }
    }
}

impl TextOpener {
    pub fn open(&mut self, value: &Value, depth: usize) -> TextInside {
        let Value::String(text) = value else {
            return TextInside::NoJson;
        };
        let mut text = Cow::Borrowed(text.as_str());
        let mut bytes_in_quotes = 0;
        loop {
            let json = text.trim_matches(is_around_a_json);
            if json.starts_with(STARTS_OF_JSON) {
                return self.read(json, bytes_in_quotes, depth);
            }
            if !json.starts_with(QUOTE) {
                return TextInside::NoJson;
            }
            bytes_in_quotes += json.len();
            if bytes_in_quotes > self.bytes_left {
                return explain_a_quoted(json, Unreadable::TooLarge);
            }
            let inside = match serde_json::from_str::<String>(json) {
                Ok(inside) => inside,
                Err(error) if error.is_eof() => {
                    return explain_a_quoted(json, Unreadable::CutShort);
                }
                Err(_) => return explain_a_quoted(json, Unreadable::InvalidJson),
            };
            text = Cow::Owned(inside);
        }
    }

    fn read(&mut self, json: &str, bytes_in_quotes: usize, depth: usize) -> TextInside {
        let Some(bytes_left) = self.bytes_left.checked_sub(bytes_in_quotes + json.len()) else {
            return explain(json, Unreadable::TooLarge);
        };
        match serde_json::from_str::<Value>(json) {
            Ok(content) if depth + count_levels(&content) > MOST_STEPS_IN_A_PATH => {
                TextInside::NotRead(Unreadable::TooDeep)
            }
            Ok(content) => {
                self.bytes_left = bytes_left;
                TextInside::Json(content)
            }
            Err(_) => explain(json, Unreadable::InvalidJson),
        }
    }
}

fn is_around_a_json(sign: char) -> bool {
    sign.is_whitespace() || SIGNS_THAT_SOME_FILES_ADD.contains(&sign)
}

fn explain_a_quoted(json: &str, failure_of_a_whole_json: Unreadable) -> TextInside {
    let mut inside = json.to_owned();
    let mut bytes_left = MOST_BYTES_OPENED_IN_A_PAGE;
    while let Some(bytes) = bytes_left.checked_sub(inside.len()) {
        bytes_left = bytes;
        let (undone, end) = undo_the_quotes(&inside);
        undone
            .trim_matches(is_around_a_json)
            .clone_into(&mut inside);
        if inside.starts_with(STARTS_OF_JSON) {
            return match end {
                EndOfTheQuotes::AtTheEnd => explain(&inside, failure_of_a_whole_json),
                EndOfTheQuotes::BeforeAnotherText if is_whole(&inside) => TextInside::NoJson,
                EndOfTheQuotes::BeforeAnotherText => explain(&inside, Unreadable::InvalidJson),
            };
        }
        if !inside.starts_with(QUOTE) {
            return TextInside::NoJson;
        }
    }
    TextInside::NotRead(failure_of_a_whole_json)
}

enum EndOfTheQuotes {
    AtTheEnd,
    BeforeAnotherText,
}

fn undo_the_quotes(json: &str) -> (String, EndOfTheQuotes) {
    let mut signs = json.chars().skip(1);
    let mut undone = String::with_capacity(json.len());
    while let Some(sign) = signs.next() {
        undone.extend(match sign {
            QUOTE if signs.all(is_around_a_json) => break,
            QUOTE => return (undone, EndOfTheQuotes::BeforeAnotherText),
            '\\' => undo_an_escape(&mut signs),
            other => Some(other),
        });
    }
    (undone, EndOfTheQuotes::AtTheEnd)
}

fn undo_an_escape(signs: &mut impl Iterator<Item = char>) -> Option<char> {
    match signs.next()? {
        'n' => Some('\n'),
        'r' => Some('\r'),
        't' => Some('\t'),
        'u' => {
            let code: String = signs.take(DIGITS_OF_A_CODE).collect();
            let letter = u32::from_str_radix(&code, 16).ok().and_then(char::from_u32);
            (code.len() == DIGITS_OF_A_CODE).then(|| letter.unwrap_or(char::REPLACEMENT_CHARACTER))
        }
        other => Some(other),
    }
}

fn is_whole(json: &str) -> bool {
    serde_json::from_str::<IgnoredAny>(json).is_ok()
}

fn explain(json: &str, failure_of_a_whole_json: Unreadable) -> TextInside {
    if is_whole(json) && failure_of_a_whole_json != Unreadable::CutShort {
        TextInside::NotRead(failure_of_a_whole_json)
    } else if is_whole(json) || ends_in_the_middle(json) {
        explain_a_cut(json)
    } else if !has_something_after(json) && has_a_whole_field(json) {
        TextInside::NotRead(Unreadable::InvalidJson)
    } else {
        TextInside::NoJson
    }
}

fn explain_a_cut(json: &str) -> TextInside {
    let has_a_text = json
        .split_once(QUOTE)
        .is_some_and(|(_, rest)| rest.contains(char::is_alphanumeric));
    if has_a_text {
        TextInside::NotRead(Unreadable::CutShort)
    } else {
        TextInside::NoJson
    }
}

fn has_something_after(json: &str) -> bool {
    let mut first = serde_json::Deserializer::from_str(json);
    IgnoredAny::deserialize(&mut first).is_ok()
}

fn count_levels(value: &Value) -> usize {
    match value {
        Value::Object(fields) => 1 + fields.values().map(count_levels).max().unwrap_or(0),
        Value::Array(items) => 1 + items.iter().map(count_levels).max().unwrap_or(0),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => 0,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn open(text: &str) -> TextInside {
        TextOpener::default().open(&Value::from(text), 1)
    }

    fn lists(levels: usize) -> String {
        format!("{}{}", "[".repeat(levels), "]".repeat(levels))
    }

    fn objects(levels: usize) -> String {
        format!("{}1{}", r#"{"a":"#.repeat(levels), "}".repeat(levels))
    }

    #[test]
    fn a_text_that_is_a_whole_object_or_list_is_opened() {
        for (text, content) in [
            (r#"{"a":"b"}"#, json!({"a": "b"})),
            ("\n [1, 2] \t", json!([1, 2])),
            ("[]", json!([])),
            ("\u{feff}[1]\0", json!([1])),
            (r#""{\"a\":1}""#, json!({"a": 1})),
            (r#""\"[\\\"a\\\"]\"""#, json!(["a"])),
            (r#""\n{\"a\":1}\t""#, json!({"a": 1})),
            (r#""\ufeff{\"a\":1}""#, json!({"a": 1})),
            (r#""{\u0022a\u0022:1}""#, json!({"a": 1})),
        ] {
            assert_eq!(open(text), TextInside::Json(content), "{text}");
        }
    }

    #[test]
    fn a_text_that_is_not_a_json_stays_closed_without_a_failure() {
        for text in [
            "",
            " ",
            "Ana",
            "7",
            "null",
            r#""Ana""#,
            r#""Ana, disse"#,
            r#""[FedEx] entrega""#,
            r#""[FedEx] entrega"#,
            r#""{\"a\":\"b\"}" e mais"#,
            r#""Olá," disse {nome}"#,
            r#""\"\\\"\\\\\\\"Ana"#,
            r#""[]"#,
            r#""[52998224725]"#,
            "{nome}",
            "[FedEx] entrega",
            "[a-z]+",
            "{",
            "[",
            "[1,",
            "[[1,2",
            "{ ",
            r#"{"a":1} e mais"#,
            "[{",
            r#"{""#,
            r#"[""#,
            r#"[{""#,
            "[{},",
            r#"{"a":1}{"b":2}"#,
            "{\"a\":1}\n{\"b\":2}",
            r#"{"a":x"#,
            "{'a':1}",
        ] {
            assert_eq!(open(text), TextInside::NoJson, "{text}");
        }
        let mut opener = TextOpener::default();
        for value in [json!(null), json!(true), json!(7), json!([]), json!({})] {
            assert_eq!(opener.open(&value, 0), TextInside::NoJson, "{value}");
        }
    }

    #[test]
    fn a_json_that_was_not_read_says_why() {
        for (text, failure) in [
            (r#"{"a"#, Unreadable::CutShort),
            (r#"{"a":1,"#, Unreadable::CutShort),
            ("{\n  \"a\": [1", Unreadable::CutShort),
            (r#"[{"a":1}"#, Unreadable::CutShort),
            (r#"[ "a","#, Unreadable::CutShort),
            (r#"{"a":"\ud83d","b":"#, Unreadable::CutShort),
            (r#"{"a":12."#, Unreadable::CutShort),
            (r#"{"a":-"#, Unreadable::CutShort),
            (r#"{"a":1e+"#, Unreadable::CutShort),
            (r#"[["a","b"],["c"#, Unreadable::CutShort),
            (r#"[null,{"a":"b"#, Unreadable::CutShort),
            (r#""{\"a\":\"b"#, Unreadable::CutShort),
            (r#""{\"a\":\"b""#, Unreadable::CutShort),
            (r#""{\u0022a\u0022:\u0022b"#, Unreadable::CutShort),
            (r#""{\"a\":\"b\"}"#, Unreadable::CutShort),
            (r#""\"{\\\"a\\\":\\\"b"#, Unreadable::CutShort),
            (r#""{\"a\":\"\u00e"#, Unreadable::CutShort),
            (r#""{\"a\":12."#, Unreadable::CutShort),
            (r#""[\"a\",-"#, Unreadable::CutShort),
            (r#""{\"a\":\"b\",\"c\":1e+"#, Unreadable::CutShort),
            (r#""{\"a\":\"b\",\..."#, Unreadable::InvalidJson),
            (r#""{\"a\":\"b\",\"c":1}""#, Unreadable::CutShort),
            (
                r#""{\"a\":\"b\",\"c\":\"C:\Users\"}""#,
                Unreadable::InvalidJson,
            ),
            (
                "\"{\\\"a\\\":\\\"b\\\",\n\\\"c\\\":1}\"",
                Unreadable::InvalidJson,
            ),
            (r#"{"a":"b","c":NaN}"#, Unreadable::InvalidJson),
            (r#"{"a":"b",}"#, Unreadable::InvalidJson),
            ("{\"a\":\"b\",\"c\":\"d\ne\"}", Unreadable::InvalidJson),
            (r#"{"a":"b"..."#, Unreadable::InvalidJson),
            (r#"{"a":1e999}"#, Unreadable::InvalidJson),
            (r#"{"a":"\ud83d"}"#, Unreadable::InvalidJson),
            (&lists(128), Unreadable::InvalidJson),
        ] {
            assert_eq!(open(text), TextInside::NotRead(failure), "{text}");
        }
    }

    #[test]
    fn what_is_inside_a_text_counts_in_the_steps_of_the_path() {
        let too_deep = TextInside::NotRead(Unreadable::TooDeep);
        for text in [lists(100), objects(100)].map(Value::from) {
            let mut opener = TextOpener::default();
            assert!(opener.open(&text, 27).json().is_some(), "{text}");
            assert_eq!(opener.open(&text, 28), too_deep, "{text}");
        }
    }

    #[test]
    fn only_what_was_opened_counts_for_the_limit() {
        let mut opener = TextOpener { bytes_left: 10 };
        for (text, is_opened) in [("{abcdefgh}", false), ("[1,2,3]", true), ("[1]", true)] {
            let inside = opener.open(&Value::from(text), 1);
            assert_eq!(inside.json().is_some(), is_opened, "{text}");
        }
        for (text, inside) in [
            ("[]", TextInside::NotRead(Unreadable::TooLarge)),
            (r#"{"a"#, TextInside::NotRead(Unreadable::CutShort)),
            ("{nome}", TextInside::NoJson),
        ] {
            assert_eq!(opener.open(&Value::from(text), 1), inside, "{text}");
        }
    }

    #[test]
    fn the_closed_texts_keep_the_first_path_and_count_the_others() {
        let mut closed = ClosedTexts::default();
        closed.add(Unreadable::TooLarge, None);
        closed.add(Unreadable::CutShort, Some("b".to_owned()));
        closed.add(Unreadable::CutShort, Some("c".to_owned()));
        assert_eq!(closed.first, None);
        assert_eq!(closed.count, 3);
        assert!(
            closed
                .failures
                .into_iter()
                .eq([Unreadable::CutShort, Unreadable::TooLarge])
        );
    }

    #[test]
    fn a_text_in_quotes_only_counts_for_the_limit_if_it_has_a_json() {
        let quoted = |text: &str| Value::from(Value::from(text).to_string());
        let mut opener = TextOpener { bytes_left: 30 };
        for (text, is_opened) in [
            ("a common text", false),
            ("another common text", false),
            (r#"["a","b"]"#, true),
            ("[1]", false),
        ] {
            let inside = opener.open(&quoted(text), 1);
            assert_eq!(inside.json().is_some(), is_opened, "{text}");
        }
        assert_eq!(opener.bytes_left, 6);
    }

    #[test]
    fn broken_quotes_are_undone_up_to_a_limit() {
        let large = format!("\"\\\"{}", "a".repeat(MOST_BYTES_OPENED_IN_A_PAGE / 2 + 10));
        assert_eq!(open(&large), TextInside::NotRead(Unreadable::CutShort));
        assert_eq!(open(r#""\"aaaa"#), TextInside::NoJson);
    }
}
