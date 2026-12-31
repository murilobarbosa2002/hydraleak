use hydraleak::found_value::{
    FoundValue, KeptValue, MOST_VALUES_OF_A_PAGE_IN_MEBIBYTES, NameOrValue,
};
use hydraleak::visible_text::write_in_quotes;
use serde::Serialize;
use serde_json::Value;

const MOST_CHARACTERS_SHOWN: usize = 200;
const SPACE_BEFORE_A_VALUE: &str = "        ";

#[derive(Serialize)]
pub struct ValueInJson<'v> {
    value: Option<Text<'v>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    value_length: Option<usize>,
    found_in: &'static str,
}

#[derive(Serialize)]
#[serde(untagged)]
enum Text<'v> {
    Whole(&'v Value),
    Start(&'v str),
}

impl<'v> From<&'v FoundValue> for ValueInJson<'v> {
    fn from(found: &'v FoundValue) -> Self {
        let (value, value_length) = match &found.kept {
            KeptValue::Whole(value) => (Some(Text::Whole(value)), None),
            KeptValue::Cut { start, characters } => (Some(Text::Start(start)), Some(*characters)),
            KeptValue::AboveTheLimit => (None, None),
        };
        Self {
            value,
            value_length,
            found_in: match found.found_in {
                NameOrValue::Name => "name",
                NameOrValue::Value => "value",
            },
        }
    }
}

pub fn show_in_a_line(found: &FoundValue) -> String {
    let what = match found.found_in {
        NameOrValue::Name => "nome da chave",
        NameOrValue::Value => "valor",
    };
    let value = match &found.kept {
        KeptValue::Whole(Value::String(text)) => show_a_text(text, text.chars().count()),
        KeptValue::Whole(value) => value.to_string(),
        KeptValue::Cut { start, characters } => show_a_text(start, *characters),
        KeptValue::AboveTheLimit => {
            format!(
                "(omitido, porque os valores já somaram {MOST_VALUES_OF_A_PAGE_IN_MEBIBYTES} MiB)"
            )
        }
    };
    format!("{SPACE_BEFORE_A_VALUE}{what}: {value}")
}

fn show_a_text(text: &str, characters: usize) -> String {
    let shown: String = text.chars().take(MOST_CHARACTERS_SHOWN).collect();
    let quoted = write_in_quotes(&shown);
    if characters > MOST_CHARACTERS_SHOWN {
        format!("{quoted} ({MOST_CHARACTERS_SHOWN} de {characters} caracteres)")
    } else {
        quoted
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_above_the_limit_is_null_and_says_why_in_the_text() {
        let found = FoundValue {
            found_in: NameOrValue::Value,
            kept: KeptValue::AboveTheLimit,
        };
        assert_eq!(
            show_in_a_line(&found),
            "        valor: (omitido, porque os valores já somaram 10 MiB)"
        );
        assert_eq!(
            serde_json::to_string(&ValueInJson::from(&found)).unwrap(),
            r#"{"value":null,"found_in":"value"}"#
        );
    }
}
