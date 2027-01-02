use std::mem;
use std::slice;

use serde::de::IgnoredAny;
use serde_json::Value;

use crate::examination::{
    Examination, FrameworkInPage, SeePayload, decode, examine_readings, examine_text,
};
use crate::extraction::Unreadable;
use crate::findings::{Finding, FindingsKept, PageSearch, Wanted};
use crate::framework::Framework;
use crate::har::{Body, Response};
use crate::html_pieces::starts_as_a_page;
use crate::inertia;
use crate::json_in_text::ClosedTexts;
use crate::json_reader::JsonReader;
use crate::later_data::{FoundIn, LaterData};
use crate::media_type::{Kind, MediaType, UnreadFormat, was_asked_to_be_shown};
use crate::nuxt;
use crate::rules::Rules;
use crate::text_of_the_screen::find_text_of_the_screen;
use crate::unread_answers;
use crate::whole_field::has_a_whole_field;

pub(crate) const MOST_BYTES_A_COMPRESSION_ADDS: u64 = 32;
const LARGEST_LOOSE_TEXT: usize = 64 * 1024;
const GUARD_BEFORE_A_JSON: &str = ")]}'";
const ERROR_THAT_PROVES_NOTHING: &str = "net::ERR_ABORTED";

#[derive(Debug, PartialEq, Eq)]
pub enum ResponseExamination<'r> {
    Json {
        found: Result<Vec<Finding<'r>>, Unreadable>,
        closed_texts: ClosedTexts,
        findings_kept: FindingsKept,
    },
    Framework(FrameworkInPage<'r>),
    Html(Examination<'r>),
    NotRead(NotRead),
    NotExamined(Kind),
    Nothing,
}

impl<'r> ResponseExamination<'r> {
    pub fn forget_the_findings(&mut self) {
        if let Self::Json {
            found: Ok(found), ..
        } = self
        {
            *found = Vec::new();
        }
        for examined in self.frameworks_mut() {
            examined.forget_the_findings();
        }
    }

    pub(crate) fn frameworks(&self) -> &[FrameworkInPage<'r>] {
        match self {
            Self::Framework(examined) => slice::from_ref(examined),
            Self::Html(Examination::Recognized { read, .. }) => read,
            Self::Html(
                Examination::Empty
                | Examination::NotText
                | Examination::LooksCut
                | Examination::UnknownFramework,
            )
            | Self::Json { .. }
            | Self::NotRead(_)
            | Self::NotExamined(_)
            | Self::Nothing => &[],
        }
    }

    pub(crate) fn frameworks_mut(&mut self) -> &mut [FrameworkInPage<'r>] {
        match self {
            Self::Framework(examined) => slice::from_mut(examined),
            Self::Html(Examination::Recognized { read, .. }) => read,
            Self::Html(
                Examination::Empty
                | Examination::NotText
                | Examination::LooksCut
                | Examination::UnknownFramework,
            )
            | Self::Json { .. }
            | Self::NotRead(_)
            | Self::NotExamined(_)
            | Self::Nothing => &mut [],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotRead {
    LostBody,
    LargeBody,
    InvalidBase64,
    Format(UnreadFormat),
}

#[must_use]
pub fn examine_response<'r>(
    response: &Response,
    wanted: Wanted<'r>,
    later: &mut LaterData,
) -> ResponseExamination<'r> {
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
        (MediaType::Other(Kind::JavaScript), _) => examine_a_script(response),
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
        ) => examine_body(response, media_type, wanted, later),
    }
}

fn examine_body<'r>(
    response: &Response,
    media_type: MediaType,
    wanted: Wanted<'r>,
    later: &mut LaterData,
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
        if let Some(format) = unread_answers::find_in_a_text(text) {
            return ResponseExamination::NotRead(NotRead::Format(format));
        }
        let content = read_json(text, media_type);
        if !content.as_ref().is_some_and(Result::is_ok) {
            if let Some(found) = examine_loose_text(text, wanted) {
                return found;
            }
        }
        if let Some(content) = content {
            return examine_json(content, response, wanted, later);
        }
    }
    if is_a_page || media_type == MediaType::Html {
        let search = PageSearch::new(wanted, response.body.bytes().len());
        let mut examination = examine_text(whole, bytes, search, &mut |framework, payload| {
            later.see(response, FoundIn::APage, framework, payload);
        });
        if let Examination::Recognized { read, .. } = &mut examination {
            for examined in read {
                show_only_routes(examined, wanted.rules);
            }
        }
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

fn examine_a_script<'r>(response: &Response) -> ResponseExamination<'r> {
    let (text, _) = decode(response.body.bytes());
    match unread_answers::find_in_a_text(text.trim_start()) {
        Some(format) => ResponseExamination::NotRead(NotRead::Format(format)),
        None => ResponseExamination::NotExamined(Kind::JavaScript),
    }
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

fn examine_json<'r>(
    content: Result<Value, Unreadable>,
    response: &Response,
    wanted: Wanted<'r>,
    later: &mut LaterData,
) -> ResponseExamination<'r> {
    let content = match content {
        Ok(content) => content,
        Err(reason) => {
            return ResponseExamination::Json {
                found: Err(reason),
                closed_texts: ClosedTexts::default(),
                findings_kept: FindingsKept::All,
            };
        }
    };
    if let Some(format) = unread_answers::find_in_a_json(&content) {
        return ResponseExamination::NotRead(NotRead::Format(format));
    }
    let mut search = PageSearch::new(wanted, response.body.bytes().len());
    let (framework, readings) = if inertia::is_a_page_object(&content) {
        (Framework::Inertia, vec![inertia::read_payload(content)])
    } else if content.is_array() && nuxt::is_a_file_of_the_data(response.path(), ".json") {
        (
            Framework::Nuxt,
            nuxt::read_file(content, response.body.bytes().len()),
        )
    } else {
        let on_the_screen = find_text_of_the_screen(response, &content);
        return ResponseExamination::Json {
            found: search.find_in_an_answer(&content, on_the_screen),
            closed_texts: search.take_the_closed_texts(),
            findings_kept: search.take_the_findings_kept(),
        };
    };
    let see: SeePayload = &mut |framework, payload| {
        later.see(response, FoundIn::AnAnswer, framework, payload);
    };
    let mut examined = examine_readings(framework, readings, &mut search, see);
    show_only_routes(&mut examined, wanted.rules);
    ResponseExamination::Framework(examined)
}

fn show_only_routes(examined: &mut FrameworkInPage, rules: &Rules) {
    let left_out = mem::take(&mut examined.left_out);
    examined.left_out = left_out.with_only_the_route_of_an_address(examined.framework, rules);
}

fn examine_loose_text<'r>(text: &str, wanted: Wanted<'r>) -> Option<ResponseExamination<'r>> {
    if text.len() > LARGEST_LOOSE_TEXT {
        return None;
    }
    let quoted = serde_json::from_str::<String>(text).ok();
    let mut search = PageSearch::new(wanted, text.len());
    let found = search.find_in(&Value::from(quoted.as_deref().unwrap_or(text)), &[]);
    let closed_texts = search.take_the_closed_texts();
    let has_a_finding = found.as_ref().is_ok_and(|found| !found.is_empty());
    let has_a_closed_json = text.starts_with('"') && closed_texts.count > 0;
    (has_a_finding || has_a_closed_json).then_some(ResponseExamination::Json {
        found,
        closed_texts,
        findings_kept: search.take_the_findings_kept(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::examination::examine_page;
    use crate::extraction::LeftOut;
    use crate::har::Messages;
    use crate::html_pieces::{Piece, read_pieces};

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

    fn examine<'r>(response: &Response, rules: &'r Rules) -> ResponseExamination<'r> {
        examine_response(response, rules.into(), &mut LaterData::default())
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
        match examine(response, &rules) {
            ResponseExamination::Json {
                found: Ok(found), ..
            } => format!("json, {}", count(&found)),
            ResponseExamination::Json {
                found: Err(reason), ..
            } => format!("json, {reason:?}"),
            ResponseExamination::Framework(examined) => {
                let id = examined.framework.id();
                let read: Result<Vec<_>, _> = examined.payloads.into_iter().collect();
                let found = match read {
                    Ok(read) => count(&read.into_iter().flatten().collect::<Vec<_>>()),
                    Err(reason) => format!("{reason:?}"),
                };
                let LeftOut {
                    asked_for_later,
                    failed_on_the_server,
                } = examined.left_out;
                let left_out: Vec<_> = asked_for_later
                    .into_iter()
                    .chain(failed_on_the_server)
                    .map(|name| format!(", falta {name}"))
                    .collect();
                format!("{id}, {found}{}", left_out.concat())
            }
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

    fn count_the_paths(response: &Response) -> (usize, usize) {
        let rules = Rules::of_the_project().unwrap();
        let mut examination = examine(response, &rules);
        let found = if let ResponseExamination::Json { found, .. } = &mut examination {
            found
        } else {
            &mut examination.frameworks_mut()[0].payloads[0]
        };
        let found = found.as_ref().unwrap();
        let paths = found.iter().filter_map(|found| found.path.as_ref());
        (found.len(), paths.map(String::len).sum())
    }

    #[test]
    fn a_small_answer_does_not_give_many_long_paths() {
        let users = vec![serde_json::json!({"password": "a1"}); 500];
        let data = serde_json::json!({"k".repeat(1_000): users});
        let next = format!(
            r#"<script id="__NEXT_DATA__" type="application/json">{{"props":{{"pageProps":{data}}},"page":"/"}}</script></html>"#
        );
        for (media_type, body) in [
            ("application/json", data.to_string()),
            ("text/plain", Value::from(data.to_string()).to_string()),
            (
                "application/json",
                format!(r#"{{"component":"A","props":{data},"url":"/","version":"1"}}"#),
            ),
            ("text/html", format!("<!doctype html><html>{next}")),
        ] {
            let (found, shown) = count_the_paths(&response(media_type, &body));
            assert_eq!(found, 500, "{media_type}");
            assert!(
                (10 * body.len()..10 * body.len() + 2_000).contains(&shown),
                "{media_type}: {shown} em {}",
                body.len()
            );
        }
    }

    #[test]
    fn a_small_file_of_nuxt_does_not_become_a_huge_payload() {
        let file = serde_json::json!([{"data": 1}, vec![2; 300], vec![3; 300], "a"]).to_string();
        let mut answer = response("application/json", &file);
        answer.url = Some("https://loja.exemplo/a/_payload.json".to_owned());
        assert_eq!(describe(&answer), "nuxt, TooLarge");
    }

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
            (
                "text/x-turbo",
                "/a.data",
                r#"[{"1":2},"a"]"#,
                "Framework(RemixAndReactRouter)",
            ),
            (
                "application/javascript",
                "/_nuxt/static/1700000000/a/payload.js",
                "a",
                "Framework(NuxtInJavaScript)",
            ),
            (
                "application/javascript",
                "/loja/_nuxt/static/1700000000/state.js",
                "a",
                "Framework(NuxtInJavaScript)",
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
                "text/javascript",
                "/a/_payload.5f3a9C.js",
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
        let action = |data: &str| {
            let data = Value::from(data);
            let action = format!(r#"{{"type":"success","status":200,"data":{data}}}"#);
            describe_body("application/json", &action)
        };
        let list = r#"[{"email":1,"password":2},"ana@loja.exemplo","inventada-1"]"#;
        assert_eq!(action(list), "não lida, Format(Framework(SvelteKit))");
        assert_eq!(action("-1"), "json, limpo");
    }

    #[test]
    fn a_script_with_a_name_of_nuxt_in_another_folder_is_a_common_one() {
        for url in ["/js/payload.js", "/js/state.js", "/_nuxt/static/1/app.js"] {
            let script = Response {
                url: Some(format!("https://loja.exemplo{url}")),
                ..response("application/javascript", "a")
            };
            assert_eq!(describe(&script), "não examinada, JavaScript", "{url}");
        }
    }

    #[test]
    fn a_known_format_is_named_by_its_body_when_the_type_says_something_else() {
        let turbo = r#"[{"_1":2},"routes/a",{"_3":4},"data",{"_5":6},"password","inventada-1"]"#;
        let old_turbo = turbo.replace('_', "");
        let stream = "1:\"$Sreact.fragment\"\n0:{\"password\":\"inventada-1\"}\n";
        let old_stream = "M1:{\"id\":\"a\"}\nJ0:{\"password\":\"inventada-1\"}\n";
        let old_livewire = r#"{"effects":{"html":"<div>"},"serverMemo":{"checksum":"a"}}"#;
        let first_livewire = r#"{"id":"a","dom":"<div>","data":[],"checksum":"a"}"#;
        let solid = r#";0x0000002c;{"t":10,"p":{"k":["password"],"v":["inventada-1"]}}"#;
        let solid_in_a_script = r#";0x00000028;(self.$R={}),($R=>$R[0]={password:"a1"})"#;
        let state = r#"window.__NUXT__={state:{password:"inventada-1"}};"#;
        let payload = r#"__NUXT_JSONP__("/a", {data:[{password:"inventada-1"}]});"#;
        for (body, format) in [
            (turbo, "RemixAndReactRouter"),
            (old_turbo.as_str(), "RemixAndReactRouter"),
            (stream, "NextAppRouter"),
            (old_stream, "NextAppRouter"),
            (old_livewire, "OldLivewire"),
            (state, "NuxtInJavaScript"),
            (payload, "NuxtInJavaScript"),
            (first_livewire, "OldLivewire"),
            (solid, "SolidStart"),
            (solid_in_a_script, "SolidStart"),
        ] {
            for media_type in [
                "",
                "text/plain",
                "text/html",
                "application/octet-stream",
                "application/json",
                "application/javascript",
            ] {
                let is_a_script = media_type.contains("javascript");
                let expected = if is_a_script && body.starts_with(['{', '[']) {
                    "não examinada, JavaScript".to_owned()
                } else {
                    format!("não lida, Format(Framework({format}))")
                };
                for body in [body.to_owned(), format!("\u{feff}\n {body}")] {
                    let found = describe_body(media_type, &body);
                    assert_eq!(found, expected, "{media_type} {body}");
                }
            }
        }
        let with_later_data = r#"[{"_1":2},"data",["P",2]]"#.to_owned() + "\nP2:[\"a1\"]\n";
        assert_eq!(
            describe_body("application/octet-stream", &with_later_data),
            "não lida, Format(Framework(RemixAndReactRouter))"
        );
    }

    #[test]
    fn an_update_of_livewire_is_not_a_common_json() {
        let whole = r#"{"snapshot":"{\"data\":{\"password\":\"a1\"}}","effects":{}}"#;
        let skipped = r#"{"skip":true,"id":"b2"}"#;
        for components in [
            whole.to_owned(),
            format!("{whole},{skipped}"),
            format!("{skipped},{skipped},{whole}"),
        ] {
            let update = format!(r#"{{"components":[{components}],"assets":[]}}"#);
            assert_eq!(
                describe_body("application/json", &update),
                "não lida, Format(LivewireUpdate)",
                "{components}"
            );
        }
        for other in [
            r#"{"components":[]}"#,
            r#"{"components":[{"skip":true,"id":"b2"}]}"#,
            r#"{"components":[{"snapshot":"a"},{"skip":false,"id":"b2"}]}"#,
            r#"{"components":[{"snapshot":"a"},{"skip":1,"id":"b2"}]}"#,
            r#"{"components":[{"snapshot":"a"},{"id":"b2"}]}"#,
            r#"{"components":[{"snapshot":"a"},{"snapshot":1}]}"#,
            r#"{"components":[{"snapshot":1}]}"#,
            r#"{"components":{"snapshot":"a"}}"#,
        ] {
            assert_eq!(describe_body("application/json", other), "json, limpo");
        }
        let with_a_skip = r#"{"components":[{"skip":true,"password":"inventada-1"}]}"#;
        assert_eq!(
            describe_body("application/json", with_a_skip),
            "json, password=components[0].password"
        );
    }

    const PAYLOAD_OF_NUXT: &str = "/conta/_payload.json?_b=lab";

    fn examine_the_page<'r>(html: &str, rules: &'r Rules) -> FrameworkInPage<'r> {
        let Examination::Recognized { mut read, .. } = examine_page(html.as_bytes(), rules.into())
        else {
            panic!("a página não foi reconhecida");
        };
        read.remove(0)
    }

    fn text_with_the_data(html: &str, mark: &str) -> String {
        let mut found = None;
        read_pieces(html, |piece| match piece {
            Piece::Script(tag, code) if tag.attribute(mark).is_some() => found = Some(code),
            Piece::Tag(tag) => found = found.take().or(tag.attribute(mark).map(Into::into)),
            Piece::Script(..) | Piece::CutScript(..) | Piece::CutTag(_) => {}
        });
        found.unwrap()
    }

    fn at(path: &str, body: &str) -> Response {
        Response {
            url: Some(format!("https://loja.exemplo{path}")),
            ..response("application/json", body)
        }
    }

    #[test]
    fn the_json_of_inertia_gives_the_same_as_its_page() {
        let rules = Rules::of_the_project().unwrap();
        for html in [
            include_str!("../../../testdata/inertia/adapter-2-leaky.html"),
            include_str!("../../../testdata/inertia/adapter-2-safe.html"),
            include_str!("../../../testdata/inertia/adapter-3-leaky.html"),
            include_str!("../../../testdata/inertia/adapter-2-deferred-safe.html"),
            include_str!("../../../testdata/inertia/adapter-3-deferred-safe.html"),
            include_str!("../../../testdata/inertia/adapter-3-nested-deferred-safe.html"),
            include_str!("../../../testdata/inertia/adapter-3-rescued-safe.html"),
            include_str!("../../../testdata/inertia/adapter-3-safe.html"),
        ] {
            let page_object = text_with_the_data(html, "data-page");
            let answer = at("/conta", &page_object);
            let in_the_page = ResponseExamination::Framework(examine_the_page(html, &rules));
            assert_eq!(examine(&answer, &rules), in_the_page);
        }
    }

    #[test]
    fn only_the_route_of_an_address_with_the_missing_data_is_shown() {
        let rules = Rules::of_the_project().unwrap();
        for (address, shown) in [
            (
                "/pedidos/88121/_payload.json?x=1",
                "/pedidos/…/_payload.json",
            ),
            ("./pedidos/88121/_payload.json", "…"),
            ("veiculos/ABC1D23/_payload.json", "…"),
            (
                "HTTPS://loja.exemplo/pedidos/88121/_payload.json",
                "https://loja.exemplo/pedidos/…/_payload.json",
            ),
        ] {
            let page = format!(
                r#"<!doctype html><html><script type="application/json" data-nuxt-data="a" data-src="{address}">[{{"state":1}},{{}}]</script></html>"#
            );
            let examination = examine(&response("text/html", &page), &rules);
            let names = &examination.frameworks()[0].left_out.asked_for_later;
            assert_eq!(names.iter().collect::<Vec<_>>(), [shown], "{address}");
        }
        for (page, shown) in [
            (
                include_str!("../../../testdata/livewire/livewire-4-lazy-safe.html"),
                "lazy-orders",
            ),
            (
                include_str!("../../../testdata/next-pages-router/next-16-fallback-safe.html"),
                "pageProps",
            ),
        ] {
            let examination = examine(&response("text/html", page), &rules);
            let names = &examination.frameworks()[0].left_out.asked_for_later;
            assert_eq!(names.iter().collect::<Vec<_>>(), [shown]);
        }
        let page_object = r#"{"component":"A","props":{},"url":"/","deferredProps":{"a":["https://loja.exemplo/pedidos/88121","total"]}}"#;
        assert_eq!(
            describe_body("application/json", page_object),
            "inertia, limpo, falta https://loja.exemplo/pedidos/…, falta total"
        );
    }

    #[test]
    fn forgetting_the_findings_gives_their_memory_back() {
        let rules = Rules::of_the_project().unwrap();
        let page_object = r#"{"component":"A","props":{"password":"a1"},"url":"/"}"#;
        for (media_type, body) in [
            ("application/json", CLIENT),
            ("application/json", page_object),
            ("text/html", NEXT),
        ] {
            let mut examination = examine(&response(media_type, body), &rules);
            examination.forget_the_findings();
            let payloads = match examination {
                ResponseExamination::Json { found, .. } => vec![found],
                ResponseExamination::Framework(examined) => examined.payloads,
                ResponseExamination::Html(Examination::Recognized { mut read, .. }) => {
                    read.remove(0).payloads
                }
                ResponseExamination::Html(_)
                | ResponseExamination::NotRead(_)
                | ResponseExamination::NotExamined(_)
                | ResponseExamination::Nothing => panic!("não foi examinada: {body}"),
            };
            let kept: Vec<_> = payloads.iter().flatten().map(Vec::capacity).collect();
            assert_eq!(kept, [0], "{body}");
        }
    }

    #[test]
    fn a_json_is_of_inertia_only_with_the_shape_of_its_page_object() {
        for (body, expected) in [
            (
                r#"{"component":"Conta","props":{"password":"a1"},"url":"/conta","version":"1","deferredProps":{"password":["pedidos"]}}"#,
                "inertia, password=props.password, falta pedidos",
            ),
            (
                r#"{"component":"Conta","props":[],"url":"/conta","version":null}"#,
                "inertia, limpo",
            ),
            (
                r#"{"component":"Conta","props":{"error":{"password":"Obrigatória"},"flash":{"password":"a"}},"url":"/"}"#,
                "inertia, password=props.flash.password",
            ),
            (
                r#"{"component":"Conta","props":{"password":"a1"}}"#,
                "json, password=props.password",
            ),
            (
                r#"{"component":1,"props":{"password":"a1"},"url":"/"}"#,
                "json, password=props.password",
            ),
            (
                r#"{"component":"Conta","props":"a","url":"/","password":"a1"}"#,
                "json, password=password",
            ),
            (
                r#"[{"component":"Conta","props":{"password":"a1"},"url":"/"}]"#,
                "json, password=[0].props.password",
            ),
        ] {
            for media_type in ["application/json", "text/html"] {
                assert_eq!(describe_body(media_type, body), expected, "{body}");
            }
        }
    }

    #[test]
    fn the_payload_file_of_nuxt_gives_what_the_list_in_its_page_gives() {
        let rules = Rules::of_the_project().unwrap();
        for html in [
            include_str!("../../../testdata/nuxt/nuxt-3-leaky.html"),
            include_str!("../../../testdata/nuxt/nuxt-4-leaky.html"),
            include_str!("../../../testdata/nuxt/nuxt-4-server-component-leaky.html"),
        ] {
            let list = text_with_the_data(html, "data-nuxt-data");
            let answer = at(PAYLOAD_OF_NUXT, &list);
            let ResponseExamination::Framework(read) = examine(&answer, &rules) else {
                panic!("o arquivo do Nuxt não foi reconhecido");
            };
            let mut in_the_page = examine_the_page(html, &rules).payloads;
            for found in in_the_page.iter_mut().flatten() {
                found.retain(|found| !found.path.as_deref().unwrap().starts_with("config."));
            }
            assert_ne!(in_the_page[0].as_ref().unwrap().as_slice(), []);
            assert_eq!(read.payloads, in_the_page);
            assert_eq!(read.framework.id(), "nuxt");
        }
    }

    #[test]
    fn a_file_written_by_the_devalue_that_nuxt_uses_is_read_with_its_paths() {
        for (body, expected) in [
            (
                r#"[{"data":1,"prerenderedAt":10,"buildId":11},["ShallowReactive",2],{"cliente":3},{"id":4,"name":5,"email":6,"document":7,"password":8,"avatar":9},7,"Ana Exemplo","ana@loja.exemplo","529.982.247-25","inventada-1","\u002Fimg\u002Fana.png",1798667165000,"0b6c1d2e-1111-4222-8333-444455556666"]"#,
                "cpf-value=data.cliente.document email-value=data.cliente.email password=data.cliente.password",
            ),
            (
                r#"[{"data":1,"prerenderedAt":-1,"buildId":19},["ShallowReactive",2],{"pedidos":3},{"papeis":4,"porCpf":7,"criadoEm":11,"cupom":-1,"nulo":12,"total":13,"dono":15},["Set",5,6],"cliente","ana@loja.exemplo",["Map",8,9],"529.982.247-25",{"password":10},"inventada-1",["Date","2026-12-30T12:00:00.000Z"],null,["EmptyRef",14],"0",["Ref",16],["Reactive",17],{"apiToken":18},"token-inventado-123","0b6c1d2e-1111-4222-8333-444455556666"]"#,
                r#"access-token=data.pedidos.dono.apiToken email-value=data.pedidos.papeis cpf-value=data.pedidos.porCpf["…0"] password=data.pedidos.porCpf["…0"].password"#,
            ),
            (
                r#"[{"data":1,"prerenderedAt":-1,"buildId":3},["ShallowReactive",2],{},"0b6c1d2e-1111-4222-8333-444455556666"]"#,
                "limpo",
            ),
        ] {
            let answer = at(PAYLOAD_OF_NUXT, body);
            assert_eq!(describe(&answer), format!("nuxt, {expected}"));
        }
    }

    #[test]
    fn a_list_at_the_address_of_nuxt_is_never_read_as_a_plain_json() {
        let list = r#"[{"data":1,"prerenderedAt":5},{"conta":2},{"password":3,"token":4},"inventada-1","t1",1767052800000]"#;
        let in_the_list = "nuxt, password=data.conta.password token=data.conta.token";
        for (path, body, expected) in [
            (PAYLOAD_OF_NUXT, list, in_the_list),
            ("/_payload.json", list, in_the_list),
            ("/_payload.json#a", list, in_the_list),
            ("/conta/_payload.5f3a9C.json", list, in_the_list),
            ("/_payload.json", r#"[{"data":-1}]"#, "nuxt, limpo"),
            ("/_payload.json", "[]", "nuxt, UnexpectedShape"),
            ("/_payload.json", r#"["a"]"#, "nuxt, UnexpectedShape"),
            ("/_payload.json", r#"[{"data":9}]"#, "nuxt, UnexpectedShape"),
            ("/_payload.json", r#"[{"data":1}"#, "json, CutShort"),
            (
                "/_payload.json",
                r#"{"error":true,"statusCode":500,"data":{"password":"a1"}}"#,
                "json, password=data.password",
            ),
            (
                "/_payload.a/b.json",
                r#"[{"password":2}]"#,
                "json, password=[0].password",
            ),
            (
                "/_payloads.json",
                r#"[{"password":2}]"#,
                "json, password=[0].password",
            ),
            (
                "/_payload.pedido-7.json",
                r#"[{"password":2}]"#,
                "json, password=[0].password",
            ),
            (
                "/a_payload.json",
                r#"[{"password":2}]"#,
                "json, password=[0].password",
            ),
            (
                "/a?b=/_payload.json",
                r#"[{"password":2}]"#,
                "json, password=[0].password",
            ),
        ] {
            assert_eq!(describe(&at(path, body)), expected, "{path} {body}");
        }
    }

    #[test]
    fn a_file_of_translations_is_text_of_the_screen() {
        let texts = r#"{"login":{"password":"Senha","token":["Código","Cole o código"]},"email":"ana@loja.exemplo"}"#;
        let as_data = "json, email-value=email password=login.password token=login.token";
        for path in [
            "/locales/pt-BR/common.json",
            "/locale/pt.json",
            "/assets/i18n/pt.json?v=2",
            "/_i18n/a1B2/pt/messages.json",
            "/l10n/pt",
            "/lang/pt.json",
            "/lang/pt/conta.json?v=2",
            "/ana@loja.exemplo/locales/pt.json",
            "/locales;v=2/pt.json",
            "/lang/pt.json;v=2",
            "/api/translations/pt",
            "/translation.json",
        ] {
            assert_eq!(describe(&at(path, texts)), "json, limpo", "{path}");
        }
        for path in [
            "/v1/clientes",
            "/v1/clientes?include=translations",
            "/v1/clientes#/locales/",
            "/v1/slang",
            "/usuarios/ana@locale.exemplo",
            "/usuarios/ana%40acme-translations.exemplo",
            "/usuarios/Ana%20Locale",
            "/usuarios/7;locale=pt_BR",
            "/usuarios/lang",
            "/usuarios/lang.json",
            "/usuarios/lang/perfil",
            "/usuarios/lang/perfil;tipo=.json",
            "/clientes.json/lang/perfil",
            "/usuarios/lang.silva",
            "/usuarios/ana-lang",
            "/usuarios/ana-lang.json",
            "/usuarios/ana_lang/perfil.json",
        ] {
            assert_eq!(describe(&at(path, texts)), as_data, "{path}");
        }
        let in_the_host = Response {
            url: Some("https://i18n.loja.exemplo/v1/clientes".to_owned()),
            ..at("", texts)
        };
        assert_eq!(describe(&in_the_host), as_data);
    }

    #[test]
    fn a_name_that_is_data_is_silent_in_a_translation_and_not_in_a_refused_form() {
        let body = r#"{"ana@loja.exemplo":"Ana"}"#;
        assert_eq!(describe(&at("/locales/7", body)), "json, limpo");
        let refused = Response {
            status: Some(422),
            ..at("/clientes", body)
        };
        assert_eq!(describe(&refused), r#"json, email-value=["…0"]"#);
    }

    #[test]
    fn a_leak_at_the_address_of_translations_is_still_found() {
        for (body, expected) in [
            (r#"{"password":"inventada-1"}"#, "password=password"),
            (r#"{"password":"flamengo","id":7}"#, "password=password"),
            (
                r#"{"password":"flamengo","notas":[7]}"#,
                "password=password",
            ),
            (
                r#"{"password":"flamengo","nome":null}"#,
                "password=password",
            ),
            (
                r#"{"password":"flamengo","ativo":true}"#,
                "password=password",
            ),
            (
                r#"{"a":{"b":[{"password":"flamengo"}]}}"#,
                "password=a.b[0].password",
            ),
            (r#"[{"password":"flamengo"}]"#, "password=[0].password"),
            (r#""ana@loja.exemplo""#, "email-value="),
            (r#"["ana@loja.exemplo"]"#, "email-value="),
        ] {
            let found = describe(&at("/locales/7", body));
            assert_eq!(found, format!("json, {expected}"), "{body}");
        }
    }

    #[test]
    fn the_messages_of_a_refused_form_are_text_of_the_screen() {
        let of = |status, body| {
            describe(&Response {
                status: Some(status),
                ..response("application/json", body)
            })
        };
        for (body, on_the_screen, as_data) in [
            (
                r#"{"password":["Este campo é obrigatório."],"token":"Obrigatório"}"#,
                "limpo",
                "password=password token=token",
            ),
            (
                r#"{"password":["Senha inválida"],"email":["ana@loja.exemplo"]}"#,
                "limpo",
                "email-value=email password=password",
            ),
            (
                r#"{"password":["パスワードは8文字以上にしてください。"],"token":"无效8"}"#,
                "limpo",
                "password=password token=token",
            ),
            (
                r#"{"password":"inventada-1"}"#,
                "password=password",
                "password=password",
            ),
            (
                r#"{"document":["529.982.247-25"]}"#,
                "cpf-value=document",
                "cpf-value=document",
            ),
            (
                r#"{"conta":{"password":"flamengo"}}"#,
                "password=conta.password",
                "password=conta.password",
            ),
            (
                r#"{"conta":[{"password":"flamengo"}]}"#,
                "password=conta[0].password",
                "password=conta[0].password",
            ),
            (
                r#"{"conta":{"password":["Obrigatório"],"email":["ana@loja.exemplo"]}}"#,
                "limpo",
                "email-value=conta.email password=conta.password",
            ),
            (
                r#"[{},{"password":["Obrigatório"]}]"#,
                "limpo",
                "password=[1].password",
            ),
            (
                r#"{"conta":{"password":["inventada-1"]}}"#,
                "password=conta.password",
                "password=conta.password",
            ),
            (
                r#"{"conta":{"password":["flamengo",null]}}"#,
                "password=conta.password",
                "password=conta.password",
            ),
            (
                r#"{"conta":{"password":[["flamengo"]]}}"#,
                "password=conta.password",
                "password=conta.password",
            ),
            (r#"["ana@loja.exemplo"]"#, "email-value=", "email-value="),
            (
                r#"[{"password":"flamengo"}]"#,
                "password=[0].password",
                "password=[0].password",
            ),
            (
                r#"{"ana@loja.exemplo":["Já existe"]}"#,
                r#"email-value=["…0"]"#,
                r#"email-value=["…0"]"#,
            ),
            (r#""ana@loja.exemplo""#, "email-value=", "email-value="),
        ] {
            for status in [400, 422] {
                assert_eq!(of(status, body), format!("json, {on_the_screen}"), "{body}");
            }
            for status in [200, 401, 403, 409, 500] {
                assert_eq!(of(status, body), format!("json, {as_data}"), "{body}");
            }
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
