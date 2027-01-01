use std::collections::BTreeSet;

use serde_json::Value;

use crate::extraction::{Extraction, LeftOut, Payload, Unreadable};
use crate::html_pieces::{Piece, SCRIPT, Tag, read_pieces};
use crate::json_reader::JsonReader;

const MARK: &str = "data-page";
const JSON_TYPE: &str = "application/json";
const COMPONENT: &str = "component";
const PROPS: &str = "props";
const URL: &str = "url";
const NAMES_ASKED_FOR_LATER: &str = "deferredProps";
const NAMES_THAT_FAILED_ON_THE_SERVER: &str = "rescuedProps";
const WHERE_THE_DATA_STARTS: &[&[&str]] = &[&[PROPS], &["flash"]];

#[must_use]
pub fn extract(html: &str) -> Extraction {
    let mut json = JsonReader::new();
    let readings = find_page_objects(html)
        .into_iter()
        .map(|page_object| read_payload(json.read(&page_object?)?));
    Extraction::of(readings.collect())
}

fn find_page_objects(html: &str) -> Vec<Result<String, Unreadable>> {
    let mut found = Vec::new();
    read_pieces(html, |piece| match piece {
        Piece::Tag(tag) => found.extend(find_page_object(&tag).map(Ok)),
        Piece::Script(tag, code) if holds_a_page_object(&tag) => found.push(Ok(code)),
        Piece::CutScript(tag, _) if holds_a_page_object(&tag) => {
            found.push(Err(Unreadable::CutShort));
        }
        Piece::CutTag(tag) if tag.to_ascii_lowercase().contains(MARK) => {
            found.push(Err(Unreadable::CutShort));
        }
        Piece::Script(..) | Piece::CutScript(..) | Piece::CutTag(_) => {}
    });
    found
}

fn find_page_object(tag: &Tag) -> Option<String> {
    let text = tag.attribute(MARK).filter(|_| !tag.is_a(SCRIPT))?;
    (text.trim_start().starts_with('{') && text.contains(&format!("\"{COMPONENT}\"")))
        .then(|| text.into_owned())
}

fn holds_a_page_object(script: &Tag) -> bool {
    script.attribute(MARK).is_some()
        && script
            .attribute("type")
            .is_some_and(|script_type| script_type.eq_ignore_ascii_case(JSON_TYPE))
}

pub fn is_a_page_object(content: &Value) -> bool {
    has_a_component_with_props(content) && content[URL].is_string()
}

fn has_a_component_with_props(content: &Value) -> bool {
    let props = &content[PROPS];
    let has_props = props.is_object() || props.as_array().is_some_and(Vec::is_empty);
    content[COMPONENT].is_string() && has_props
}

pub fn read_payload(mut content: Value) -> Result<Payload, Unreadable> {
    if !has_a_component_with_props(&content) {
        return Err(Unreadable::UnexpectedShape);
    }
    let route = content[URL].as_str().map(str::to_owned);
    let mut left_out = LeftOut::default();
    gather_names(
        &content[NAMES_THAT_FAILED_ON_THE_SERVER],
        &mut left_out.failed_on_the_server,
    );
    let asked_for_later = content
        .as_object_mut()
        .and_then(|page_object| page_object.remove(NAMES_ASKED_FOR_LATER));
    if let Some(names) = asked_for_later {
        gather_names(&names, &mut left_out.asked_for_later);
    }
    Ok(Payload {
        content,
        route,
        data_starts_at: WHERE_THE_DATA_STARTS,
        left_out,
        address_of_the_data: None,
    })
}

pub fn component(page_object: &Value) -> Option<&str> {
    page_object[COMPONENT].as_str()
}

pub fn has_the_prop(page_object: &Value, name: &str) -> bool {
    find_prop(page_object, name).is_some()
}

fn find_prop<'v>(page_object: &'v Value, name: &str) -> Option<&'v Value> {
    let props = &page_object[PROPS];
    props.get(name).or_else(|| {
        name.split('.')
            .try_fold(props, |inside, step| inside.get(step))
    })
}

fn gather_names(names: &Value, gathered: &mut BTreeSet<String>) {
    match names {
        Value::String(name) => {
            gathered.insert(name.clone());
        }
        Value::Number(name) => {
            gathered.insert(name.to_string());
        }
        Value::Array(names) => {
            for name in names {
                gather_names(name, gathered);
            }
        }
        Value::Object(groups) => {
            for names in groups.values() {
                gather_names(names, gathered);
            }
        }
        Value::Null | Value::Bool(_) => {}
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::extraction::{Payload, Unreadable};

    const LEAKY_ATTRIBUTE: &str = include_str!("../../../testdata/inertia/adapter-2-leaky.html");
    const SAFE_ATTRIBUTE: &str = include_str!("../../../testdata/inertia/adapter-2-safe.html");
    const LEAKY_SCRIPT: &str = include_str!("../../../testdata/inertia/adapter-3-leaky.html");
    const SAFE_SCRIPT: &str = include_str!("../../../testdata/inertia/adapter-3-safe.html");
    const DEFERRED_ATTRIBUTE: &str =
        include_str!("../../../testdata/inertia/adapter-2-deferred-safe.html");
    const DEFERRED_SCRIPT: &str =
        include_str!("../../../testdata/inertia/adapter-3-deferred-safe.html");
    const NESTED_SCRIPT: &str =
        include_str!("../../../testdata/inertia/adapter-3-nested-deferred-safe.html");
    const RESCUED_SCRIPT: &str =
        include_str!("../../../testdata/inertia/adapter-3-rescued-safe.html");

    fn read_only_payload(html: &str) -> Payload {
        let Extraction::Recognized(mut readings) = extract(html) else {
            panic!("a página não foi reconhecida");
        };
        assert_eq!(readings.len(), 1);
        readings.remove(0).expect("o payload não foi lido")
    }

    fn in_an_attribute(json: &str) -> String {
        format!("<div id='app' data-page='{json}'></div>")
    }

    fn in_a_script(json: &str) -> String {
        format!(r#"<script data-page="app" type="application/json">{json}</script>"#)
    }

    fn unreadable(reason: Unreadable) -> Extraction {
        Extraction::Recognized(vec![Err(reason)])
    }

    #[test]
    fn the_leaky_pages_give_the_whole_user_also_inside_an_order() {
        let mut user = json!({
            "id": 7,
            "name": "Ana Exemplo",
            "email": "ana@loja.exemplo",
            "document": "529.982.247-25",
            "password": "$2y$12$KzOTNyrnp2V2ZiIpxTLHreZzhwCizqA.YeIuDy0Nm7f/dWABlQXoS",
            "remember_token": "token-ficticio-do-lab-do-inertia",
            "is_admin": false,
        });
        for html in [LEAKY_ATTRIBUTE, LEAKY_SCRIPT] {
            let props = &read_only_payload(html).content["props"];
            user["is_admin"] = json!(false);
            assert_eq!(props["user"], user);
            user["is_admin"] = json!(true);
            assert_eq!(props["orders"][0]["customer"], user);
        }
    }

    #[test]
    fn the_safe_pages_give_only_the_name() {
        for html in [SAFE_ATTRIBUTE, SAFE_SCRIPT] {
            let props = &read_only_payload(html).content["props"];
            assert_eq!(props["user"], json!({"name": "Ana Exemplo"}));
        }
    }

    #[test]
    fn quotes_ampersand_angle_brackets_and_accents_come_out_as_they_were() {
        for html in [LEAKY_ATTRIBUTE, SAFE_ATTRIBUTE, LEAKY_SCRIPT, SAFE_SCRIPT] {
            assert_eq!(
                read_only_payload(html).content["props"]["orders"][0]["note"],
                r#"Entrega "expressa" & troca d'água <manhã>"#
            );
        }
    }

    #[test]
    fn the_route_and_where_the_data_starts_come_with_the_payload() {
        for (html, route) in [
            (LEAKY_ATTRIBUTE, "/conta"),
            (SAFE_ATTRIBUTE, "/conta-segura"),
            (LEAKY_SCRIPT, "/conta"),
            (SAFE_SCRIPT, "/conta-segura"),
            (DEFERRED_ATTRIBUTE, "/conta-adiada"),
            (DEFERRED_SCRIPT, "/conta-adiada"),
            (NESTED_SCRIPT, "/conta-aninhada"),
            (RESCUED_SCRIPT, "/conta-com-falha"),
        ] {
            let payload = read_only_payload(html);
            assert_eq!(payload.route.as_deref(), Some(route));
            assert_eq!(payload.data_starts_at, [["props"], ["flash"]]);
        }
    }

    #[test]
    fn the_names_of_what_the_page_asks_for_later_are_not_content() {
        let payload = r#"{"component":"A","props":{"deferredProps":{"password":["a"]}},"deferredProps":{"password":["orders"]}}"#;
        for page in [in_an_attribute(payload), in_a_script(payload)] {
            assert_eq!(
                read_only_payload(&page).content,
                json!({"component": "A", "props": {"deferredProps": {"password": ["a"]}}})
            );
        }
    }

    #[test]
    fn the_names_a_page_leaves_for_later_come_with_the_payload() {
        for html in [DEFERRED_ATTRIBUTE, DEFERRED_SCRIPT] {
            let payload = read_only_payload(html);
            assert_eq!(
                payload.content["props"],
                json!({"errors": {}, "user": {"name": "Ana Exemplo"}})
            );
            assert!(
                payload
                    .left_out
                    .asked_for_later
                    .iter()
                    .eq(["orders", "stats"])
            );
        }
        let nested = read_only_payload(NESTED_SCRIPT);
        assert_eq!(nested.content["props"]["auth"], json!({"level": 2}));
        assert!(nested.left_out.asked_for_later.iter().eq(["auth.notes"]));
        let left_out = read_only_payload(RESCUED_SCRIPT).left_out;
        assert!(left_out.asked_for_later.is_empty());
        assert!(left_out.failed_on_the_server.iter().eq(["orders"]));
        for html in [LEAKY_ATTRIBUTE, SAFE_ATTRIBUTE, LEAKY_SCRIPT, SAFE_SCRIPT] {
            assert_eq!(read_only_payload(html).left_out, LeftOut::default());
        }
    }

    fn names_left_out(fields: &str) -> Vec<String> {
        let payload = format!(r#"{{"component":"A","props":{{"a":1}},{fields}}}"#);
        let in_each_place = [in_an_attribute(&payload), in_a_script(&payload)]
            .map(|page| Vec::from_iter(read_only_payload(&page).left_out.asked_for_later));
        assert_eq!(in_each_place[0], in_each_place[1]);
        in_each_place[0].clone()
    }

    #[test]
    fn a_name_is_found_in_every_shape_an_adapter_may_write() {
        for (names, expected) in [
            (
                r#"{"default":["b","a"],"slow":["c","a"]}"#,
                &["a", "b", "c"][..],
            ),
            (r#"{"default":["user.permissions"]}"#, &["user.permissions"]),
            (r#"[["a"]]"#, &["a"]),
            (r#"["a"]"#, &["a"]),
            (r#""a""#, &["a"]),
            (r#"{"default":"a"}"#, &["a"]),
            (r#"{"default":{"0":"a","2":"b"}}"#, &["a", "b"]),
            (r#"{"default":[2024]}"#, &["2024"]),
        ] {
            assert_eq!(
                names_left_out(&format!(r#""deferredProps":{names}"#)),
                expected
            );
        }
    }

    #[test]
    fn a_page_that_names_nothing_leaves_nothing_out() {
        for fields in [
            r#""deferredProps":{}"#,
            r#""deferredProps":[]"#,
            r#""deferredProps":null"#,
            r#""deferredProps":true"#,
            r#""deferredProps":{"default":[]}"#,
            r#""deferredProps":{"default":null}"#,
            r#""flash":{"deferredProps":{"default":["a"]}}"#,
            r#""mergeProps":["a"],"sharedProps":["a"],"onceProps":{"a":{"prop":"a"}}"#,
        ] {
            assert_eq!(names_left_out(fields), [""; 0], "{fields}");
        }
    }

    #[test]
    fn a_name_that_is_also_in_the_props_is_still_asked_for_later() {
        assert_eq!(
            names_left_out(r#""deferredProps":{"default":["a"]}"#),
            ["a"]
        );
    }

    #[test]
    fn the_names_of_what_failed_on_the_server_come_apart_and_stay_in_the_content() {
        let payload = r#"{"component":"A","props":{},"deferredProps":{"default":["b"]},"rescuedProps":["c","a"]}"#;
        for page in [in_an_attribute(payload), in_a_script(payload)] {
            let payload = read_only_payload(&page);
            assert!(payload.left_out.asked_for_later.iter().eq(["b"]));
            assert!(payload.left_out.failed_on_the_server.iter().eq(["a", "c"]));
            assert_eq!(payload.content["rescuedProps"], json!(["c", "a"]));
        }
        for nothing in [
            r#""rescuedProps":[]"#,
            r#""rescuedProps":null"#,
            r#""flash":{"rescuedProps":["a"]}"#,
        ] {
            let page = in_a_script(&format!(r#"{{"component":"A","props":{{}},{nothing}}}"#));
            assert_eq!(
                read_only_payload(&page).left_out,
                LeftOut::default(),
                "{nothing}"
            );
        }
    }

    #[test]
    fn a_page_cut_after_the_mark_is_a_failure_until_the_payload_ends() {
        for (html, end_of_payload) in [
            (LEAKY_ATTRIBUTE, "}\">"),
            (SAFE_ATTRIBUTE, "}\">"),
            (DEFERRED_ATTRIBUTE, "}\">"),
            (LEAKY_SCRIPT, "</script>"),
            (SAFE_SCRIPT, "</script>"),
            (DEFERRED_SCRIPT, "</script>"),
            (NESTED_SCRIPT, "</script>"),
            (RESCUED_SCRIPT, "</script>"),
        ] {
            let mark = html.find("data-page").unwrap() + "data-page".len();
            let end = mark + html[mark..].find(end_of_payload).unwrap() + end_of_payload.len();
            let whole = extract(html);
            for (position, _) in html.char_indices() {
                let expected = if position < mark {
                    Extraction::AnotherFramework
                } else if position < end {
                    unreadable(Unreadable::CutShort)
                } else {
                    whole.clone()
                };
                assert_eq!(extract(&html[..position]), expected, "corte em {position}");
            }
        }
    }

    #[test]
    fn a_drawing_before_the_payload_does_not_hide_it() {
        let payload = r#"{"component":"A","props":{"a":1}}"#;
        for drawing in [
            "<svg viewBox='0 0 1 1'><title/><path d='M0'/></svg>",
            "<svg><style/></svg>",
            "<svg><g><script/></g></svg>",
            "<svg><svg><title/></svg><title/></svg>",
            "<math><style/></math>",
            "<svg><title>Loja</title></svg>",
            "<svg/>",
            "<svg><title>Loja</svg>",
            "<SVG><TITLE>Loja</SVG >",
            "<svg><style>.a{}</svg>",
            "<svg><textarea></svg>",
            "<svg><script>a()</svg>",
            "<svg><script>a()</SVG >",
            "<svg><script>a()</svg\n>",
            "<svg><script>a()</svg\x0C>",
            "<svg><script>a()</script></svg><svg><script>a()</svg>",
            "<svg><script/>",
            "<svg><foreignObject><textarea>use <!-- aqui</textarea></foreignObject></svg>",
            r#"<svg><foreignObject><style>a:after{content:"<b title='"}</style></foreignObject></svg>"#,
            "<svg><foreignObject><textarea></foreignObject></svg>",
            "<math><script></math>",
            "<svg><title>Loja",
            r#"<svg><![CDATA[ a>b; c='<i d="'; ]]></svg>"#,
            r#"<svg><style><![CDATA[ a>b{} c='<i d="'; ]]></style></svg>"#,
        ] {
            for page in [in_an_attribute(payload), in_a_script(payload)] {
                let page = format!("{drawing}{page}<math></math>");
                let props = &read_only_payload(&page).content["props"];
                assert_eq!(props, &json!({"a": 1}), "{drawing}");
            }
        }
    }

    #[test]
    fn a_drawing_left_open_does_not_change_the_text_of_the_payload() {
        let payload = r#"{"component":"A","props":{"a":"<b>&amp;<\/b><!-- <svg><\/svg></svgs>"}}"#;
        let page = format!("<svg><g><div id='app'></div>{}", in_a_script(payload));
        assert_eq!(
            read_only_payload(&page).content["props"]["a"],
            "<b>&amp;</b><!-- <svg></svg></svgs>"
        );
    }

    #[test]
    fn a_drawing_does_not_hide_that_the_page_was_cut_inside_the_mark() {
        for drawing in ["<svg><script/>", "<svg><script>a()</svg>"] {
            let page = format!("{drawing}<div id='app' data-page='{{");
            assert_eq!(extract(&page), unreadable(Unreadable::CutShort), "{page}");
        }
    }

    #[test]
    fn a_payload_that_a_drawing_left_open_breaks_is_a_failure_and_not_another_framework() {
        let whole = in_a_script(r#"{"component":"A","props":{"icon":"<svg></svg>"}}"#);
        let cut = whole.split_once('A').unwrap().0;
        for payload in [&whole, cut] {
            let page = format!("<svg><path>{payload}");
            assert_eq!(extract(&page), unreadable(Unreadable::CutShort), "{page}");
        }
    }

    #[test]
    fn outside_a_drawing_a_title_swallows_the_page_as_in_a_browser() {
        let page = in_an_attribute(r#"{"component":"A","props":{}}"#);
        for before in ["<title/>", "<svg/><title/>", "<svg></svg><title/>"] {
            assert_eq!(
                extract(&format!("{before}{page}")),
                Extraction::AnotherFramework,
                "{before}"
            );
        }
    }

    #[test]
    fn outside_a_drawing_a_script_does_not_close_in_itself_as_in_a_browser() {
        let page =
            in_a_script(r#"{"component":"A","props":{"a":1}}"#).replace("json\">", "json\"/>");
        assert_eq!(read_only_payload(&page).content["props"]["a"], 1);
    }

    #[test]
    fn outside_a_drawing_a_cdata_section_ends_at_the_first_angle_bracket_as_in_a_browser() {
        let page = in_an_attribute(r#"{"component":"A","props":{"a":1}}"#);
        for before in ["<![CDATA[>", "<svg></svg><![CDATA[ a>b"] {
            let payload = read_only_payload(&format!("{before}{page}"));
            assert_eq!(payload.content["props"]["a"], 1, "{before}");
        }
    }

    #[test]
    fn the_mark_outside_the_cut_tag_does_not_count() {
        for html in [
            "<p>o atributo data-page explica</p",
            "<p>data-page</p><p class='a",
            "<!-- data-page --><p class='a",
            "<!doctype data-page><p class='a",
            "<?data-page ?><p class='a",
            "<p></p data-page><p class='a",
            "<p title='data-page'><p class='a",
        ] {
            assert_eq!(extract(html), Extraction::AnotherFramework, "{html}");
        }
    }

    #[test]
    fn a_cut_in_the_closing_tag_of_a_script_is_one_failure_or_none() {
        let whole = r#"{"component":"A","props":{}}"#;
        let page = in_a_script(whole).replace("</script>", "</script data-page");
        assert_eq!(extract(&page), unreadable(Unreadable::CutShort));
        let common = "<script>iniciar()</script data-page";
        assert_eq!(extract(common), Extraction::AnotherFramework);
    }

    #[test]
    fn a_cut_value_with_an_angle_bracket_is_still_a_failure() {
        let html = r#"<div data-page='{"component":"A","props":{"a":"1 < 2"#;
        assert_eq!(extract(html), unreadable(Unreadable::CutShort));
    }

    fn payload_with(bytes: usize) -> String {
        let empty = r#"{"component":"A","props":{"a":""}}"#;
        empty.replace(
            r#""""#,
            &format!(r#""{}""#, "a".repeat(bytes - empty.len())),
        )
    }

    #[test]
    fn a_payload_of_ten_mebibytes_is_read_and_one_more_byte_is_not() {
        let at_the_limit = extract(&in_a_script(&payload_with(10 * 1024 * 1024)));
        assert!(matches!(at_the_limit, Extraction::Recognized(readings) if readings[0].is_ok()));
        let above = extract(&in_a_script(&payload_with(10 * 1024 * 1024 + 1)));
        assert_eq!(above, unreadable(Unreadable::TooLarge));
    }

    #[test]
    fn the_limit_is_for_all_the_payloads_of_a_page() {
        let html = in_a_script(&payload_with(6 * 1024 * 1024)).repeat(2)
            + &in_a_script(&payload_with(1024));
        let Extraction::Recognized(readings) = extract(&html) else {
            panic!("a página não foi reconhecida");
        };
        let reasons: Vec<_> = readings.into_iter().map(Result::err).collect();
        assert_eq!(reasons, [None, Some(Unreadable::TooLarge), None]);
    }

    #[test]
    fn a_cut_tag_is_found_in_any_case_and_after_any_text() {
        for html in [
            "<SCRIPT DATA-PAGE=\"app\" TYPE",
            "<p>ação</p> çã <!-- é --><div id='app' data-page='{",
            "<!doctype html><title>é</title><div data-page",
        ] {
            assert_eq!(extract(html), unreadable(Unreadable::CutShort), "{html}");
        }
    }

    #[test]
    fn a_payload_that_cannot_be_read_says_why() {
        let nested = format!(
            r#"{{"component":"A","props":{{"a":{}{}}}}}"#,
            "[".repeat(5000),
            "]".repeat(5000)
        );
        for (json, reason) in [
            (r#"{"component":"A","props":{"a":1"#, Unreadable::CutShort),
            (
                r#"{"component":"A","props":{a:1}}"#,
                Unreadable::InvalidJson,
            ),
            (
                r#"{"component":"A","props":{}} sobra"#,
                Unreadable::InvalidJson,
            ),
            (nested.as_str(), Unreadable::InvalidJson),
            (r#"{"component":"A"}"#, Unreadable::UnexpectedShape),
            (
                r#"{"component":"A","props":[1]}"#,
                Unreadable::UnexpectedShape,
            ),
            (r#"{"component":7,"props":{}}"#, Unreadable::UnexpectedShape),
        ] {
            let start: String = json.chars().take(40).collect();
            assert_eq!(
                extract(&in_an_attribute(json)),
                unreadable(reason),
                "{start}"
            );
            assert_eq!(extract(&in_a_script(json)), unreadable(reason), "{start}");
        }
    }

    #[test]
    fn an_empty_script_is_an_unreadable_page_and_not_a_clean_one() {
        assert_eq!(extract(&in_a_script("")), unreadable(Unreadable::CutShort));
    }

    #[test]
    fn a_page_without_an_inertia_payload_is_from_another_framework() {
        for html in [
            "",
            "só texto",
            r#"<script id="__NEXT_DATA__" type="application/json">{"props":{"pageProps":{}}}</script>"#,
            r#"<div data-page="3"></div>"#,
            r#"<div data-page='{"size":10}'></div>"#,
            r#"<script data-page="app">iniciar()</script>"#,
            r#"<script data-page="app" type="module">iniciar()</script>"#,
            r#"<!-- <div data-page='{"component":"A","props":{}}'></div> -->"#,
            "<script>var a = `<div data-page='{\"component\":\"A\",\"props\":{}}'>`;</script>",
            r#"<div data-page="3"></div><p class="ti"#,
        ] {
            assert_eq!(extract(html), Extraction::AnotherFramework, "{html}");
        }
    }

    #[test]
    fn the_way_the_tag_is_written_does_not_matter() {
        let payload = r#"{"component":"A","props":{"a":1}}"#;
        for html in [
            format!("<SCRIPT TYPE='application/json' DATA-PAGE=app>\n  {payload}\n</SCRIPT>"),
            format!("<script type=\"Application/JSON\" data-page=\"loja\">{payload}</script >"),
            format!("<main class=\"x\" data-page='\n{payload}'>"),
        ] {
            assert_eq!(
                read_only_payload(&html).content["props"],
                json!({"a": 1}),
                "{html}"
            );
        }
    }

    #[test]
    fn a_payload_without_a_route_is_still_read() {
        let payload = read_only_payload(&in_a_script(r#"{"component":"A","props":{},"url":null}"#));
        assert_eq!(payload.route, None);
        assert_eq!(
            payload.content["props"],
            Value::Object(serde_json::Map::new())
        );
    }

    #[test]
    fn a_page_without_data_is_read_even_when_php_writes_the_empty_list() {
        let json = r#"{"component":"A","props":[],"url":"/sobre"}"#;
        for html in [in_an_attribute(json), in_a_script(json)] {
            assert_eq!(read_only_payload(&html).content["props"], json!([]));
        }
    }

    #[test]
    fn one_unreadable_payload_does_not_hide_the_other() {
        let html = in_a_script(r#"{"component":"A","props":{a}}"#)
            + &in_an_attribute(r#"{"component":"B","props":{}}"#);
        let Extraction::Recognized(readings) = extract(&html) else {
            panic!("a página não foi reconhecida");
        };
        assert_eq!(readings[0], Err(Unreadable::InvalidJson));
        assert_eq!(readings[1].as_ref().unwrap().content["component"], "B");
    }
}
