use serde_json::Value;

use crate::extraction::{Extraction, LeftOut, Payload, Unreadable};
use crate::html_pieces::{Piece, Tag, read_pieces};
use crate::json_reader::JsonReader;

const MARK: &str = "__NEXT_DATA__";
const PROPS: &str = "props";
const PROPS_OF_THE_PAGE: &str = "pageProps";
const WHERE_THE_DATA_STARTS: &[&[&str]] = &[&[PROPS], &["query"], &["runtimeConfig"]];

#[must_use]
pub fn extract(html: &str) -> Extraction {
    let mut json = JsonReader::new();
    let readings = find_texts(html)
        .into_iter()
        .map(|text| read_payload(json.read(&text?)?));
    Extraction::of(readings.collect())
}

fn find_texts(html: &str) -> Vec<Result<String, Unreadable>> {
    let mut found = Vec::new();
    read_pieces(html, |piece| match piece {
        Piece::Script(tag, code) if holds_the_data(&tag) => found.push(Ok(code)),
        Piece::CutScript(tag, _) if holds_the_data(&tag) => found.push(Err(Unreadable::CutShort)),
        Piece::CutTag(tag) if tag.contains(MARK) => found.push(Err(Unreadable::CutShort)),
        Piece::Tag(_) | Piece::Script(..) | Piece::CutScript(..) | Piece::CutTag(_) => {}
    });
    found
}

fn holds_the_data(script: &Tag) -> bool {
    script.attribute("id").is_some_and(|id| id == MARK)
}

fn read_payload(content: Value) -> Result<Payload, Unreadable> {
    if !content[PROPS].is_object() {
        return Err(Unreadable::UnexpectedShape);
    }
    let route = content["page"].as_str().map(str::to_owned);
    let mut left_out = LeftOut::default();
    if content["isFallback"] == true {
        left_out
            .asked_for_later
            .insert(PROPS_OF_THE_PAGE.to_owned());
    }
    Ok(Payload {
        content,
        route,
        data_starts_at: WHERE_THE_DATA_STARTS,
        left_out,
        address_of_the_data: None,
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const LEAKY: &str = include_str!("../../../testdata/next-pages-router/next-16-leaky.html");
    const SAFE: &str = include_str!("../../../testdata/next-pages-router/next-16-safe.html");
    const WAITING: &str =
        include_str!("../../../testdata/next-pages-router/next-16-fallback-safe.html");

    fn in_the_page(json: &str) -> String {
        format!(
            r#"<!DOCTYPE html><html><body><div id="__next"><h1>Ana</h1></div><script id="__NEXT_DATA__" type="application/json">{json}</script></body></html>"#
        )
    }

    fn read_only_payload(html: &str) -> Payload {
        let Extraction::Recognized(mut readings) = extract(html) else {
            panic!("a página não foi reconhecida");
        };
        assert_eq!(readings.len(), 1);
        readings.remove(0).expect("o payload não foi lido")
    }

    fn unreadable(reason: Unreadable) -> Extraction {
        Extraction::Recognized(vec![Err(reason)])
    }

    #[test]
    fn the_pages_of_the_lab_come_out_with_the_route_and_what_they_wait_for() {
        for (html, route, names) in [
            (LEAKY, "/account", &[][..]),
            (SAFE, "/safe-account", &[]),
            (WAITING, "/orders/[id]", &["pageProps"]),
        ] {
            let payload = read_only_payload(html);
            assert_eq!(payload.route.as_deref(), Some(route));
            assert!(payload.left_out.asked_for_later.iter().eq(names));
        }
        for html in [LEAKY, SAFE] {
            assert_eq!(
                read_only_payload(html).content["props"]["pageProps"]["orders"][0]["note"],
                r#"Entrega "expressa" & troca d'água <manhã>"#
            );
        }
    }

    #[test]
    fn everything_in_the_tag_comes_out_and_not_only_the_props_of_the_page() {
        let content = json!({
            "props": {"pageProps": {"user": {"name": "Ana"}}, "session": {"a": 1}, "__N_SSP": true},
            "page": "/orders/[id]",
            "query": {"id": "104"},
            "buildId": "lab",
            "runtimeConfig": {"storeName": "Loja Exemplo"},
            "isFallback": false,
        });
        let payload = read_only_payload(&in_the_page(&content.to_string()));
        assert_eq!(payload.content, content);
        assert_eq!(payload.route.as_deref(), Some("/orders/[id]"));
        assert_eq!(
            payload.data_starts_at,
            [["props"], ["query"], ["runtimeConfig"]]
        );
        assert_eq!(payload.left_out, LeftOut::default());
    }

    #[test]
    fn a_page_that_waits_for_the_data_says_what_it_asks_for_later() {
        let waiting = r#"{"props":{"pageProps":{},"session":{"a":1}},"page":"/orders/[id]","query":{},"isFallback":true}"#;
        let payload = read_only_payload(&in_the_page(waiting));
        assert!(payload.left_out.asked_for_later.iter().eq(["pageProps"]));
        assert!(payload.left_out.failed_on_the_server.is_empty());
        assert_eq!(payload.content["props"]["session"], json!({"a": 1}));
        for whole in [
            r#"{"props":{"pageProps":{}},"isFallback":false}"#,
            r#"{"props":{"pageProps":{}},"isFallback":"true"}"#,
            r#"{"props":{"pageProps":{"isFallback":true}}}"#,
            r#"{"props":{"pageProps":{}}}"#,
        ] {
            assert_eq!(
                read_only_payload(&in_the_page(whole)).left_out,
                LeftOut::default(),
                "{whole}"
            );
        }
    }

    #[test]
    fn the_way_the_tag_is_written_does_not_matter() {
        for tag in [
            r#"<script id="__NEXT_DATA__" type="application/json" nonce="a" crossorigin="anonymous">"#,
            r#"<script type="application/json" id="__NEXT_DATA__">"#,
            r#"<script id="__NEXT_DATA__">"#,
            "<SCRIPT ID='__NEXT_DATA__'>",
        ] {
            let page = format!(r#"{tag}{{"props":{{"a":1}}}}</script>"#);
            let payload = read_only_payload(&page);
            assert_eq!(payload.content, json!({"props": {"a": 1}}), "{tag}");
            assert_eq!(payload.route, None);
        }
    }

    #[test]
    fn a_drawing_without_a_closing_tag_does_not_hide_the_payload() {
        let page = in_the_page(r#"{"props":{"a":1}}"#).replace("Ana", "<svg><title>Loja</svg>");
        assert_eq!(read_only_payload(&page).content["props"]["a"], 1);
    }

    #[test]
    fn what_the_framework_escapes_comes_out_as_it_was() {
        let json = r#"{"props":{"note":"\u003cmanhã\u003e \u0026 \"água\" \u2028"}}"#;
        let payload = read_only_payload(&in_the_page(json));
        assert_eq!(
            payload.content["props"]["note"],
            "<manhã> & \"água\" \u{2028}"
        );
    }

    #[test]
    fn a_page_from_another_framework_is_not_recognized() {
        for page in [
            "",
            "<p>o script __NEXT_DATA__ guarda os dados</p>",
            r#"<!-- <script id="__NEXT_DATA__">{"props":{}}</script> -->"#,
            r#"<textarea><script id="__NEXT_DATA__">{"props":{}}</script></textarea>"#,
            r#"<div id="__NEXT_DATA__">{"props":{}}</div>"#,
            r#"<script id="my__NEXT_DATA__">{"props":{}}</script>"#,
            r#"<script type="application/json">{"a":"__NEXT_DATA__"}</script>"#,
            r#"<script data-page="app" type="application/json">{"component":"A","props":{}}</script>"#,
            r#"<script>self.__next_f.push([1,"a"])</script>"#,
            r#"<script>a()</script id="__NEXT_DATA__"#,
        ] {
            assert_eq!(extract(page), Extraction::AnotherFramework, "{page}");
        }
    }

    #[test]
    fn a_page_cut_after_the_mark_is_a_failure_until_the_payload_ends() {
        for page in [LEAKY, SAFE, WAITING] {
            let mark = page.find("__NEXT_DATA__").unwrap() + "__NEXT_DATA__".len();
            let end = page.rfind("</script>").unwrap() + "</script>".len();
            let whole = extract(page);
            for (position, _) in page.char_indices() {
                let expected = if position < mark {
                    Extraction::AnotherFramework
                } else if position < end {
                    unreadable(Unreadable::CutShort)
                } else {
                    whole.clone()
                };
                assert_eq!(extract(&page[..position]), expected, "corte em {position}");
            }
        }
    }

    #[test]
    fn a_payload_that_cannot_be_read_says_why() {
        for (json, reason) in [
            ("", Unreadable::CutShort),
            (r#"{"props":{"a"#, Unreadable::CutShort),
            ("window.a={}", Unreadable::InvalidJson),
            (r#"{"props":{}} sobra"#, Unreadable::InvalidJson),
            ("null", Unreadable::UnexpectedShape),
            ("{}", Unreadable::UnexpectedShape),
            (r#"{"props":[]}"#, Unreadable::UnexpectedShape),
            (r#"{"props":null}"#, Unreadable::UnexpectedShape),
        ] {
            assert_eq!(extract(&in_the_page(json)), unreadable(reason), "{json}");
        }
        let nested = format!(r#"{{"props":{}{}}}"#, "[".repeat(5000), "]".repeat(5000));
        assert_eq!(
            extract(&in_the_page(&nested)),
            unreadable(Unreadable::InvalidJson)
        );
    }

    #[test]
    fn the_limit_is_for_all_the_payloads_of_the_framework() {
        let payload_with = |bytes: usize| {
            let text = "a".repeat(bytes);
            in_the_page(&format!(r#"{{"props":{{"a":"{text}"}}}}"#))
        };
        let page = [6 * 1024 * 1024, 6 * 1024 * 1024, 1024]
            .map(payload_with)
            .concat();
        let Extraction::Recognized(readings) = extract(&page) else {
            panic!("a página não foi reconhecida");
        };
        let reasons: Vec<_> = readings.into_iter().map(Result::err).collect();
        assert_eq!(reasons, [None, Some(Unreadable::TooLarge), None]);
    }

    #[test]
    fn one_unreadable_payload_does_not_hide_the_other() {
        let page = [in_the_page("{"), in_the_page(r#"{"props":{"a":1}}"#)].concat();
        let Extraction::Recognized(readings) = extract(&page) else {
            panic!("a página não foi reconhecida");
        };
        assert_eq!(readings.len(), 2);
        assert_eq!(readings[0], Err(Unreadable::CutShort));
        assert!(readings[1].is_ok());
    }
}
