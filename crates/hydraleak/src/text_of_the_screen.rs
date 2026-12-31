use serde_json::Value;

use crate::data_in_names::may_name_a_person;
use crate::findings::OnTheScreen;
use crate::har::Response;
use crate::json_in_text::TextOpener;
use crate::key_words::KeyWords;

const STATUSES_OF_A_REFUSED_FORM: [i64; 2] = [400, 422];
const WORDS_OF_TRANSLATIONS: [&str; 6] = [
    "locale",
    "locales",
    "i18n",
    "l10n",
    "translation",
    "translations",
];
const FOLDER_WITH_THE_NAME_OF_A_PERSON: &str = "lang";
const END_OF_A_FILE: &str = ".json";

pub fn find_text_of_the_screen(response: &Response, content: &Value) -> OnTheScreen {
    let was_refused = response
        .status
        .is_some_and(|status| STATUSES_OF_A_REFUSED_FORM.contains(&status));
    if was_refused {
        OnTheScreen::MessagesOfAForm
    } else if holds_translations(response.path())
        && has_only_texts(content, &mut TextOpener::default(), 0)
    {
        OnTheScreen::Everything
    } else {
        OnTheScreen::Nothing
    }
}

fn holds_translations(path: &str) -> bool {
    let names: Vec<_> = path
        .split('/')
        .map(|part| part.split(';').next().unwrap_or_default())
        .collect();
    let is_a_file = names
        .last()
        .is_some_and(|name| name.ends_with(END_OF_A_FILE));
    names.into_iter().any(|name| {
        let words = KeyWords::of(name);
        let has_a_word = WORDS_OF_TRANSLATIONS.iter().any(|word| words.contain(word));
        has_a_word && !may_name_a_person(name)
            || name == FOLDER_WITH_THE_NAME_OF_A_PERSON && is_a_file
    })
}

fn has_only_texts(content: &Value, texts: &mut TextOpener, depth: usize) -> bool {
    match content {
        Value::String(_) => texts
            .open(content, depth)
            .json()
            .is_none_or(|inside| has_only_texts(inside, texts, depth)),
        Value::Array(items) => items
            .iter()
            .all(|item| has_only_texts(item, texts, depth + 1)),
        Value::Object(fields) => fields
            .values()
            .all(|value| has_only_texts(value, texts, depth + 1)),
        Value::Null | Value::Bool(_) | Value::Number(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_texts_of_a_translation_share_the_limit_of_what_is_opened() {
        let one = Value::from(format!("[\"{}\"]", "a".repeat(4 * 1024 * 1024)));
        let with_a_number = Value::from("[7]");
        let mut texts = TextOpener::default();
        assert!(!has_only_texts(&with_a_number, &mut texts, 0));
        let many = Value::Array(vec![one.clone(), one.clone(), one, with_a_number]);
        assert!(!has_only_texts(&many, &mut texts, 0));
        let before_the_limit = texts.open(&Value::from("[1]"), 0);
        assert!(before_the_limit.json().is_some());
        let too_large = Value::from(format!("[\"{}\"]", "a".repeat(3 * 1024 * 1024)));
        assert!(texts.open(&too_large, 0).json().is_none());
    }
}
