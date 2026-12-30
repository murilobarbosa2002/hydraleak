use serde::de::IgnoredAny;
use serde_json::Value;

use crate::examination::{Examination, decode, examine_text};
use crate::extraction::Unreadable;
use crate::findings::{Finding, PageSearch};
use crate::har::{Body, Response};
use crate::html_pieces::starts_as_a_page;
use crate::json_reader::JsonReader;
use crate::livewire;
use crate::media_type::{Kind, MediaType, UnreadFormat, was_asked_to_be_shown};
use crate::rules::Rules;
use crate::whole_field::has_a_whole_field;

pub(crate) const MOST_BYTES_A_COMPRESSION_ADDS: u64 = 32;
const LARGEST_LOOSE_TEXT: usize = 64 * 1024;
const GUARD_BEFORE_A_JSON: &str = ")]}'";
const ERROR_THAT_PROVES_NOTHING: &str = "net::ERR_ABORTED";

#[derive(Debug, PartialEq, Eq)]
pub enum ResponseExamination<'r> {
    Json(Result<Vec<Finding<'r>>, Unreadable>),
    Html(Examination<'r>),
    NotRead(NotRead),
    NotExamined(Kind),
    Nothing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotRead {
    LostBody,
    LargeBody,
    InvalidBase64,
    Format(UnreadFormat),
}

#[must_use]
pub fn examine_response<'r>(response: &Response, rules: &'r Rules) -> ResponseExamination<'r> {
    let has_messages = response.messages.is_some();
    let missing = match &response.body {
        Body::Read(body) if !body.is_empty() => None,
        Body::Read(_) | Body::Absent if has_messages || had_a_body(response) => {
            Some(NotRead::LostBody)
        }
        Body::Read(_) | Body::Absent => return ResponseExamination::Nothing,
        Body::TooLarge => Some(NotRead::LargeBody),
        Body::InvalidBase64 => Some(NotRead::InvalidBase64),
    };
    let media_type = MediaType::of(response);
    match (media_type, missing) {
        (MediaType::ShownByThePage, _) => ResponseExamination::Nothing,
        (MediaType::Unsaid, Some(_)) if was_asked_to_be_shown(response) => {
            ResponseExamination::Nothing
        }
        (MediaType::WithoutAReader(format), _) => {
            ResponseExamination::NotRead(NotRead::Format(format))
        }
        (MediaType::Other(Kind::JavaScript), _) => {
            ResponseExamination::NotExamined(Kind::JavaScript)
        }
        (MediaType::Other(kind), Some(_)) => ResponseExamination::NotExamined(kind),
        (
            MediaType::Json | MediaType::Html | MediaType::PlainText | MediaType::Unsaid,
            Some(reason),
        ) => ResponseExamination::NotRead(reason),
        (
            MediaType::Json
            | MediaType::Html
            | MediaType::PlainText
            | MediaType::Unsaid
            | MediaType::Other(_),
            None,
        ) => examine_body(response, media_type, rules),
    }
}

fn examine_body<'r>(
    response: &Response,
    media_type: MediaType,
    rules: &'r Rules,
) -> ResponseExamination<'r> {
    let (decoded, bytes) = decode(response.body.bytes());
    let whole = decoded.trim_end_matches('\0');
    let was_cut = whole.len() < decoded.len() || proves_a_cut(response);
    let text = without_the_guard(whole.trim());
    if text.is_empty() {
        return match media_type {
            _ if !was_cut => ResponseExamination::Nothing,
            MediaType::Other(kind) => ResponseExamination::NotExamined(kind),
            MediaType::Json
            | MediaType::Html
            | MediaType::PlainText
            | MediaType::Unsaid
            | MediaType::ShownByThePage
            | MediaType::WithoutAReader(_) => ResponseExamination::NotRead(NotRead::LostBody),
        };
    }
    let is_a_page = starts_as_a_page(text);
    if !is_a_page {
        let content = read_json(text, media_type);
        if !content.as_ref().is_some_and(Result::is_ok) {
            if let Some(found) = examine_loose_text(text, rules) {
                return found;
            }
        }
        if let Some(content) = content {
            return examine_json(content, rules);
        }
    }
    if is_a_page || media_type == MediaType::Html {
        let examination = examine_text(whole, bytes, rules);
        let counts = match examination {
            Examination::Recognized { .. } | Examination::UnknownFramework => true,
            Examination::Empty | Examination::NotText | Examination::LooksCut => {
                is_a_page || was_cut
            }
        };
        if counts {
            return ResponseExamination::Html(examination);
        }
    }
    ResponseExamination::NotExamined(media_type.kind())
}

fn without_the_guard(text: &str) -> &str {
    match text.strip_prefix(GUARD_BEFORE_A_JSON) {
        Some(json) => json.trim_start_matches(',').trim_start(),
        None => text,
    }
}

fn had_a_body(response: &Response) -> bool {
    let method = response.method.as_deref().unwrap_or_default();
    if ["HEAD", "OPTIONS", "CONNECT"]
        .iter()
        .any(|name| method.eq_ignore_ascii_case(name))
    {
        return false;
    }
    match response.status {
        None | Some(..=199 | 204 | 205 | 301 | 302 | 303 | 307 | 308) => false,
        Some(304) => response.size > Some(0),
        Some(_) if response.size != Some(0) => true,
        Some(_) => response.content_length != Some(0) && proves_a_cut(response),
    }
}

fn proves_a_cut(response: &Response) -> bool {
    let error = response.error.as_deref().unwrap_or_default();
    let size = response.size.and_then(|size| u64::try_from(size).ok());
    let arrived = size.unwrap_or(0).max(response.body.bytes().len() as u64);
    !["", ERROR_THAT_PROVES_NOTHING].contains(&error)
        || response
            .content_length
            .is_some_and(|promised| promised > arrived + MOST_BYTES_A_COMPRESSION_ADDS)
}

fn read_json(text: &str, media_type: MediaType) -> Option<Result<Value, Unreadable>> {
    if !text.starts_with(['{', '[']) && media_type != MediaType::Json {
        return None;
    }
    match serde_json::from_str::<IgnoredAny>(text) {
        Ok(_) => Some(JsonReader::new().read(text)),
        Err(error) if error.is_eof() => Some(Err(Unreadable::CutShort)),
        Err(_) if media_type == MediaType::Json || has_a_whole_field(text) => {
            Some(Err(Unreadable::InvalidJson))
        }
        Err(_) => None,
    }
}

fn examine_json(content: Result<Value, Unreadable>, rules: &Rules) -> ResponseExamination<'_> {
    if content.as_ref().is_ok_and(livewire::is_an_update) {
        return ResponseExamination::NotRead(NotRead::Format(UnreadFormat::LivewireUpdate));
    }
    ResponseExamination::Json(
        content.and_then(|content| PageSearch::new(rules).find_in(&content, &[])),
    )
}

fn examine_loose_text<'r>(text: &str, rules: &'r Rules) -> Option<ResponseExamination<'r>> {
    if text.len() > LARGEST_LOOSE_TEXT {
        return None;
    }
    let quoted = serde_json::from_str::<String>(text).ok();
    let text = quoted.as_deref().unwrap_or(text);
    let found = PageSearch::new(rules).find_in(&Value::from(text), &[]);
    found
        .as_ref()
        .is_ok_and(|found| !found.is_empty())
        .then_some(ResponseExamination::Json(found))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::har::Messages;

    const CLIENT: &str = r#"{"data":[{"document":"529.982.247-25","password":"inventada-1"}]}"#;
    const IN_THE_CLIENT: &str = "json, cpf-value=data[0].document password=data[0].password";
    const NEXT: &str = r#"<script id="__NEXT_DATA__" type="application/json">{"props":{"pageProps":{"password":"inventada-1"}},"page":"/"}</script>"#;
    const TYPES_THAT_MAY_BE_ANYTHING: [&str; 11] = [
        "text/html",
        "text/html; charset=utf-8",
        "text/plain",
        "application/octet-stream",
        "binary/octet-stream",
        "x-unknown",
        "application/x-unknown-content-type",
        "unknown/unknown",
        "application/unknown",
        "*/*",
        "",
    ];

    fn response(media_type: &str, body: &str) -> Response {
        Response {
            method: Some("GET".to_owned()),
            url: Some("https://api.loja.exemplo/v1/clientes".to_owned()),
            status: Some(200),
            media_type: Some(media_type.to_owned()),
            size: i64::try_from(body.len()).ok(),
            body: Body::Read(body.as_bytes().to_vec()),
            ..Response::default()
        }
    }

    fn without_a_body(media_type: &str, size: Option<i64>) -> Response {
        Response {
            size,
            body: Body::Absent,
            ..response(media_type, "")
        }
    }

    fn describe(response: &Response) -> String {
        let rules = Rules::of_the_project().unwrap();
        let count = |found: &[Finding]| {
            let found: Vec<_> = found
                .iter()
                .map(|found| format!("{}={}", found.rule.id, found.path.as_deref().unwrap()))
                .collect();
            if found.is_empty() {
                "limpo".to_owned()
            } else {
                found.join(" ")
            }
        };
        match examine_response(response, &rules) {
            ResponseExamination::Json(Ok(found)) => format!("json, {}", count(&found)),
            ResponseExamination::Json(Err(reason)) => format!("json, {reason:?}"),
            ResponseExamination::Html(Examination::Recognized { read, end, .. }) => {
                let found: Vec<_> = read
                    .into_iter()
                    .flat_map(|page| page.payloads)
                    .flat_map(Result::unwrap)
                    .collect();
                format!("html {end:?}, {}", count(&found))
            }
            ResponseExamination::Html(other) => format!("html {other:?}"),
            ResponseExamination::NotRead(reason) => format!("não lida, {reason:?}"),
            ResponseExamination::NotExamined(kind) => format!("não examinada, {kind:?}"),
            ResponseExamination::Nothing => "nada".to_owned(),
        }
    }

    fn describe_body(media_type: &str, body: &str) -> String {
        describe(&response(media_type, body))
    }

    const LOST: &str = "não lida, LostBody";

    #[test]
    fn the_start_of_the_body_decides_before_the_type() {
        for media_type in TYPES_THAT_MAY_BE_ANYTHING.into_iter().chain([
            "application/json",
            "application/problem+json",
            "text/csv",
            "application/xml",
        ]) {
            for body in [
                CLIENT.to_owned(),
                format!("\u{feff}\n  {CLIENT}\n"),
                format!("\u{a0}{CLIENT}\u{2028}"),
                format!(")]}}',\n{CLIENT}"),
                format!("{CLIENT}\0\0"),
            ] {
                let found = describe_body(media_type, &body);
                assert_eq!(found, IN_THE_CLIENT, "{media_type} {body:?}");
            }
            for start in [
                "<!DOCTYPE html><html>",
                "\n<!-- a --><!doctype html><html>",
                "<html lang=pt>",
                "<?xml version=\"1.0\"?>\n<!DOCTYPE html><html>",
            ] {
                let page = format!("{start}<body>{NEXT}</body></html>");
                let found = describe_body(media_type, &page);
                assert_eq!(
                    found, "html Found, password=props.pageProps.password",
                    "{media_type} {start}"
                );
            }
        }
    }

    #[test]
    fn data_without_any_json_around_it_is_found_and_other_text_is_counted() {
        for media_type in [
            "text/plain",
            "text/html",
            "application/jwt",
            "application/json",
            "",
        ] {
            for (body, expected) in [
                ("529.982.247-25", "json, cpf-value="),
                (" ana@loja.exemplo\n", "json, email-value="),
                ("\"529.982.247-25\"", "json, cpf-value="),
                ("\"ana\\u0040loja.exemplo\"", "json, email-value="),
            ] {
                let found = describe_body(media_type, body);
                assert_eq!(found, expected, "{media_type} {body}");
            }
        }
        for (size, expected) in [
            (64 * 1024, "json, email-value="),
            (64 * 1024 + 1, "não examinada, Text"),
        ] {
            let end = "@loja.exemplo";
            let email = format!("{}{end}", "a".repeat(size - end.len()));
            assert_eq!(describe_body("text/plain", &email), expected, "{size}");
        }
        for (media_type, body, kind) in [
            ("text/plain", "Fale com ana@loja.exemplo", "Text"),
            ("text/plain", "[2026-12-30 10:00:00] INFO", "Text"),
            ("text/plain", "{ isto não é json }", "Text"),
            ("text/plain", "\"Fale com a Ana\"", "Text"),
            ("text/plain", "\"aspas\" no começo", "Text"),
            ("text/plain", "[\"a\"] sobra", "Text"),
            ("text/markdown", "# Oi", "Text"),
            ("text/html", "<tr><td>Ana</td></tr>", "PieceOfHtml"),
            ("text/csv; charset=utf-8", "nome,cpf", "Csv"),
            ("application/xml", "<a/>", "Xml"),
            ("application/rss+xml", "<a/>", "Xml"),
            ("application/pdf", "%PDF", "Pdf"),
            ("application/x-www-form-urlencoded", "a=1", "Form"),
            ("multipart/form-data; boundary=x", "--x", "Form"),
            ("application/zip", "PK", "Other"),
            ("", "PK", "Other"),
        ] {
            let found = describe_body(media_type, body);
            assert_eq!(
                found,
                format!("não examinada, {kind}"),
                "{media_type} {body}"
            );
        }
    }

    #[test]
    fn what_a_page_only_shows_or_runs_is_never_examined() {
        for media_type in [
            "image/png",
            "image/svg+xml",
            "font/woff2",
            "application/font-woff",
            "application/x-font-ttf",
            "application/vnd.ms-fontobject",
            "audio/mpeg",
            "video/mp4",
            "text/css; charset=utf-8",
        ] {
            assert_eq!(describe_body(media_type, CLIENT), "nada", "{media_type}");
        }
        for media_type in [
            "text/javascript",
            "application/x-javascript",
            "Text/JavaScript",
        ] {
            let found = describe_body(media_type, CLIENT);
            assert_eq!(found, "não examinada, JavaScript", "{media_type}");
        }
        for (messages, expected) in [
            (Messages::WebSocket, "não examinada, WebSocket"),
            (Messages::EventSource, "não examinada, EventSource"),
        ] {
            for size in [Some(0), Some(24)] {
                let conversation = Response {
                    messages: Some(messages),
                    ..without_a_body("x-unknown", size)
                };
                assert_eq!(describe(&conversation), expected);
            }
        }
    }

    #[test]
    fn what_the_browser_blocked_is_never_a_lost_body_if_the_page_only_shows_it() {
        for (resource, error, expected) in [
            ("image", "net::ERR_FAILED", "nada"),
            ("font", "net::ERR_FAILED", "nada"),
            ("media", "net::ERR_FAILED", "nada"),
            ("stylesheet", "net::ERR_FAILED", "nada"),
            ("fetch", "net::ERR_FAILED", LOST),
            ("script", "net::ERR_FAILED", LOST),
            ("image", "net::ERR_BLOCKED_BY_ORB", LOST),
        ] {
            let blocked = Response {
                error: Some(error.to_owned()),
                resource_type: Some(resource.to_owned()),
                ..without_a_body("x-unknown", Some(0))
            };
            assert_eq!(describe(&blocked), expected, "{resource}");
        }
        let arrived = Response {
            resource_type: Some("image".to_owned()),
            ..response("application/octet-stream", CLIENT)
        };
        assert_eq!(describe(&arrived), IN_THE_CLIENT);
    }

    #[test]
    fn a_body_in_utf_16_is_not_a_cut_one() {
        let page = format!("<!doctype html><html>{NEXT}</html>");
        for order in [u16::to_le_bytes, u16::to_be_bytes] {
            for (text, expected) in [
                (CLIENT, IN_THE_CLIENT),
                (
                    page.as_str(),
                    "html Found, password=props.pageProps.password",
                ),
                ("<p>oi</p>", "não examinada, PieceOfHtml"),
            ] {
                let mut answer = response("text/html", "");
                let units = "\u{feff}".encode_utf16().chain(text.encode_utf16());
                answer.body = Body::Read(units.flat_map(order).collect());
                assert_eq!(describe(&answer), expected);
            }
        }
    }

    #[test]
    fn a_known_format_without_a_reader_is_named_with_or_without_the_body() {
        for (media_type, url, body, format) in [
            ("text/x-component", "/a", "0:[]", "Framework(NextAppRouter)"),
            (
                "text/x-script",
                "/a.data",
                r#"[{"_1":2},"a"]"#,
                "Framework(RemixAndReactRouter)",
            ),
            ("text/sveltekit-data", "/a", "{}", "Framework(SvelteKit)"),
            (
                "application/json",
                "/a/__data.json?x=1",
                r#"{"type":"data"}"#,
                "Framework(SvelteKit)",
            ),
            (
                "application/json",
                "/a.html__data.json",
                r#"{"type":"data"}"#,
                "Framework(SvelteKit)",
            ),
            (
                "application/json+devalue",
                "/_actions/a",
                "[]",
                "Framework(Astro)",
            ),
            (
                "text/javascript",
                "/a/_payload.js",
                "export default {}",
                "Framework(NuxtInJavaScript)",
            ),
            (
                "application/x-ndjson",
                "/a",
                "{\"a\":1}\n{\"a\":2}",
                "JsonLines",
            ),
            ("application/jsonl", "/a", "{}", "JsonLines"),
            ("application/json-seq", "/a", "{}", "JsonLines"),
        ] {
            let read = Response {
                url: Some(format!("https://loja.exemplo{url}")),
                ..response(media_type, body)
            };
            let lost = Response {
                body: Body::Absent,
                size: Some(9),
                ..read
            };
            let expected = format!("não lida, Format({format})");
            assert_eq!(describe(&lost), expected, "{media_type} {url}");
            let read = Response {
                body: Body::Read(body.as_bytes().to_vec()),
                ..lost
            };
            assert_eq!(describe(&read), expected, "{media_type} {url}");
        }
        let update = r#"{"components":[{"snapshot":"{\"data\":{\"password\":\"a1\"}}","effects":{}}],"assets":[]}"#;
        assert_eq!(
            describe_body("application/json", update),
            "não lida, Format(LivewireUpdate)"
        );
        for other in [
            r#"{"components":[]}"#,
            r#"{"components":[{"snapshot":1}]}"#,
            r#"{"components":{"snapshot":"a"}}"#,
        ] {
            assert_eq!(describe_body("application/json", other), "json, limpo");
        }
    }

    #[test]
    fn a_json_that_ends_in_the_middle_was_cut_in_any_type() {
        let half = &CLIENT[..CLIENT.len() - 9];
        for media_type in TYPES_THAT_MAY_BE_ANYTHING
            .into_iter()
            .chain(["application/json"])
        {
            for body in [half.to_owned(), format!("{half}\0\0\0"), "[1,2".to_owned()] {
                let found = describe_body(media_type, &body);
                assert_eq!(found, "json, CutShort", "{media_type} {body:?}");
            }
        }
    }

    #[test]
    fn a_json_with_a_mistake_is_a_failure_if_it_is_called_json_or_had_a_whole_field() {
        for body in [
            "Unauthorized",
            "[1}",
            "{a:1}",
            "<h1>Erro</h1>",
            "[\"a\"] sobra",
        ] {
            let found = describe_body("application/json", body);
            assert_eq!(found, "json, InvalidJson", "{body}");
        }
        for body in [
            "{\"a\":1}\n{\"a\":2}\n",
            "{\"a\":\"b\",}",
            "[{\"a\":{\"b\":null}} x",
            "{\"a\":[{\"b\":1 x",
            "{\"a\":{}} x",
            "{\"nome\":\"\\ud83d\"}",
        ] {
            for media_type in TYPES_THAT_MAY_BE_ANYTHING {
                let found = describe_body(media_type, body);
                assert_eq!(found, "json, InvalidJson", "{media_type} {body}");
            }
        }
    }

    #[test]
    fn a_json_above_the_limit_or_too_deep_is_a_failure_in_any_type() {
        let large = format!("[\"{}\"]", "a".repeat(10 * 1024 * 1024));
        let deep = format!("{}{}", "[".repeat(200), "]".repeat(200));
        for media_type in ["application/json", "text/plain"] {
            assert_eq!(describe_body(media_type, &large), "json, TooLarge");
            assert_eq!(describe_body(media_type, &deep), "json, InvalidJson");
        }
        let log = format!("[aviso] {}", "a".repeat(10 * 1024 * 1024));
        assert_eq!(describe_body("text/plain", &log), "não examinada, Text");
    }

    #[test]
    fn a_page_without_its_end_follows_the_rule_of_the_saved_pages() {
        let page = format!("<!doctype html><html><body>{NEXT}");
        assert_eq!(
            describe_body("text/html", &page),
            "html Missing, password=props.pageProps.password"
        );
        assert_eq!(
            describe_body("text/html", "<!doctype html><html><p>oi"),
            "html LooksCut"
        );
        for media_type in ["text/html", "application/xhtml+xml"] {
            let found = describe_body(media_type, NEXT);
            assert_eq!(
                found, "html Missing, password=props.pageProps.password",
                "{media_type}"
            );
        }
        assert_eq!(
            describe_body("text/html", "<p>oi</p></body></html>"),
            "html UnknownFramework"
        );
    }

    #[test]
    fn a_page_with_bytes_that_are_not_text_is_not_read_as_in_the_saved_pages() {
        let mut answer = response("text/html", "");
        answer.body = Body::Read(b"<!doctype html><html>a\xe7\xe3o</html>".to_vec());
        assert_eq!(describe(&answer), "html NotText");
    }

    #[test]
    fn a_piece_of_a_page_is_only_cut_when_something_proves_it() {
        let piece = "<tr><td>Ana</td></tr>";
        let whole = response("text/html", piece);
        let with_error = |error: &str| Response {
            error: Some(error.to_owned()),
            ..response("text/html", piece)
        };
        let with_length = |length: u64| Response {
            content_length: Some(length),
            ..response("text/html", piece)
        };
        let filled = response("text/html", &format!("{piece}\0\0\0"));
        for (response, is_cut) in [
            (whole, false),
            (with_error(""), false),
            (with_error("net::ERR_ABORTED"), false),
            (with_error("net::ERR_INCOMPLETE_CHUNKED_ENCODING"), true),
            (with_length(0), false),
            (with_length(piece.len() as u64 + 32), false),
            (with_length(piece.len() as u64 + 33), true),
            (filled, true),
        ] {
            let expected = if is_cut {
                "html LooksCut"
            } else {
                "não examinada, PieceOfHtml"
            };
            assert_eq!(describe(&response), expected, "{response:?}");
        }
    }

    #[test]
    fn nothing_accuses_a_body_that_opens() {
        let page = "<!doctype html><html><body>oi</body></html>";
        for (media_type, body, expected) in [
            ("application/json", CLIENT, IN_THE_CLIENT),
            ("text/plain", CLIENT, IN_THE_CLIENT),
            ("text/html", page, "html UnknownFramework"),
        ] {
            for accused in [
                Response {
                    error: Some("net::ERR_CONTENT_LENGTH_MISMATCH".to_owned()),
                    ..response(media_type, body)
                },
                Response {
                    content_length: Some(999_999),
                    size: Some(0),
                    ..response(media_type, body)
                },
                Response {
                    status: Some(304),
                    ..response(media_type, body)
                },
            ] {
                assert_eq!(describe(&accused), expected, "{accused:?}");
            }
        }
    }

    #[test]
    fn a_body_that_should_be_there_was_lost_in_the_types_that_would_be_examined() {
        for media_type in TYPES_THAT_MAY_BE_ANYTHING
            .into_iter()
            .chain(["application/json"])
        {
            for size in [Some(24), Some(-1), None] {
                let absent = without_a_body(media_type, size);
                assert_eq!(describe(&absent), LOST, "{media_type} {size:?}");
                let empty = Response {
                    body: Body::Read(Vec::new()),
                    ..absent
                };
                assert_eq!(describe(&empty), LOST, "{media_type} {size:?}");
            }
            assert_eq!(describe_body(media_type, "\0\0\0\0"), LOST, "{media_type}");
            assert_eq!(describe_body(media_type, ""), "nada", "{media_type}");
            assert_eq!(describe_body(media_type, " \n"), "nada", "{media_type}");
            assert_eq!(describe_body(media_type, " \n\0"), LOST, "{media_type}");
        }
        for (media_type, expected) in [
            ("image/png", "nada"),
            ("text/csv", "não examinada, Csv"),
            ("text/javascript", "não examinada, JavaScript"),
        ] {
            let absent = without_a_body(media_type, Some(24));
            assert_eq!(describe(&absent), expected, "{media_type}");
            for body in ["\0\0", " \n\0"] {
                assert_eq!(describe_body(media_type, body), expected, "{media_type}");
            }
        }
        let without_a_type = Response {
            media_type: None,
            ..without_a_body("", Some(24))
        };
        assert_eq!(describe(&without_a_type), LOST);
    }

    #[test]
    fn a_body_of_size_zero_was_lost_only_when_something_proves_it() {
        let empty = || without_a_body("application/json", Some(0));
        let with_length = |length: u64| Response {
            content_length: Some(length),
            ..empty()
        };
        let with_error = |error: &str| Response {
            error: Some(error.to_owned()),
            ..empty()
        };
        for (response, expected) in [
            (empty(), "nada"),
            (with_length(0), "nada"),
            (with_length(32), "nada"),
            (with_length(33), LOST),
            (with_error(""), "nada"),
            (with_error("net::ERR_ABORTED"), "nada"),
            (with_error("net::ERR_BLOCKED_BY_ORB"), LOST),
            (
                Response {
                    content_length: Some(0),
                    ..with_error("net::ERR_BLOCKED_BY_ORB")
                },
                "nada",
            ),
        ] {
            assert_eq!(describe(&response), expected, "{response:?}");
        }
    }

    #[test]
    fn an_answer_that_never_has_a_body_is_not_a_lost_one() {
        let of = |method: &str, status: Option<i64>, size: Option<i64>| Response {
            method: Some(method.to_owned()),
            status,
            content_length: Some(349),
            ..without_a_body("application/json", size)
        };
        for (method, status) in [
            ("HEAD", 200),
            ("head", 200),
            ("OPTIONS", 200),
            ("CONNECT", 200),
            ("GET", 0),
            ("GET", -1),
            ("GET", 101),
            ("GET", 204),
            ("GET", 205),
            ("GET", 301),
            ("GET", 302),
            ("GET", 303),
            ("GET", 307),
            ("GET", 308),
        ] {
            for size in [Some(67), Some(-1), None] {
                let answer = of(method, Some(status), size);
                assert_eq!(describe(&answer), "nada", "{method} {status} {size:?}");
            }
        }
        assert_eq!(describe(&of("GET", None, Some(67))), "nada");
        for (size, expected) in [(Some(0), "nada"), (Some(-1), "nada"), (Some(67), LOST)] {
            assert_eq!(describe(&of("GET", Some(304), size)), expected);
        }
        assert_eq!(describe(&of("GET", Some(500), Some(67))), LOST);
    }

    #[test]
    fn a_body_the_reader_could_not_give_counts_only_where_it_would_be_examined() {
        for (body, reason) in [
            (Body::TooLarge, "LargeBody"),
            (Body::InvalidBase64, "InvalidBase64"),
        ] {
            let of = |media_type: &str, body| Response {
                body,
                ..response(media_type, "")
            };
            let mut answer = of("application/json", body);
            assert_eq!(describe(&answer), format!("não lida, {reason}"));
            answer.media_type = Some("video/mp4".to_owned());
            assert_eq!(describe(&answer), "nada");
            answer.media_type = Some("application/zip".to_owned());
            assert_eq!(describe(&answer), "não examinada, Other");
        }
    }
}
