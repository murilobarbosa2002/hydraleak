use serde_json::Value;

use crate::data_in_names::may_name_a_person;
use crate::findings::OnTheScreen;
use crate::har::Response;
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
    } else if has_only_texts(content) && holds_translations(response.path()) {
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

fn has_only_texts(content: &Value) -> bool {
    match content {
        Value::String(_) => true,
        Value::Array(items) => items.iter().all(has_only_texts),
        Value::Object(fields) => fields.values().all(has_only_texts),
        Value::Null | Value::Bool(_) | Value::Number(_) => false,
    }
}
