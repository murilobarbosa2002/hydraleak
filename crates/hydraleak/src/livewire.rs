use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::Value;

use crate::extraction::{Extraction, LeftOut, Payload, Unreadable};
use crate::html_pieces::{Piece, Tag, read_pieces};
use crate::json_reader::JsonReader;

const COMPONENTS: &str = "components";
const SNAPSHOT: &str = "snapshot";
const SKIP: &str = "skip";
const MARK: &str = "wire:snapshot";
const EFFECTS_MARK: &str = "wire:effects";
const ATTRIBUTES_THAT_LOAD_LATER: [&str; 2] = ["x-intersect", "x-init"];
const CALL_THAT_LOADS_LATER: &str = "__lazyLoad('";
const DATA: &str = "data";
const MEMO: &str = "memo";
const EFFECTS: &str = "effects";
const MEMO_OF_THE_SECOND: &str = "serverMemo";
const HTML_OF_THE_FIRST: &str = "dom";
const CHECKSUM: &str = "checksum";
const PARAMETERS: &str = "forMount";
const SLOTS: &str = "slots";
const TYPE_OF_THE_VALUE: &str = "s";
const NAMES_FROM_THE_FRAMEWORK: [&str; 5] = [
    "bindings",
    "bindingsDirectives",
    "children",
    "generatedAttributes",
    "islands",
];
const NAMES_OF_WHAT_THE_FRAMEWORK_LISTENS_TO: [&str; 3] = ["@", "x-on:", "wire:"];
const WHERE_THE_DATA_STARTS: &[&[&str]] = &[&[DATA]];
const WHERE_THE_PARAMETERS_START: &[&[&str]] = &[&[DATA, PARAMETERS]];

type Reading = Result<Payload, Unreadable>;

#[must_use]
pub fn extract(html: &str) -> Extraction {
    let mut json = JsonReader::new();
    let mut readings = read_page(html, &mut json);
    let mut position = 0;
    while let Some(reading) = readings.get(position) {
        let inside: Vec<_> = find_pages_inside(reading)
            .flat_map(|page| read_page(page, &mut json))
            .collect();
        readings.extend(inside);
        position += 1;
    }
    Extraction::of(readings)
}

fn read_page(html: &str, json: &mut JsonReader) -> Vec<Reading> {
    let mut readings = Vec::new();
    read_pieces(html, |piece| match piece {
        Piece::Tag(tag) | Piece::Script(tag, _) | Piece::CutScript(tag, _) => {
            readings.extend(read_components(&tag, json));
        }
        Piece::CutTag(tag) if tag.to_ascii_lowercase().contains(MARK) => {
            readings.push(Err(Unreadable::CutShort));
        }
        Piece::CutTag(_) => {}
    });
    readings
}

fn find_pages_inside(reading: &Reading) -> impl Iterator<Item = &str> {
    reading
        .iter()
        .filter_map(|payload| payload.content[MEMO][SLOTS].as_array())
        .flatten()
        .filter_map(|slot| slot["content"].as_str())
}

fn read_components(tag: &Tag, json: &mut JsonReader) -> Vec<Reading> {
    let snapshots = tag.values_of(MARK);
    if snapshots.is_empty() {
        return Vec::new();
    }
    let mut effects = tag.values_of(EFFECTS_MARK).into_iter();
    let mut readings = Vec::new();
    for snapshot in snapshots {
        let effects = effects.next().map(|text| read_json(&text, json));
        let snapshot = read_json(&snapshot, json);
        let (effects, failure) = match effects.transpose() {
            Ok(effects) => (effects, None),
            Err(failure) => (None, Some(Err(failure))),
        };
        readings.push(snapshot.and_then(|snapshot| read_component(snapshot, effects)));
        readings.extend(failure);
    }
    for attribute in ATTRIBUTES_THAT_LOAD_LATER {
        for code in tag.values_of(attribute) {
            readings.extend(find_parameters(&code).map(|encoded| read_parameters(encoded, json)));
        }
    }
    readings
}

fn read_json(text: &str, json: &mut JsonReader) -> Result<Value, Unreadable> {
    if text.trim().is_empty() {
        return Err(Unreadable::InvalidJson);
    }
    json.read(text)
}

pub fn is_an_update(content: &Value) -> bool {
    content[COMPONENTS].as_array().is_some_and(|components| {
        let has_a_snapshot = |component: &Value| component[SNAPSHOT].is_string();
        let was_skipped = |component: &Value| component[SKIP] == true;
        components.iter().any(has_a_snapshot)
            && components
                .iter()
                .all(|component| has_a_snapshot(component) || was_skipped(component))
    })
}

pub fn is_an_old_update(content: &Value) -> bool {
    let is_of_the_second = content[EFFECTS].is_object() && content[MEMO_OF_THE_SECOND].is_object();
    let is_of_the_first = content[HTML_OF_THE_FIRST].is_string() && content[CHECKSUM].is_string();
    is_of_the_second || is_of_the_first
}

fn read_component(snapshot: Value, effects: Option<Value>) -> Reading {
    let mut payload = read_snapshot(snapshot, WHERE_THE_DATA_STARTS)?;
    let memo = &mut payload.content[MEMO];
    if memo["lazyLoaded"] == false {
        let name = memo["name"].as_str().unwrap_or_default().to_owned();
        payload.left_out.asked_for_later.insert(name);
    }
    if let Some(memo) = memo.as_object_mut() {
        memo.retain(|name, _| !NAMES_FROM_THE_FRAMEWORK.contains(&name.as_str()));
    }
    remove_what_the_framework_listens_to(memo.get_mut("attributes"));
    if let Some(mut effects) = effects {
        if let Some(effects) = effects.as_object_mut() {
            effects.remove("js");
        }
        payload.content[EFFECTS] = effects;
    }
    Ok(payload)
}

fn find_parameters(code: &str) -> Option<&str> {
    let (_, encoded) = code.split_once(CALL_THAT_LOADS_LATER)?;
    Some(encoded.split('\'').next().unwrap_or_default())
}

fn read_parameters(encoded: &str, json: &mut JsonReader) -> Reading {
    let decoded = STANDARD
        .decode(encoded)
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .ok_or(Unreadable::InvalidJson)?;
    let mut payload = read_snapshot(read_json(&decoded, json)?, WHERE_THE_PARAMETERS_START)?;
    remove_what_the_framework_listens_to(payload.content[DATA].get_mut(PARAMETERS));
    Ok(payload)
}

fn remove_what_the_framework_listens_to(fields: Option<&mut Value>) {
    if let Some(fields) = fields.and_then(Value::as_object_mut) {
        fields.retain(|name, _| {
            !NAMES_OF_WHAT_THE_FRAMEWORK_LISTENS_TO
                .iter()
                .any(|start| name.starts_with(start))
        });
    }
}

fn read_snapshot(
    mut content: Value,
    data_starts_at: &'static [&'static [&'static str]],
) -> Reading {
    let data = &content[DATA];
    let has_data = data.is_object() || data.as_array().is_some_and(Vec::is_empty);
    if !has_data || !content[MEMO]["name"].is_string() {
        return Err(Unreadable::UnexpectedShape);
    }
    content[DATA] = undo_pairs_inside(content[DATA].take());
    let route = content[MEMO]["route"]["uri"].as_str().map(str::to_owned);
    Ok(Payload {
        content,
        route,
        data_starts_at,
        left_out: LeftOut::default(),
        address_of_the_data: None,
    })
}

fn undo_pair(value: Value) -> Value {
    let Value::Array(items) = value else {
        return undo_pairs_inside(value);
    };
    match <[Value; 2]>::try_from(items) {
        Ok([Value::Null, mut about]) if is_about_a_value(&about) => {
            if let Some(about) = about.as_object_mut() {
                about.remove(TYPE_OF_THE_VALUE);
            }
            about
        }
        Ok([value, about]) if is_about_a_value(&about) => undo_pairs_inside(value),
        Ok(items) => undo_pairs_inside(Value::Array(items.into())),
        Err(items) => undo_pairs_inside(Value::Array(items)),
    }
}

fn is_about_a_value(about: &Value) -> bool {
    about[TYPE_OF_THE_VALUE].is_string()
}

fn undo_pairs_inside(value: Value) -> Value {
    match value {
        Value::Array(items) => items.into_iter().map(undo_pair).collect(),
        Value::Object(fields) => fields
            .into_iter()
            .map(|(name, value)| (name, undo_pair(value)))
            .collect(),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => value,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const LEAKY: &str = include_str!("../../../testdata/livewire/livewire-3-leaky.html");
    const SAFE: &str = include_str!("../../../testdata/livewire/livewire-4-safe.html");
    const LAZY: &str = include_str!("../../../testdata/livewire/livewire-3-lazy-safe.html");
    const WRAPPED: &str = include_str!("../../../testdata/livewire/livewire-4-wrapped-leaky.html");

    fn escape(json: &Value) -> String {
        json.to_string()
            .replace('&', "&amp;")
            .replace('"', "&quot;")
            .replace('\'', "&#039;")
            .replace('<', "&lt;")
    }

    fn snapshot_of(data: &Value) -> Value {
        json!({"data": data, "memo": {"id": "a", "name": "orders"}, "checksum": "b"})
    }

    fn component(snapshot: &Value) -> String {
        format!(
            r#"<div wire:snapshot="{}" wire:effects="[]" wire:id="a"></div>"#,
            escape(snapshot)
        )
    }

    fn read_all(html: &str) -> Vec<Reading> {
        let Extraction::Recognized(readings) = extract(html) else {
            panic!("a página não foi reconhecida: {html}");
        };
        readings
    }

    fn read_only_content(html: &str) -> Value {
        let mut readings = read_all(html);
        assert_eq!(readings.len(), 1);
        readings.pop().unwrap().unwrap().content
    }

    fn reasons(html: &str) -> Vec<Option<Unreadable>> {
        read_all(html).into_iter().map(Result::err).collect()
    }

    fn lazy_component(attribute: &str, encoded: &str) -> String {
        component(&snapshot_of(&json!([]))).replace(
            "></div>",
            &format!(r#" {attribute}="$wire.__lazyLoad(&#039;{encoded}&#039;)"></div>"#),
        )
    }

    #[test]
    fn a_value_comes_out_without_the_pair_that_says_its_type() {
        let carbon = "2026-01-02T03:04:05+00:00";
        for (written, read) in [
            (json!("Ana"), json!("Ana")),
            (json!(null), json!(null)),
            (json!([[], {"s": "arr"}]), json!([])),
            (json!([{"a": 1}, {"s": "arr"}]), json!({"a": 1})),
            (json!([[1, "b"], {"s": "arr"}]), json!([1, "b"])),
            (
                json!([[[{"a": 1}, {"s": "arr"}]], {"s": "arr"}]),
                json!([{"a": 1}]),
            ),
            (
                json!([[[{"a": 1}, {"s": "std"}]], {"class": "C", "s": "clctn"}]),
                json!([{"a": 1}]),
            ),
            (
                json!([{"b": [{"a": 1}, {"s": "arr"}]}, {"class": "F", "s": "form"}]),
                json!({"b": {"a": 1}}),
            ),
            (
                json!([carbon, {"type": "carbon", "s": "cbn"}]),
                json!(carbon),
            ),
            (json!(["pago", {"class": "E", "s": "enm"}]), json!("pago")),
            (json!([{"a": 1}, {"s": "um-tipo-do-app"}]), json!({"a": 1})),
        ] {
            let page = component(&snapshot_of(&json!({"value": written})));
            assert_eq!(read_only_content(&page)["data"]["value"], read, "{written}");
        }
    }

    #[test]
    fn a_list_of_the_application_that_looks_like_a_pair_is_kept() {
        for (written, read) in [
            (
                json!([["x", [{"s": "y"}, {"s": "arr"}]], {"s": "arr"}]),
                json!(["x", {"s": "y"}]),
            ),
            (
                json!([1, {"password": "a1"}]),
                json!([1, {"password": "a1"}]),
            ),
        ] {
            let page = component(&snapshot_of(&json!({"value": written})));
            assert_eq!(read_only_content(&page)["data"]["value"], read, "{written}");
        }
    }

    #[test]
    fn a_model_only_has_what_identifies_it() {
        let data = json!({
            "user": [null, {"class": "App\\User", "key": 7, "s": "mdl"}],
            "users": [null, {"keys": [7, 8], "class": "C", "modelClass": "App\\User", "s": "elcln"}]
        });
        let content = read_only_content(&component(&snapshot_of(&data)));
        assert_eq!(
            content["data"]["user"],
            json!({"class": "App\\User", "key": 7})
        );
        assert_eq!(content["data"]["users"]["keys"], json!([7, 8]));
    }

    #[test]
    fn the_names_the_framework_uses_are_not_content() {
        let mut snapshot = snapshot_of(&json!({"name": "Ana"}));
        snapshot["memo"] = json!({
            "id": "a",
            "name": "orders",
            "children": {"update-password-form": ["div", "b"]},
            "bindings": {"password": "value"},
            "bindingsDirectives": {"password": "wire:model"},
            "generatedAttributes": {"x-on:password-saved": "$refresh"},
            "islands": [{"name": "total", "token": "1a2b3c4d-1"}],
            "attributes": {"wire:password-updated": "$refresh", "x-on:password-saved": "$refresh", "customer": "ana@loja.exemplo"},
            "errors": {"email": ["O e-mail é obrigatório."]}
        });
        assert_eq!(
            read_only_content(&component(&snapshot))["memo"],
            json!({
                "id": "a",
                "name": "orders",
                "attributes": {"customer": "ana@loja.exemplo"},
                "errors": {"email": ["O e-mail é obrigatório."]}
            })
        );
    }

    #[test]
    fn the_effects_come_out_beside_the_component_and_as_they_were_written() {
        let effects = json!({
            "dispatches": [{"name": "a", "params": [["x", {"s": "y"}]]}],
            "js": {"resetPassword": "a1()"}
        });
        let page = component(&snapshot_of(&json!([])))
            .replace("[]\" wire:id", &format!("{}\" wire:id", escape(&effects)));
        assert_eq!(
            read_only_content(&page)["effects"],
            json!({"dispatches": [{"name": "a", "params": [["x", {"s": "y"}]]}]})
        );
    }

    #[test]
    fn effects_that_cannot_be_read_do_not_hide_the_component() {
        let page = component(&snapshot_of(&json!({"a": 1})));
        for (effects, reason) in [
            ("", Unreadable::InvalidJson),
            ("{&quot;a", Unreadable::CutShort),
        ] {
            let page = page.replace(
                "wire:effects=\"[]\"",
                &format!("wire:effects=\"{effects}\""),
            );
            let readings = read_all(&page);
            assert_eq!(readings.len(), 2, "{page}");
            assert_eq!(
                readings[0].as_ref().unwrap().content["data"],
                json!({"a": 1})
            );
            assert_eq!(readings[1], Err(reason));
        }
        let without = page.replace(" wire:effects=\"[]\"", "");
        assert_eq!(read_only_content(&without)["data"], json!({"a": 1}));
    }

    #[test]
    fn every_component_of_the_page_comes_out_in_order() {
        let page: String = [1, 2, 3]
            .map(|n| component(&snapshot_of(&json!({"n": n}))))
            .concat();
        let numbers: Vec<_> = read_all(&page)
            .into_iter()
            .map(|reading| reading.unwrap().content["data"]["n"].clone())
            .collect();
        assert_eq!(numbers, [1, 2, 3]);
    }

    #[test]
    fn a_tag_with_two_components_has_both() {
        let effects = json!({"dispatches": [{"name": "a"}]});
        let page = format!(
            r#"<main wire:snapshot="{}" wire:effects="[]" wire:id="a" wire:snapshot='{}' wire:effects="{}"></main>"#,
            escape(&snapshot_of(&json!({"n": 1}))),
            escape(&snapshot_of(&json!({"n": 2}))),
            escape(&effects),
        );
        let contents: Vec<_> = read_all(&page)
            .into_iter()
            .map(|reading| reading.unwrap().content)
            .collect();
        assert_eq!(contents.len(), 2);
        assert_eq!(
            (&contents[0]["data"]["n"], &contents[1]["data"]["n"]),
            (&json!(1), &json!(2))
        );
        assert_eq!(
            (&contents[0]["effects"], &contents[1]["effects"]),
            (&json!([]), &effects)
        );
    }

    #[test]
    fn a_component_that_loads_later_says_its_name_and_what_it_received() {
        let sent = json!({
            "data": {"forMount": [{"customer": [{"email": "ana@loja.exemplo"}, {"s": "arr"}], "@password-saved": "$refresh", "wire:password-updated": "$refresh"}, {"s": "arr"}]},
            "memo": {"id": "b", "name": "__mountParamsContainer"}
        });
        let mut snapshot = snapshot_of(&json!([]));
        snapshot["memo"]["lazyLoaded"] = json!(false);
        for attribute in ["x-intersect", "x-init"] {
            let page = lazy_component(attribute, &STANDARD.encode(sent.to_string()))
                .replace(&escape(&snapshot_of(&json!([]))), &escape(&snapshot));
            let [component, received] = <[Reading; 2]>::try_from(read_all(&page))
                .unwrap()
                .map(Result::unwrap);
            assert!(component.left_out.asked_for_later.iter().eq(["orders"]));
            assert_eq!(component.data_starts_at, [["data"]]);
            assert_eq!(received.left_out, LeftOut::default());
            assert_eq!(
                received.content["data"]["forMount"],
                json!({"customer": {"email": "ana@loja.exemplo"}})
            );
            assert_eq!(received.data_starts_at, [["data", "forMount"]]);
        }
    }

    #[test]
    fn a_component_that_already_loaded_leaves_nothing_out() {
        for loaded in [json!(true), json!(null)] {
            let mut snapshot = snapshot_of(&json!([]));
            snapshot["memo"]["lazyLoaded"] = loaded;
            let readings = read_all(&component(&snapshot));
            assert_eq!(readings[0].as_ref().unwrap().left_out, LeftOut::default());
        }
    }

    #[test]
    fn what_a_component_received_and_cannot_be_read_says_why() {
        let cut = STANDARD.encode(r#"{"data":{"forMount":"#);
        for (encoded, reason) in [
            ("", Unreadable::InvalidJson),
            ("%%%", Unreadable::InvalidJson),
            ("/////w==", Unreadable::InvalidJson),
            (cut.as_str(), Unreadable::CutShort),
            ("W10=", Unreadable::UnexpectedShape),
        ] {
            assert_eq!(
                reasons(&lazy_component("x-init", encoded)),
                [None, Some(reason)],
                "{encoded}"
            );
        }
    }

    #[test]
    fn what_a_component_received_can_come_without_the_usual_place() {
        for (data, read) in [
            (json!([]), json!([])),
            (json!({"password": "a1"}), json!({"password": "a1"})),
            (json!({"forMount": null}), json!({"forMount": null})),
        ] {
            let encoded = STANDARD.encode(snapshot_of(&data).to_string());
            let received = read_all(&lazy_component("x-init", &encoded))
                .remove(1)
                .unwrap();
            assert_eq!(received.content["data"], read, "{data}");
        }
    }

    #[test]
    fn a_component_inside_the_text_of_a_slot_comes_out_after_the_page() {
        let inner = component(&snapshot_of(&json!({"n": 3})));
        let mut middle = snapshot_of(&json!({"n": 2}));
        middle["memo"]["slots"] =
            json!([{"name": "default", "content": format!("<p>{inner}</p>")}]);
        let mut outer = snapshot_of(&json!({"n": 1}));
        outer["memo"]["slots"] = json!([
            {"name": "default", "content": component(&middle)},
            {"name": "footer", "content": "<p>oi</p>"},
            {"name": "empty", "content": null}
        ]);
        let last = component(&snapshot_of(&json!({"n": 4})));
        let numbers: Vec<_> = read_all(&[component(&outer), last].concat())
            .into_iter()
            .map(|reading| reading.unwrap().content["data"]["n"].clone())
            .collect();
        assert_eq!(numbers, [1, 4, 2, 3]);
    }

    #[test]
    fn a_component_that_cannot_be_read_says_why_and_does_not_hide_the_others() {
        let good = component(&snapshot_of(&json!({"a": 1})));
        let huge = component(&snapshot_of(&json!({"a": "x".repeat(10 * 1024 * 1024)})));
        for (text, reason) in [
            ("", Unreadable::InvalidJson),
            (" ", Unreadable::InvalidJson),
            ("{&quot;data", Unreadable::CutShort),
            ("{a}", Unreadable::InvalidJson),
            ("{}", Unreadable::UnexpectedShape),
            ("[]", Unreadable::UnexpectedShape),
            (
                "{&quot;data&quot;:[1],&quot;memo&quot;:{&quot;name&quot;:&quot;a&quot;}}",
                Unreadable::UnexpectedShape,
            ),
            (
                "{&quot;data&quot;:{},&quot;memo&quot;:{}}",
                Unreadable::UnexpectedShape,
            ),
        ] {
            let bad = format!(r#"<div wire:snapshot="{text}"></div>"#);
            assert_eq!(
                reasons(&format!("{bad}{good}")),
                [Some(reason), None],
                "{text}"
            );
        }
        assert_eq!(
            reasons("<div wire:snapshot></div>"),
            [Some(Unreadable::InvalidJson)]
        );
        assert_eq!(
            reasons(&format!("{huge}{good}")),
            [Some(Unreadable::TooLarge), None]
        );
    }

    #[test]
    fn the_route_is_the_pattern_and_never_the_address() {
        let mut snapshot = snapshot_of(&json!([]));
        snapshot["memo"]["path"] = json!("reset-password/abc");
        assert_eq!(
            read_all(&component(&snapshot))[0].as_ref().unwrap().route,
            None
        );
        snapshot["memo"]["route"] = json!({"uri": "reset-password/{token}"});
        let route = read_all(&component(&snapshot)).remove(0).unwrap().route;
        assert_eq!(route.as_deref(), Some("reset-password/{token}"));
    }

    #[test]
    fn a_page_from_another_framework_is_not_recognized() {
        for page in [
            "",
            "<p>o atributo wire:snapshot guarda os dados</p>",
            r#"<!-- <div wire:snapshot="{}"></div> -->"#,
            r#"<textarea><div wire:snapshot="{}"></div></textarea>"#,
            r#"<p title='wire:snapshot="{}"'></p>"#,
            r#"<div wire:initial-data="{}"></div>"#,
            r#"<div wire:id="a" x-init="$wire.__lazyLoad('')"></div>"#,
            r#"<div id="__next"></div>"#,
        ] {
            assert_eq!(extract(page), Extraction::AnotherFramework, "{page}");
        }
    }

    #[test]
    fn a_page_cut_after_the_mark_is_a_failure_until_the_payload_ends() {
        for page in [LEAKY, SAFE, LAZY, WRAPPED] {
            let mark = page.find(MARK).unwrap() + MARK.len();
            let end = mark + page[mark..].find('>').unwrap() + 1;
            for (position, _) in page.char_indices() {
                let extracted = extract(&page[..position]);
                if position < mark {
                    assert_eq!(extracted, Extraction::AnotherFramework, "{position}");
                } else if position < end {
                    assert_eq!(
                        extracted,
                        Extraction::Recognized(vec![Err(Unreadable::CutShort)]),
                        "{position}"
                    );
                } else {
                    assert_ne!(extracted, Extraction::AnotherFramework, "{position}");
                }
            }
        }
    }
}
