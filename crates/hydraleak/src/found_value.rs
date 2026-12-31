use std::fmt;

use serde_json::Value;

const MOST_BYTES_OF_A_VALUE: usize = 8 * 1024;
pub const MOST_VALUES_OF_A_PAGE_IN_MEBIBYTES: usize = 10;
const MOST_BYTES_OF_VALUES_IN_A_PAGE: usize = MOST_VALUES_OF_A_PAGE_IN_MEBIBYTES * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Values {
    LeftOut,
    Kept,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NameOrValue {
    Name,
    Value,
}

#[derive(PartialEq, Eq)]
pub struct FoundValue {
    pub found_in: NameOrValue,
    pub kept: KeptValue,
}

#[derive(PartialEq, Eq)]
pub enum KeptValue {
    Whole(Value),
    Cut { start: String, characters: usize },
    AboveTheLimit,
}

#[derive(Clone, Copy)]
pub(crate) enum Found<'p> {
    InTheName(&'p str),
    InTheValue(&'p Value),
}

pub(crate) struct ValueKeeper {
    values: Values,
    bytes_left: usize,
}

impl fmt::Debug for FoundValue {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("FoundValue")
            .field("found_in", &self.found_in)
            .finish_non_exhaustive()
    }
}

impl ValueKeeper {
    pub(crate) fn new(values: Values) -> Self {
        Self {
            values,
            bytes_left: MOST_BYTES_OF_VALUES_IN_A_PAGE,
        }
    }

    pub(crate) fn keep(&mut self, found: Found) -> Option<Box<FoundValue>> {
        match self.values {
            Values::LeftOut => None,
            Values::Kept => Some(Box::new(match found {
                Found::InTheName(name) => FoundValue {
                    found_in: NameOrValue::Name,
                    kept: self.keep_a_text(name),
                },
                Found::InTheValue(value) => FoundValue {
                    found_in: NameOrValue::Value,
                    kept: match value {
                        Value::String(text) => self.keep_a_text(text),
                        Value::Null
                        | Value::Bool(_)
                        | Value::Number(_)
                        | Value::Array(_)
                        | Value::Object(_) => KeptValue::Whole(value.clone()),
                    },
                },
            })),
        }
    }

    fn keep_a_text(&mut self, text: &str) -> KeptValue {
        let end = (0..=text.len().min(MOST_BYTES_OF_A_VALUE))
            .rfind(|end| text.is_char_boundary(*end))
            .unwrap_or_default();
        let Some(bytes_left) = self.bytes_left.checked_sub(end) else {
            return KeptValue::AboveTheLimit;
        };
        self.bytes_left = bytes_left;
        let start = text[..end].to_owned();
        if end == text.len() {
            KeptValue::Whole(Value::from(start))
        } else {
            KeptValue::Cut {
                start,
                characters: text.chars().count(),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_does_not_fit_in_the_limit_is_left_out_and_a_smaller_one_still_fits() {
        let mut keeper = ValueKeeper {
            values: Values::Kept,
            bytes_left: 5,
        };
        let mut keep = |text| keeper.keep(Found::InTheName(text)).unwrap().kept;
        assert!(keep("abc") == KeptValue::Whole(Value::from("abc")));
        assert!(keep("def") == KeptValue::AboveTheLimit);
        assert!(keep("gh") == KeptValue::Whole(Value::from("gh")));
        assert!(keep("i") == KeptValue::AboveTheLimit);
    }

    #[test]
    fn a_text_longer_than_the_limit_is_cut_between_two_letters() {
        let most = MOST_BYTES_OF_A_VALUE;
        let mut keeper = ValueKeeper::new(Values::Kept);
        let mut keep = |text: &str| keeper.keep(Found::InTheName(text)).unwrap().kept;
        let exact = "a".repeat(most);
        assert!(keep(&exact) == KeptValue::Whole(Value::from(exact)));
        for (text, start) in [
            ("a".repeat(most + 1), most),
            (format!("a{}", "é".repeat(most)), most - 1),
        ] {
            let KeptValue::Cut {
                start: kept,
                characters,
            } = keep(&text)
            else {
                panic!("o texto não foi cortado");
            };
            assert_eq!((kept.as_str(), characters), (&text[..start], most + 1));
        }
    }

    #[test]
    fn debugging_a_value_does_not_show_it() {
        let kept = ValueKeeper::new(Values::Kept).keep(Found::InTheName("inventada-1"));
        let shown = format!("{kept:?}");
        assert!(
            shown.contains("Name") && !shown.contains("inventada"),
            "{shown}"
        );
    }
}
