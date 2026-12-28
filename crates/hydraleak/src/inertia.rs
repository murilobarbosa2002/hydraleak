use html5gum::{DefaultEmitter, Error, StartTag, State, Token, Tokenizer};
use serde_json::Value;

use crate::extraction::{Extraction, Payload, Unreadable};

const MARK: &str = "data-page";
const SCRIPT: &[u8] = b"script";
const JSON_TYPE: &[u8] = b"application/json";
const DRAWINGS: [&[u8]; 2] = [b"svg", b"math"];
const COMPONENT: &str = "component";
const PROPS: &str = "props";
const WHERE_THE_DATA_STARTS: &[&[&str]] = &[&[PROPS], &["flash"]];
const LARGEST_PAYLOADS_OF_A_PAGE: usize = 10 * 1024 * 1024;

enum PageObject {
    InTheAttribute(String),
    InTheScript,
}

#[must_use]
pub fn extract(html: &str) -> Extraction {
    let page_objects = find_page_objects(html);
    if page_objects.is_empty() {
        return Extraction::AnotherFramework;
    }
    let mut bytes_left = LARGEST_PAYLOADS_OF_A_PAGE;
    let readings = page_objects.into_iter().map(|page_object| {
        let text = page_object?;
        bytes_left = bytes_left
            .checked_sub(text.len())
            .ok_or(Unreadable::TooLarge)?;
        read_payload(&text)
    });
    Extraction::Recognized(readings.collect())
}

fn find_page_objects(html: &str) -> Vec<Result<String, Unreadable>> {
    let mut found = Vec::new();
    let mut open_script: Option<String> = None;
    let mut open_drawings = 0_usize;
    let mut is_cut_inside_a_tag = false;
    let mut end_of_last_token = 0;
    let mut emitter = DefaultEmitter::<usize>::new_with_span();
    emitter.naively_switch_states(true);
    let mut tokenizer = Tokenizer::new_with_emitter(html, emitter);
    while let Some(Ok(token)) = tokenizer.next() {
        end_of_last_token = match token {
            Token::StartTag(tag) => {
                let is_closed = tag.self_closing && open_drawings > 0;
                if is_closed {
                    tokenizer.set_state(State::Data);
                }
                match find_page_object(&tag) {
                    Some(PageObject::InTheAttribute(text)) => found.push(Ok(text)),
                    Some(PageObject::InTheScript) if !is_closed => {
                        open_script = Some(String::new());
                    }
                    Some(PageObject::InTheScript) | None => {}
                }
                if is_drawing(&tag.name) && !tag.self_closing {
                    open_drawings += 1;
                }
                tag.span.end
            }
            Token::EndTag(tag) => {
                found.extend(open_script.take().map(Ok));
                if is_drawing(&tag.name) {
                    open_drawings = open_drawings.saturating_sub(1);
                }
                tag.span.end
            }
            Token::String(text) => {
                if let Some(script) = &mut open_script {
                    script.push_str(&String::from_utf8_lossy(&text));
                }
                text.span.end
            }
            Token::Error(error) => {
                is_cut_inside_a_tag |= error.value == Error::EofInTag;
                end_of_last_token
            }
            Token::Comment(comment) => comment.span.end,
            Token::Doctype(doctype) => doctype.span.end,
            Token::ProcessingInstruction(instruction) => instruction.span.end,
        };
    }
    let unfinished_tag = html.get(end_of_last_token..).unwrap_or(html);
    let is_mark_cut = is_cut_inside_a_tag && unfinished_tag.to_ascii_lowercase().contains(MARK);
    if is_mark_cut || open_script.is_some() {
        found.push(Err(Unreadable::CutShort));
    }
    found
}

fn is_drawing(tag_name: &[u8]) -> bool {
    DRAWINGS.contains(&tag_name)
}

fn find_page_object(tag: &StartTag<usize>) -> Option<PageObject> {
    let value = tag.attributes.get(MARK.as_bytes())?;
    if *tag.name == *SCRIPT {
        let script_type = tag.attributes.get(b"type".as_slice())?;
        return script_type
            .eq_ignore_ascii_case(JSON_TYPE)
            .then_some(PageObject::InTheScript);
    }
    let text = String::from_utf8_lossy(value).into_owned();
    (text.trim_start().starts_with('{') && text.contains(&format!("\"{COMPONENT}\"")))
        .then_some(PageObject::InTheAttribute(text))
}

fn read_payload(text: &str) -> Result<Payload, Unreadable> {
    let content: Value = serde_json::from_str(text).map_err(|error| {
        if error.is_eof() {
            Unreadable::CutShort
        } else {
            Unreadable::InvalidJson
        }
    })?;
    let props = &content[PROPS];
    let has_props = props.is_object() || props.as_array().is_some_and(Vec::is_empty);
    if !content[COMPONENT].is_string() || !has_props {
        return Err(Unreadable::UnexpectedShape);
    }
    let route = content["url"].as_str().map(str::to_owned);
    Ok(Payload {
        content,
        route,
        data_starts_at: WHERE_THE_DATA_STARTS,
    })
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
        let user = json!({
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
            assert_eq!(props["user"], user);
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
        ] {
            let payload = read_only_payload(html);
            assert_eq!(payload.route.as_deref(), Some(route));
            assert_eq!(payload.data_starts_at, [["props"], ["flash"]]);
        }
    }

    #[test]
    fn a_page_cut_after_the_mark_is_a_failure_until_the_payload_ends() {
        for (html, end_of_payload) in [
            (LEAKY_ATTRIBUTE, "}\">"),
            (SAFE_ATTRIBUTE, "}\">"),
            (LEAKY_SCRIPT, "</script>"),
            (SAFE_SCRIPT, "</script>"),
        ] {
            let mark = html.find("data-page").unwrap() + "data-page".len();
            let end = html.find(end_of_payload).unwrap() + end_of_payload.len();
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
        ] {
            for page in [in_an_attribute(payload), in_a_script(payload)] {
                let props = &read_only_payload(&format!("{drawing}{page}")).content["props"];
                assert_eq!(props, &json!({"a": 1}), "{drawing}");
            }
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
