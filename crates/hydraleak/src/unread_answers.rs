use serde_json::Value;

use crate::json_reader::JsonReader;
use crate::livewire;
use crate::media_type::UnreadFormat;
use crate::sveltekit;
use crate::unread_framework::UnreadFramework;

const STARTS_OF_NUXT: [&str; 2] = ["__NUXT_JSONP__(", "window.__NUXT__="];
const START_OF_SOLID: &str = ";0x";
const START_OF_A_TURBO_STREAM: &str = "[{";
const LOWEST_MARK_OF_TURBO: i64 = -7;
const STARTS_AFTER_A_TAG: [&str; 3] = ["{", "[", "\""];
const STARTS_OF_OTHER_ROWS: [&str; 5] = ["R\n", "r\n", "X\n", "x\n", "Hm\""];
const STARTS_WITHOUT_A_TAG: [&str; 3] = ["{", "[", "\"$"];
const STARTS_OF_THE_VERCEL_CHAT: [&str; 2] = [r#"{"messageId":"#, r#"{"toolCallId":"#];

pub fn find_in_a_text(text: &str) -> Option<UnreadFormat> {
    let framework = if starts_as_the_stream_of_react(text) {
        UnreadFramework::NextAppRouter
    } else if starts_with_one_of(text, &STARTS_OF_NUXT) {
        UnreadFramework::NuxtInJavaScript
    } else if starts_as_the_stream_of_solid(text) {
        UnreadFramework::SolidStart
    } else if starts_as_a_turbo_stream_with_later_data(text) {
        UnreadFramework::RemixAndReactRouter
    } else {
        return None;
    };
    Some(UnreadFormat::Framework(framework))
}

pub fn find_in_a_json(content: &Value) -> Option<UnreadFormat> {
    let framework = if livewire::is_an_update(content) {
        return Some(UnreadFormat::LivewireUpdate);
    } else if livewire::is_an_old_update(content) {
        UnreadFramework::OldLivewire
    } else if sveltekit::is_an_answer_with_data(content) {
        UnreadFramework::SvelteKit
    } else if is_a_turbo_stream(content) {
        UnreadFramework::RemixAndReactRouter
    } else {
        return None;
    };
    Some(UnreadFormat::Framework(framework))
}

fn starts_with_one_of(text: &str, starts: &[&str]) -> bool {
    starts.iter().any(|start| text.starts_with(start))
}

fn starts_as_the_stream_of_react(text: &str) -> bool {
    let Some((id, row)) = text.split_once(':') else {
        return false;
    };
    let number = id
        .strip_prefix(|letter: char| letter.is_ascii_uppercase())
        .unwrap_or(id);
    let value = row.trim_start_matches(|letter: char| letter.is_ascii_uppercase());
    let has_a_tag_after = value.len() < row.len();
    let is_a_long_text = row
        .strip_prefix('T')
        .and_then(|row| row.split_once(','))
        .is_some_and(|(size, _)| is_hexadecimal(size));
    let is_a_value = if has_a_tag_after || number.len() < id.len() {
        starts_with_one_of(value, &STARTS_AFTER_A_TAG)
    } else {
        starts_with_one_of(value, &STARTS_WITHOUT_A_TAG)
            && !starts_with_one_of(value, &STARTS_OF_THE_VERCEL_CHAT)
    };
    let is_numbered = is_hexadecimal(number) || (id.is_empty() && has_a_tag_after);
    let is_another_row = starts_with_one_of(row, &STARTS_OF_OTHER_ROWS);
    is_numbered && (is_a_long_text || is_a_value || is_another_row)
}

fn starts_as_the_stream_of_solid(text: &str) -> bool {
    text.strip_prefix(START_OF_SOLID)
        .and_then(|text| text.split_once(';'))
        .is_some_and(|(size, _)| is_hexadecimal(size))
}

fn starts_as_a_turbo_stream_with_later_data(text: &str) -> bool {
    if !text.starts_with(START_OF_A_TURBO_STREAM) {
        return false;
    }
    text.split_once('\n')
        .and_then(|(first_line, _)| JsonReader::new().read(first_line).ok())
        .is_some_and(|content| is_a_turbo_stream(&content))
}

fn is_hexadecimal(text: &str) -> bool {
    !text.is_empty()
        && text
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

fn is_a_turbo_stream(content: &Value) -> bool {
    let Some(items) = content.as_array() else {
        return false;
    };
    let names_a_text = |key: &str| {
        let position = key.strip_prefix('_').unwrap_or(key).parse::<usize>();
        position.is_ok_and(|position| items.get(position).is_some_and(Value::is_string))
    };
    let is_a_position = |value: &Value| {
        value.as_i64().is_some_and(|position| {
            position >= LOWEST_MARK_OF_TURBO
                && usize::try_from(position).map_or(true, |position| position < items.len())
        })
    };
    let starts_with_a_field = items
        .first()
        .and_then(Value::as_object)
        .is_some_and(|root| !root.is_empty());
    starts_with_a_field
        && items
            .iter()
            .filter_map(Value::as_object)
            .flatten()
            .all(|(key, value)| names_a_text(key) && is_a_position(value))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn the_stream_of_react_is_known_by_its_first_row_in_every_version() {
        for text in [
            "0:{\"a\":1}",
            "0:[\"$\",\"div\",null,{}]",
            "1:\"$Sreact.fragment\"\n0:{}",
            "2a:I[123,[],\"a\"]",
            ":HL[\"/a.css\",\"style\"]\n0:{}",
            "1:T4b0,um texto longo",
            "3:E{\"digest\":\"a\"}",
            "J0:[\"$\",\"div\",null,{}]",
            "M1:{\"id\":\"a\"}",
            "S2:\"react.suspense\"",
            ":HD\"https://loja.exemplo\"",
            ":Hm\"/a.js\"\n0:{}",
            "1:R\n0:{\"a\":\"$1\"}",
        ] {
            let found = find_in_a_text(text);
            let expected = UnreadFormat::Framework(UnreadFramework::NextAppRouter);
            assert_eq!(found, Some(expected), "{text}");
        }
    }

    #[test]
    fn a_text_that_only_looks_like_a_known_format_is_a_common_text() {
        for text in [
            "",
            ":",
            "12:30 reunião",
            "0: {\"a\":1}",
            "a: \"b\"",
            "nome:\"Ana\"",
            "0:\"Olá, \"\n0:\"Ana\"",
            "f:{\"messageId\":\"a\"}\n0:\"Olá, \"",
            "9:{\"toolCallId\":\"a\"}",
            ";0x",
            ";0x0000002c",
            ";0xZZ;a",
            "[{\"a\":1}]\n[{\"a\":2}]",
            "[{\n\"_1\":2},\"a\"]",
            ":\"a\"",
            ":{\"a\":1}",
            "J:{\"a\":1}",
            "J:I[1]",
            "JJ0:{\"a\":1}",
            "1A:{\"a\":1}",
            "1:Tarde, 2:Noite",
            "1:T,a",
            "https://loja.exemplo",
            "a = window.__NUXT__={}",
            "window.__NUXT_CONFIG__={}",
        ] {
            assert_eq!(find_in_a_text(text), None, "{text}");
        }
    }

    #[test]
    fn a_turbo_stream_is_a_list_whose_objects_only_have_positions() {
        let expected = Some(UnreadFormat::Framework(
            UnreadFramework::RemixAndReactRouter,
        ));
        for content in [
            json!([{"_1": 2}, "routes/a", {"_3": 4}, "data", "a1"]),
            json!([{"1": 2}, "routes/a", {"3": 4}, "data", "a1"]),
            json!([{"_1": 2, "_3": 4}, "a", "b", "c", "d"]),
            json!([{"_1": -7}, "a"]),
            json!([{"_1": -1}, "a"]),
        ] {
            assert_eq!(find_in_a_json(&content), expected, "{content}");
        }
        for content in [
            json!([]),
            json!([{}]),
            json!({"_1": 2}),
            json!([["_1", 2], "a"]),
            json!([{"_1": 2}]),
            json!([{"_1": 2}, "a"]),
            json!([{"_1": 1}, 7]),
            json!([{"_1": -8}, "a"]),
            json!([{"_1": "a"}, "a"]),
            json!([{"_1": 1, "nome": 1}, "a"]),
            json!([{"_1": 1, "_9": 1}, "a"]),
            json!([{"101": 5, "102": 8}, "a"]),
            json!([{"1": 2}, "nome", "senha", {"password": "inventada-1"}]),
            json!([{"_a": 1}, "a"]),
        ] {
            assert_eq!(find_in_a_json(&content), None, "{content}");
        }
    }

    #[test]
    fn an_update_of_the_old_livewire_is_known_in_its_two_forms() {
        let expected = Some(UnreadFormat::Framework(UnreadFramework::OldLivewire));
        for update in [
            json!({"effects": {"html": "<div>"}, "serverMemo": {"checksum": "a"}}),
            json!({"id": "a", "name": "conta", "dom": "<div>", "data": {}, "checksum": "a"}),
            json!({"dom": "<div>", "data": [], "checksum": "a"}),
        ] {
            assert_eq!(find_in_a_json(&update), expected, "{update}");
        }
        for other in [
            json!({"effects": {"html": "<div>"}}),
            json!({"serverMemo": {"data": {}}}),
            json!({"dom": "<div>"}),
            json!({"dom": null, "checksum": "a"}),
            json!({"checksum": "a", "data": {}}),
            json!({"effects": [], "serverMemo": {}}),
            json!({"effects": {}, "serverMemo": "a"}),
            json!([{"effects": {}, "serverMemo": {}}]),
        ] {
            assert_eq!(find_in_a_json(&other), None, "{other}");
        }
    }
}
