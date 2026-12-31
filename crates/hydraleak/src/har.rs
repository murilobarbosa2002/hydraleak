use std::fmt;
use std::io::{self, BufReader, Read};
use std::marker::PhantomData;
use std::ops::ControlFlow;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::Deserialize;
use serde::de::{DeserializeSeed, Deserializer, Error, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde_json::error::Category;

use crate::examination::LARGEST_PAGE_IN_MEBIBYTES;

pub const LARGEST_FILE_IN_MEBIBYTES: u64 = 512;
const LARGEST_FILE: u64 = LARGEST_FILE_IN_MEBIBYTES * 1024 * 1024;
const MOST_BYTES_BEFORE_THE_FIRST_FIELD: usize = 1024;
const FIRST_FIELD: &[u8] = b"\"log\"";
const LARGEST_BODY: usize = LARGEST_PAGE_IN_MEBIBYTES * 1024 * 1024;
const LARGEST_BODY_IN_BASE64: usize = LARGEST_BODY.div_ceil(3) * 4;
const LARGEST_LABEL: usize = 2 * 1024 * 1024;
const BYTES_IN_A_BLOCK: usize = 64 * 1024;
const MARK_OF_UTF_8: &[u8] = b"\xef\xbb\xbf";
const MARKS_OF_UTF_16: [&[u8]; 2] = [b"\xff\xfe", b"\xfe\xff"];
const BASE64: &str = "base64";
const SIGNS_IN_BASE64: &[u8] = b"+/=\r\n";
const CONTENT_LENGTH: &str = "content-length";
const EVENT_STREAM: &str = "text/event-stream";
const STARTS_OF_A_WEB_SOCKET: [&str; 2] = ["ws://", "wss://"];
const WEB_SOCKET: &str = "websocket";

#[derive(Default, PartialEq, Eq)]
pub struct Response {
    pub position: usize,
    pub method: Option<String>,
    pub url: Option<String>,
    pub status: Option<i64>,
    pub media_type: Option<String>,
    pub size: Option<i64>,
    pub content_length: Option<u64>,
    pub error: Option<String>,
    pub resource_type: Option<String>,
    pub origin: Origin,
    pub messages: Option<Messages>,
    pub body: Body,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Origin {
    #[default]
    NotMarked,
    ServiceWorker,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Messages {
    WebSocket,
    EventSource,
}

#[derive(Default, PartialEq, Eq)]
pub enum Body {
    #[default]
    Absent,
    TooLarge,
    InvalidBase64,
    Read(Vec<u8>),
}

impl Response {
    pub(crate) fn path(&self) -> &str {
        let (_, path) = self.site_and_path();
        path
    }

    pub(crate) fn site(&self) -> Option<&str> {
        let (site, _) = self.site_and_path();
        site
    }

    fn site_and_path(&self) -> (Option<&str>, &str) {
        let url = self.url.as_deref().unwrap_or_default();
        let url = url.split(['?', '#']).next().unwrap_or_default();
        let Some((scheme, from_the_host)) = url.split_once("://") else {
            return (None, url);
        };
        let host = from_the_host.split('/').next().unwrap_or_default();
        let (site, path) = url.split_at(scheme.len() + "://".len() + host.len());
        (Some(site), path)
    }
}

impl Body {
    #[must_use]
    pub fn came(&self) -> bool {
        match self {
            Self::Read(body) => !body.is_empty(),
            Self::TooLarge | Self::InvalidBase64 => true,
            Self::Absent => false,
        }
    }

    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        match self {
            Self::Read(body) => body,
            Self::Absent | Self::TooLarge | Self::InvalidBase64 => &[],
        }
    }
}

impl fmt::Debug for Response {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Response")
            .field("position", &self.position)
            .field("status", &self.status)
            .field("size", &self.size)
            .field("content_length", &self.content_length)
            .field("origin", &self.origin)
            .field("messages", &self.messages)
            .field("body", &self.body)
            .finish_non_exhaustive()
    }
}

impl fmt::Debug for Body {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Absent => formatter.write_str("Absent"),
            Self::TooLarge => formatter.write_str("TooLarge"),
            Self::InvalidBase64 => formatter.write_str("InvalidBase64"),
            Self::Read(body) => write!(formatter, "Read({} bytes)", body.len()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    Whole,
    Cut,
    TooLarge,
    Empty,
    InUtf16,
    InvalidJson,
    UnexpectedShape,
    NotAHar,
    Stopped,
}

#[must_use]
pub fn starts_as_a_har(file: &[u8]) -> bool {
    let text = MARKS_OF_UTF_16
        .into_iter()
        .chain([MARK_OF_UTF_8])
        .find_map(|mark| file.strip_prefix(mark))
        .unwrap_or(file);
    let letters = text.iter().copied().filter(|byte| *byte != 0);
    let start: Vec<_> = letters.take(MOST_BYTES_BEFORE_THE_FIRST_FIELD).collect();
    start
        .trim_ascii_start()
        .strip_prefix(b"{")
        .is_some_and(|fields| fields.trim_ascii_start().starts_with(FIRST_FIELD))
}

pub fn read_har(
    source: impl Read,
    see: impl FnMut(Response) -> ControlFlow<()>,
) -> io::Result<End> {
    read_up_to(LARGEST_FILE, source, see)
}

fn read_up_to(
    largest: u64,
    mut source: impl Read,
    see: impl FnMut(Response) -> ControlFlow<()>,
) -> io::Result<End> {
    let mut start = Vec::new();
    source
        .by_ref()
        .take(MARK_OF_UTF_8.len() as u64)
        .read_to_end(&mut start)?;
    if MARKS_OF_UTF_16.iter().any(|mark| start.starts_with(mark)) {
        return Ok(End::InUtf16);
    }
    if start == MARK_OF_UTF_8 {
        start.clear();
    }
    let mut source = Limited {
        source: start.as_slice().chain(source),
        left: largest,
        content: Content::Blank,
        stop: None,
    };
    let mut list = List::Missing;
    let blocks = BufReader::with_capacity(BYTES_IN_A_BLOCK, &mut source);
    let mut json = serde_json::Deserializer::from_reader(blocks);
    let entries = Entries {
        see,
        list: &mut list,
    };
    let read = FieldOf("log", FieldOf("entries", entries))
        .deserialize(&mut json)
        .and_then(|()| json.end());
    match read.map_err(|error| (error.classify(), error)) {
        Ok(()) if source.stop == Some(Stop::Limit) => Ok(End::TooLarge),
        Ok(()) if list == List::Found => Ok(End::Whole),
        Ok(()) => Ok(End::NotAHar),
        Err((Category::Io, error)) => Err(error.into()),
        Err((Category::Data, _)) => Ok(match list {
            List::Missing => End::NotAHar,
            List::Found => End::UnexpectedShape,
            List::Abandoned => End::Stopped,
        }),
        Err((Category::Syntax | Category::Eof, _)) => Ok(match source.stop {
            Some(Stop::Limit) => End::TooLarge,
            _ if source.content == Content::Other => End::NotAHar,
            None => End::InvalidJson,
            Some(Stop::EndOfTheFile) if source.content == Content::Blank => End::Empty,
            Some(Stop::EndOfTheFile) => End::Cut,
        }),
    }
}

struct Limited<R> {
    source: R,
    left: u64,
    content: Content,
    stop: Option<Stop>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Content {
    Blank,
    Object,
    Other,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stop {
    EndOfTheFile,
    Limit,
}

impl<R: Read> Read for Limited<R> {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        if self.stop.is_some() {
            return Ok(0);
        }
        if self.left == 0 {
            let has_more = self.source.read(&mut [0])? > 0;
            self.stop = Some(if has_more {
                Stop::Limit
            } else {
                Stop::EndOfTheFile
            });
            return Ok(0);
        }
        let read = self.source.by_ref().take(self.left).read(into)?;
        if read == 0 {
            self.stop = Some(Stop::EndOfTheFile);
        }
        if self.content == Content::Blank {
            self.content = match into[..read].trim_ascii_start() {
                [] => Content::Blank,
                [b'{', ..] => Content::Object,
                [_, ..] => Content::Other,
            };
        }
        self.left -= read as u64;
        Ok(read)
    }
}

struct FieldOf<S>(&'static str, S);

impl<'de, S: DeserializeSeed<'de>> DeserializeSeed<'de> for FieldOf<S> {
    type Value = ();

    fn deserialize<D: Deserializer<'de>>(self, json: D) -> Result<(), D::Error> {
        json.deserialize_map(self)
    }
}

impl<'de, S: DeserializeSeed<'de>> Visitor<'de> for FieldOf<S> {
    type Value = ();

    fn expecting(&self, into: &mut fmt::Formatter) -> fmt::Result {
        write!(into, "um objeto com o campo {}", self.0)
    }

    fn visit_map<M: MapAccess<'de>>(self, mut fields: M) -> Result<(), M::Error> {
        let mut inside = Some(self.1);
        while let Some(is_the_field) = fields.next_key_seed(Is(self.0))? {
            if is_the_field {
                let inside = inside.take();
                let inside = inside.ok_or_else(|| M::Error::duplicate_field(self.0))?;
                fields.next_value_seed(inside)?;
            } else {
                fields.next_value::<IgnoredAny>()?;
            }
        }
        Ok(())
    }
}

struct Is(&'static str);

impl<'de> DeserializeSeed<'de> for Is {
    type Value = bool;

    fn deserialize<D: Deserializer<'de>>(self, json: D) -> Result<bool, D::Error> {
        json.deserialize_bytes(self)
    }
}

impl Visitor<'_> for Is {
    type Value = bool;

    fn expecting(&self, into: &mut fmt::Formatter) -> fmt::Result {
        into.write_str("o nome de um campo")
    }

    fn visit_bytes<E: Error>(self, name: &[u8]) -> Result<bool, E> {
        Ok(name == self.0.as_bytes())
    }
}

struct Entries<'l, S> {
    see: S,
    list: &'l mut List,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum List {
    Missing,
    Found,
    Abandoned,
}

impl<'de, S: FnMut(Response) -> ControlFlow<()>> DeserializeSeed<'de> for Entries<'_, S> {
    type Value = ();

    fn deserialize<D: Deserializer<'de>>(self, json: D) -> Result<(), D::Error> {
        json.deserialize_seq(self)
    }
}

impl<'de, S: FnMut(Response) -> ControlFlow<()>> Visitor<'de> for Entries<'_, S> {
    type Value = ();

    fn expecting(&self, into: &mut fmt::Formatter) -> fmt::Result {
        into.write_str("a lista de respostas")
    }

    fn visit_seq<A: SeqAccess<'de>>(mut self, mut entries: A) -> Result<(), A::Error> {
        *self.list = List::Found;
        let mut position = 0;
        while let Some(entry) = entries.next_element::<Option<Entry>>()? {
            position += 1;
            let response = entry.unwrap_or_default().into_response(position);
            if (self.see)(response).is_break() {
                *self.list = List::Abandoned;
                return Err(A::Error::custom("quem lia parou"));
            }
        }
        Ok(())
    }
}

#[derive(Default, Deserialize)]
struct Entry {
    request: Option<Request>,
    response: Option<Answer>,
    #[serde(rename = "_resourceType")]
    resource_type: Option<Label>,
    #[serde(rename = "_webSocketMessages")]
    web_socket_messages: Option<IgnoredAny>,
    #[serde(rename = "_eventSourceMessages")]
    event_source_messages: Option<IgnoredAny>,
}

#[derive(Default, Deserialize)]
struct Request {
    method: Option<Label>,
    url: Option<Label>,
}

#[derive(Default, Deserialize)]
struct Answer {
    status: Option<i64>,
    #[serde(rename = "headers")]
    length: Option<LengthInTheHeaders>,
    content: Option<BodyInTheFile>,
    #[serde(rename = "_error")]
    error: Option<Label>,
    #[serde(rename = "_fetchedViaServiceWorker")]
    fetched_via_service_worker: Option<bool>,
}

#[derive(Default, Deserialize)]
struct BodyInTheFile {
    size: Option<i64>,
    #[serde(rename = "mimeType")]
    media_type: Option<Label>,
    text: Option<TextOfTheBody>,
    encoding: Option<Label>,
}

impl Entry {
    fn into_response(self, position: usize) -> Response {
        let request = self.request.unwrap_or_default();
        let answer = self.response.unwrap_or_default();
        let content = answer.content.unwrap_or_default();
        let url = request.url.and_then(Label::into_text);
        let media_type = content.media_type.and_then(Label::into_text);
        let encoding = content.encoding.and_then(Label::into_text);
        let resource_type = self.resource_type.and_then(Label::into_text);
        let is_a_web_socket = self.web_socket_messages.is_some()
            || resource_type.as_deref() == Some(WEB_SOCKET)
            || STARTS_OF_A_WEB_SOCKET
                .iter()
                .any(|start| starts_with(url.as_deref(), start));
        let is_an_event_source = self.event_source_messages.is_some()
            || starts_with(media_type.as_deref(), EVENT_STREAM);
        Response {
            position,
            method: request.method.and_then(Label::into_text),
            url,
            status: answer.status,
            media_type,
            size: content.size,
            content_length: answer.length.and_then(LengthInTheHeaders::into_number),
            error: answer.error.and_then(Label::into_text),
            resource_type,
            origin: match answer.fetched_via_service_worker {
                Some(true) => Origin::ServiceWorker,
                Some(false) | None => Origin::NotMarked,
            },
            messages: if is_a_web_socket {
                Some(Messages::WebSocket)
            } else {
                is_an_event_source.then_some(Messages::EventSource)
            },
            body: content
                .text
                .map_or(Body::Absent, |text| text.into_body(encoding.as_deref())),
        }
    }
}

fn starts_with(text: Option<&str>, start: &str) -> bool {
    text.and_then(|text| text.get(..start.len()))
        .is_some_and(|text| text.eq_ignore_ascii_case(start))
}

struct AsBytes<T>(PhantomData<T>);

impl<T: for<'t> From<&'t [u8]>> Visitor<'_> for AsBytes<T> {
    type Value = T;

    fn expecting(&self, into: &mut fmt::Formatter) -> fmt::Result {
        into.write_str("um texto")
    }

    fn visit_bytes<E: Error>(self, text: &[u8]) -> Result<T, E> {
        Ok(T::from(text))
    }
}

enum Label {
    Read(String),
    TooLarge,
}

impl From<&[u8]> for Label {
    fn from(text: &[u8]) -> Self {
        if text.len() > LARGEST_LABEL {
            Self::TooLarge
        } else {
            Self::Read(String::from_utf8_lossy(text).into_owned())
        }
    }
}

impl Label {
    fn into_text(self) -> Option<String> {
        match self {
            Self::Read(text) => Some(text),
            Self::TooLarge => None,
        }
    }
}

impl<'de> Deserialize<'de> for Label {
    fn deserialize<D: Deserializer<'de>>(json: D) -> Result<Self, D::Error> {
        json.deserialize_bytes(AsBytes(PhantomData))
    }
}

enum TextOfTheBody {
    Read(Vec<u8>),
    TooLarge,
}

impl From<&[u8]> for TextOfTheBody {
    fn from(text: &[u8]) -> Self {
        if text.len() > LARGEST_BODY_IN_BASE64 {
            Self::TooLarge
        } else {
            Self::Read(text.to_vec())
        }
    }
}

impl TextOfTheBody {
    fn into_body(self, encoding: Option<&str>) -> Body {
        let Self::Read(text) = self else {
            return Body::TooLarge;
        };
        let is_encoded = encoding.is_some_and(|encoding| encoding.eq_ignore_ascii_case(BASE64))
            && text
                .iter()
                .all(|byte| byte.is_ascii_alphanumeric() || SIGNS_IN_BASE64.contains(byte));
        let body = if is_encoded {
            STANDARD.decode(&text).ok()
        } else {
            Some(text)
        };
        match body {
            None => Body::InvalidBase64,
            Some(body) if body.len() > LARGEST_BODY => Body::TooLarge,
            Some(body) => Body::Read(body),
        }
    }
}

impl<'de> Deserialize<'de> for TextOfTheBody {
    fn deserialize<D: Deserializer<'de>>(json: D) -> Result<Self, D::Error> {
        json.deserialize_bytes(AsBytes(PhantomData))
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LengthInTheHeaders {
    Missing,
    Is(u64),
    Unclear,
}

impl LengthInTheHeaders {
    fn read(value: Label) -> Self {
        value
            .into_text()
            .filter(|digits| digits.bytes().all(|digit| digit.is_ascii_digit()))
            .and_then(|digits| digits.parse().ok())
            .map_or(Self::Unclear, Self::Is)
    }

    fn and(self, other: Self) -> Self {
        match (self, other) {
            (Self::Missing, length) | (length, Self::Missing) => length,
            (length, other) if length == other => length,
            (Self::Is(_) | Self::Unclear, Self::Is(_) | Self::Unclear) => Self::Unclear,
        }
    }

    fn into_number(self) -> Option<u64> {
        match self {
            Self::Is(length) => Some(length),
            Self::Missing | Self::Unclear => None,
        }
    }
}

impl<'de> Deserialize<'de> for LengthInTheHeaders {
    fn deserialize<D: Deserializer<'de>>(json: D) -> Result<Self, D::Error> {
        json.deserialize_seq(EachHeader)
    }
}

struct EachHeader;

impl<'de> Visitor<'de> for EachHeader {
    type Value = LengthInTheHeaders;

    fn expecting(&self, into: &mut fmt::Formatter) -> fmt::Result {
        into.write_str("a lista de cabeçalhos")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut headers: A) -> Result<Self::Value, A::Error> {
        let mut length = LengthInTheHeaders::Missing;
        while let Some(LengthInAHeader(another)) = headers.next_element()? {
            length = length.and(another);
        }
        Ok(length)
    }
}

struct LengthInAHeader(LengthInTheHeaders);

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum FieldOfAHeader {
    Name,
    Value,
    #[serde(other)]
    Other,
}

impl<'de> Deserialize<'de> for LengthInAHeader {
    fn deserialize<D: Deserializer<'de>>(json: D) -> Result<Self, D::Error> {
        json.deserialize_map(OneHeader)
    }
}

struct OneHeader;

impl<'de> Visitor<'de> for OneHeader {
    type Value = LengthInAHeader;

    fn expecting(&self, into: &mut fmt::Formatter) -> fmt::Result {
        into.write_str("um cabeçalho")
    }

    fn visit_map<M: MapAccess<'de>>(self, mut fields: M) -> Result<Self::Value, M::Error> {
        let mut is_the_length = false;
        let mut length = LengthInTheHeaders::Missing;
        while let Some(field) = fields.next_key()? {
            match field {
                FieldOfAHeader::Name => {
                    let name = fields.next_value::<Option<Label>>()?;
                    is_the_length = name
                        .and_then(Label::into_text)
                        .is_some_and(|name| name.eq_ignore_ascii_case(CONTENT_LENGTH));
                }
                FieldOfAHeader::Value if is_the_length => {
                    if let Some(value) = fields.next_value()? {
                        length = LengthInTheHeaders::read(value);
                    }
                }
                FieldOfAHeader::Value | FieldOfAHeader::Other => {
                    fields.next_value::<IgnoredAny>()?;
                }
            }
        }
        Ok(LengthInAHeader(length))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OK: &str = r#"{"size":2,"mimeType":"application/json","text":"{}"}"#;

    struct InBlocks<'a>(&'a [u8], usize);

    impl Read for InBlocks<'_> {
        fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
            let most = self.1.min(into.len());
            self.0.read(&mut into[..most])
        }
    }

    fn read_with(largest: u64, file: &[u8]) -> (End, Vec<Response>) {
        let mut seen = Vec::new();
        let end = read_up_to(largest, file, |response| {
            seen.push(response);
            ControlFlow::Continue(())
        })
        .unwrap();
        (end, seen)
    }

    fn read(file: impl AsRef<[u8]>) -> (End, Vec<Response>) {
        read_with(LARGEST_FILE, file.as_ref())
    }

    fn har(entries: &[&str]) -> String {
        format!(
            r#"{{"log":{{"version":"1.2","creator":{{"name":"teste"}},"pages":[],"entries":[{}]}}}}"#,
            entries.join(",")
        )
    }

    fn entry(url: &str, content: &str) -> String {
        format!(
            r#"{{"_initiator":{{"type":"script","stack":{{"a":[1,2]}}}},"_resourceType":"fetch",
            "request":{{"method":"GET","url":"{url}","headers":[{{"name":"Cookie","value":"x"}}]}},
            "response":{{"status":200,"statusText":"","headers":[],"content":{content},"redirectURL":"","_error":null}},
            "time":-1.5e3}}"#
        )
    }

    fn body(text: impl AsRef<[u8]>) -> Body {
        Body::Read(text.as_ref().to_vec())
    }

    #[track_caller]
    fn between_two(middle: &str) -> Response {
        let (end, mut seen) = read(har(&[&entry("a", OK), middle, &entry("c", OK)]));
        assert_eq!((end, seen.len()), (End::Whole, 3));
        assert_eq!(seen[0].body, body("{}"));
        assert_eq!(seen[2].body, body("{}"));
        seen.remove(1)
    }

    #[track_caller]
    fn with_content(content: &str) -> Response {
        between_two(&entry("b", content))
    }

    #[test]
    fn who_reads_can_stop_and_the_rest_of_the_file_is_not_read() {
        let file = har(&[&entry("a", OK), &entry("b", OK), &entry("c", OK)]);
        let mut seen = 0;
        let end = read_har(&file.as_bytes()[..file.len() - 9], |_| {
            seen += 1;
            if seen == 2 {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        });
        assert_eq!((end.unwrap(), seen), (End::Stopped, 2));
    }

    #[test]
    fn a_file_is_known_as_a_har_by_its_first_field() {
        for file in [
            har(&[]).as_bytes(),
            b"{\"log\"",
            b"\xef\xbb\xbf\r\n { \n\t\"log\" : 7",
            b"\xff\xfe{\0\n\0\"\0l\0o\0g\0\"\0:\0",
            b"\xfe\xff\0{\0\"\0l\0o\0g\0\"\0:",
        ] {
            assert!(starts_as_a_har(file));
        }
        for file in [
            &b""[..],
            b"{",
            b"{\"logs\":{}}",
            b"{\"a\":1,\"log\":{}}",
            b"[{\"log\":{}}]",
            b"\"log\"",
            b"<html>{\"log\":{}}</html>",
        ] {
            assert!(!starts_as_a_har(file));
        }
    }

    #[test]
    fn a_response_comes_with_what_says_if_its_body_arrived() {
        let (end, seen) = read(har(&[
            r#"{"request":{"method":"POST","url":"https://api.loja.exemplo/a?b=1"},
                "response":{"status":201,"headers":[{"name":"content-length","value":"2"}],"_error":"net::ERR_X",
                    "_fetchedViaServiceWorker":true,"content":{"size":2,"mimeType":"application/json","text":"{}"}},
                "_resourceType":"fetch"}"#,
            r#"{"request":{"url":"b"},"response":{"content":{"size":-1,"mimeType":"x-unknown"}}}"#,
        ]));
        assert_eq!(end, End::Whole);
        assert_eq!(
            seen,
            [
                Response {
                    position: 1,
                    method: Some("POST".to_owned()),
                    url: Some("https://api.loja.exemplo/a?b=1".to_owned()),
                    status: Some(201),
                    media_type: Some("application/json".to_owned()),
                    size: Some(2),
                    content_length: Some(2),
                    error: Some("net::ERR_X".to_owned()),
                    resource_type: Some("fetch".to_owned()),
                    origin: Origin::ServiceWorker,
                    messages: None,
                    body: body("{}"),
                },
                Response {
                    position: 2,
                    url: Some("b".to_owned()),
                    size: Some(-1),
                    media_type: Some("x-unknown".to_owned()),
                    ..Response::default()
                },
            ]
        );
    }

    #[test]
    fn the_order_of_the_fields_does_not_matter() {
        let fields = [
            r#""size":4"#,
            r#""mimeType":"application/json""#,
            r#""text":"e30=""#,
            r#""encoding":"base64""#,
        ];
        for first in 0..fields.len() {
            let mut turned = fields;
            turned.rotate_left(first);
            for swapped in 1..fields.len() {
                let mut order = turned;
                order.swap(0, swapped);
                let content = order.join(",");
                for file in [
                    format!(
                        r#"{{"log":{{"entries":[{{"request":{{"url":"u"}},"response":{{"content":{{{content}}},"status":201}}}}],"version":"1.2"}}}}"#
                    ),
                    format!(
                        r#"{{"other":[1],"log":{{"version":"1.2","entries":[{{"response":{{"status":201,"content":{{{content}}}}},"request":{{"url":"u"}}}}]}},"end":{{}}}}"#
                    ),
                ] {
                    let (end, seen) = read(&file);
                    assert_eq!((end, seen.len()), (End::Whole, 1), "{file}");
                    assert_eq!(seen[0].body, body("{}"), "{file}");
                    assert_eq!(seen[0].status, Some(201));
                    assert_eq!(seen[0].url.as_deref(), Some("u"));
                    assert_eq!(seen[0].media_type.as_deref(), Some("application/json"));
                }
            }
        }
    }

    #[test]
    fn a_null_or_missing_field_does_not_stop_the_reading() {
        for middle in [
            "{}",
            r#"{"request":null,"response":null}"#,
            r#"{"request":{"method":null,"url":null},"response":{"status":null,"headers":null,"content":null,"_error":null}}"#,
            r#"{"request":{},"response":{"content":{}}}"#,
            r#"{"_webSocketMessages":null,"response":{"_fetchedViaServiceWorker":null,"content":{"size":null,"mimeType":null,"text":null,"encoding":null}}}"#,
        ] {
            let expected = Response {
                position: 2,
                ..Response::default()
            };
            assert_eq!(between_two(middle), expected, "{middle}");
        }
    }

    #[test]
    fn half_an_emoji_does_not_stop_the_reading() {
        let content = r#"{"size":9,"mimeType":"application/json","text":"{\"a\":\"\ud83d\"}"}"#;
        assert_eq!(
            with_content(content).body,
            body(b"{\"a\":\"\xed\xa0\xbd\"}")
        );
        for middle in [
            entry(r"https://a.exemplo/\ud83d", OK),
            entry("b", r#"{"mimeType":"\ud83d","text":"{}"}"#),
            entry("b", r#"{"comment":"\ud83d","text":"{}"}"#),
            entry("b", r#"{"text":"{}","encoding":"\ud83d"}"#),
            format!(r#"{{"comment":{{"\ud83d":"\ude00"}},"response":{{"content":{OK}}}}}"#),
        ] {
            assert_eq!(between_two(&middle).body, body("{}"), "{middle}");
        }
        let whole = with_content(r#"{"text":"\ud83d\ude00"}"#);
        assert_eq!(whole.body, body("😀"));
    }

    #[test]
    fn base64_is_undone_and_what_is_not_base64_stays_as_it_came() {
        for (text, expected) in [
            (STANDARD.encode(r#"{"a":"😀"}"#), r#"{"a":"😀"}"#.as_bytes()),
            (STANDARD.encode(b"\x00\xff\xfe"), b"\x00\xff\xfe"),
            ("{'cru': 1}".to_owned(), b"{'cru': 1}"),
            (String::new(), b""),
        ] {
            for encoding in ["base64", "BASE64"] {
                let content = format!(r#"{{"text":"{text}","encoding":"{encoding}"}}"#);
                assert_eq!(with_content(&content).body, body(expected), "{content}");
            }
        }
        let another = with_content(r#"{"text":"e30=","encoding":"gzip"}"#);
        assert_eq!(another.body, body("e30="));
        for broken in ["e30", "e30=e30=", r"e3\n0=", "e"] {
            let content = format!(r#"{{"text":"{broken}","encoding":"base64"}}"#);
            assert_eq!(with_content(&content).body, Body::InvalidBase64, "{broken}");
        }
    }

    #[test]
    fn a_file_cut_anywhere_gives_the_responses_that_ended_before_the_cut() {
        let entries = [
            entry("https://a.exemplo/1", OK),
            entry(
                r"https://a.exemplo/\u00e7",
                r#"{"size":2,"text":"<p>ação \ud83d\ude00</p>"}"#,
            ),
            entry(
                "https://a.exemplo/3",
                r#"{"text":"e30=","encoding":"base64"}"#,
            ),
        ];
        let whole = har(&entries.each_ref().map(String::as_str));
        let ends = entries.map(|entry| whole.find(&entry).unwrap() + entry.len());
        for block in [1, 7, 8192] {
            for cut in 1..whole.len() {
                let mut seen = 0;
                let source = InBlocks(&whole.as_bytes()[..cut], block);
                let end = read_har(source, |_| {
                    seen += 1;
                    ControlFlow::Continue(())
                })
                .unwrap();
                assert_eq!(end, End::Cut, "corte em {cut}");
                let before = ends.iter().filter(|end| **end <= cut).count();
                assert_eq!(seen, before, "corte em {cut}");
            }
        }
    }

    #[test]
    fn a_file_above_the_limit_is_read_up_to_it() {
        let whole = har(&[&entry("a", OK), &entry("b", OK), &entry("c", OK)]);
        let size = whole.len() as u64;
        for (largest, expected) in [
            (size, (End::Whole, 3)),
            (size - 1, (End::TooLarge, 3)),
            (size / 2, (End::TooLarge, 1)),
        ] {
            let (end, seen) = read_with(largest, whole.as_bytes());
            assert_eq!((end, seen.len()), expected, "{largest}");
        }
        let (end, seen) = read_with(size, format!("{whole} sobra").as_bytes());
        assert_eq!((end, seen.len()), (End::TooLarge, 3));
    }

    #[test]
    fn a_mistake_in_the_middle_stops_the_reading_and_keeps_what_came_before() {
        for (middle, expected) in [
            ("{a:1}", End::InvalidJson),
            (r#"{"a":1,}"#, End::InvalidJson),
            ("}", End::InvalidJson),
            (r#"{"a":"\x"}"#, End::InvalidJson),
            ("{\"a\":\"\n\"}", End::InvalidJson),
            ("7", End::UnexpectedShape),
            (r#"{"response":{"status":200.5}}"#, End::UnexpectedShape),
            (
                r#"{"response":{"status":200,"status":200}}"#,
                End::UnexpectedShape,
            ),
            (r#"{"request":{"url":7}}"#, End::UnexpectedShape),
            (
                r#"{"response":{"content":{"text":{}}}}"#,
                End::UnexpectedShape,
            ),
        ] {
            let (end, seen) = read(har(&[&entry("a", OK), middle, &entry("c", OK)]));
            assert_eq!((end, seen.len()), (expected, 1), "{middle}");
        }
        let (end, seen) = read(har(&[&entry("a", OK)]) + " sobra");
        assert_eq!((end, seen.len()), (End::InvalidJson, 1));
        for file in [
            r#"{"log":{"entries":[{}],"entries":[{},{}]}}"#,
            r#"{"log":{"entries":[{}]},"log":{"entries":[{},{}]}}"#,
        ] {
            let (end, seen) = read(file);
            assert_eq!((end, seen.len()), (End::UnexpectedShape, 1), "{file}");
        }
    }

    #[test]
    fn a_deep_or_huge_value_in_a_field_that_is_not_read_does_not_stop_the_reading() {
        for depth in [127, 128, 100_000] {
            let deep = format!("{}1{}", "[".repeat(depth), "]".repeat(depth));
            let middle = format!(r#"{{"_initiator":{deep},"response":{{"content":{OK}}}}}"#);
            assert_eq!(between_two(&middle).body, body("{}"), "{depth}");
        }
        for number in ["1e400", "-1e999", "123456789012345678901234567890"] {
            let middle = format!(r#"{{"time":{number},"response":{{"content":{OK}}}}}"#);
            assert_eq!(between_two(&middle).body, body("{}"), "{number}");
        }
    }

    #[test]
    fn a_file_that_is_not_a_har_says_what_it_is() {
        for (file, expected) in [
            (&b""[..], End::Empty),
            (b" \r\n\t ", End::Empty),
            (b"\xef\xbb\xbf", End::Empty),
            (b"\xff\xfe{\0}\0", End::InUtf16),
            (b"\xfe\xff\0{\0}", End::InUtf16),
            (b"{}", End::NotAHar),
            (b"[]", End::NotAHar),
            (b"null", End::NotAHar),
            (b"\"log\"", End::NotAHar),
            (b"{\"log\":{}}", End::NotAHar),
            (b"{\"log\":null}", End::NotAHar),
            (b"{\"log\":{\"entries\":null}}", End::NotAHar),
            (b"{\"log\":{\"entries\":{}}}", End::NotAHar),
            (b"{\"log\":{\"entries\":[]}}", End::Whole),
            (b"<!doctype html><html></html>", End::NotAHar),
            (b"\x89PNG\r\n", End::NotAHar),
            (b"\"abc", End::NotAHar),
            (b"nul", End::NotAHar),
            (b"{<html>", End::InvalidJson),
        ] {
            let (end, seen) = read(file);
            let shown = String::from_utf8_lossy(file);
            assert_eq!((end, seen.len()), (expected, 0), "{shown}");
        }
    }

    #[test]
    fn the_mark_of_utf_8_at_the_start_of_the_file_is_not_a_mistake() {
        let (end, seen) = read(format!("\u{feff}{}", har(&[&entry("a", OK)])));
        assert_eq!((end, seen.len()), (End::Whole, 1));
    }

    #[test]
    fn a_body_above_the_limit_does_not_hide_the_others() {
        let above = "a".repeat(50 * 1024 * 1024 + 1);
        let response = with_content(&format!(r#"{{"text":"{above}"}}"#));
        assert!(matches!(response.body, Body::TooLarge));
    }

    #[test]
    fn the_limit_of_a_body_counts_after_the_base64_is_undone() {
        let limit = 50 * 1024 * 1024;
        for (size, is_read) in [(limit, true), (limit + 1, false)] {
            let written = vec![b'a'; size];
            for (text, encoding) in [
                (STANDARD.encode(&written).into_bytes(), Some("base64")),
                (written, None),
            ] {
                match TextOfTheBody::from(text.as_slice()).into_body(encoding) {
                    Body::Read(body) => assert!(is_read && body.len() == size, "{size}"),
                    Body::TooLarge => assert!(!is_read, "{size}"),
                    Body::Absent | Body::InvalidBase64 => panic!("{size}"),
                }
            }
        }
    }

    #[test]
    fn a_text_above_what_a_body_can_have_in_base64_is_not_even_copied() {
        for (size, is_copied) in [(69_905_068, true), (69_905_069, false)] {
            let text = TextOfTheBody::from(vec![b'a'; size].as_slice());
            assert_eq!(matches!(text, TextOfTheBody::Read(_)), is_copied, "{size}");
        }
    }

    #[test]
    fn a_huge_address_or_type_is_left_out_and_the_body_stays() {
        let limit = 2 * 1024 * 1024;
        for (size, is_kept) in [(limit, true), (limit + 1, false)] {
            let long = "a".repeat(size);
            let content = format!(r#"{{"mimeType":"{long}","text":"{{}}"}}"#);
            let response = between_two(&entry(&long, &content));
            assert_eq!(response.url.is_some(), is_kept, "{size}");
            assert_eq!(response.media_type.is_some(), is_kept, "{size}");
            assert_eq!(response.body, body("{}"));
        }
    }

    #[test]
    fn only_a_clear_content_length_counts() {
        let length_in = |headers: &str| {
            let middle = format!(r#"{{"response":{{"headers":[{headers}]}}}}"#);
            between_two(&middle).content_length
        };
        let header = |name: &str, value: &str| format!(r#"{{"name":"{name}","value":"{value}"}}"#);
        let twelve = header("Content-Length", "12");
        for (headers, expected) in [
            (twelve.clone(), Some(12)),
            (header("CONTENT-LENGTH", "0"), Some(0)),
            (format!("{},{twelve}", header("Date", "7")), Some(12)),
            (format!("{twelve},{twelve}"), Some(12)),
            (format!("{twelve},{}", header("content-length", "13")), None),
            (format!("{twelve},{}", header("content-length", "x")), None),
            (header("Content-Length", "+12"), None),
            (header("Content-Length", "-1"), None),
            (header("Content-Length", ""), None),
            (header("Content-Length", "99999999999999999999"), None),
            (header("X-Content-Length", "12"), None),
            (r#"{"value":"12","name":"Content-Length"}"#.to_owned(), None),
            (String::new(), None),
        ] {
            assert_eq!(length_in(&headers), expected, "{headers}");
        }
    }

    #[test]
    fn a_conversation_is_told_apart_from_a_response_in_both_browsers() {
        for (middle, expected) in [
            (
                r#"{"_webSocketMessages":[{"data":"\ud83d"}]}"#,
                Some(Messages::WebSocket),
            ),
            (
                r#"{"_resourceType":"websocket"}"#,
                Some(Messages::WebSocket),
            ),
            (
                r#"{"request":{"url":"ws://a.exemplo"},"response":{"status":101}}"#,
                Some(Messages::WebSocket),
            ),
            (
                r#"{"request":{"url":"WSS://a.exemplo"}}"#,
                Some(Messages::WebSocket),
            ),
            (
                r#"{"_eventSourceMessages":[]}"#,
                Some(Messages::EventSource),
            ),
            (
                r#"{"response":{"content":{"mimeType":"Text/Event-Stream; charset=utf-8"}}}"#,
                Some(Messages::EventSource),
            ),
            (
                r#"{"_resourceType":"fetch","request":{"url":"https://a.exemplo/ws://"}}"#,
                None,
            ),
        ] {
            assert_eq!(between_two(middle).messages, expected, "{middle}");
        }
    }

    #[test]
    fn a_failure_of_the_source_is_not_a_cut_file() {
        struct Broken;
        impl Read for Broken {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Err(io::Error::other("disco"))
            }
        }
        let file = har(&[&entry("a", OK)]);
        for start in [0, 2, file.len() / 2] {
            let source = file.as_bytes()[..start].chain(Broken);
            let failure = read_har(source, |_| ControlFlow::Continue(())).unwrap_err();
            assert_eq!(failure.to_string(), "disco", "{start}");
        }
    }

    #[test]
    fn what_was_sent_and_the_cookies_never_leave_the_reader() {
        let secret = "marca-que-nao-sai";
        let middle = format!(
            r#"{{"request":{{"method":"POST","url":"b","cookies":[{{"name":"s","value":"{secret}"}}],
                "headers":[{{"name":"Authorization","value":"{secret}"}}],
                "queryString":[{{"name":"q","value":"{secret}"}}],"postData":{{"text":"{secret}"}}}},
                "response":{{"cookies":[{{"value":"{secret}"}}],"redirectURL":"{secret}",
                "headers":[{{"name":"Set-Cookie","value":"{secret}"}},{{"name":"Content-Length","value":"{secret}"}}],
                "content":{{"comment":"{secret}","text":"{{}}"}}}},"serverIPAddress":"{secret}"}}"#
        );
        let expected = Response {
            position: 2,
            method: Some("POST".to_owned()),
            url: Some("b".to_owned()),
            body: body("{}"),
            ..Response::default()
        };
        assert_eq!(between_two(&middle), expected);
    }

    #[test]
    fn debugging_a_response_does_not_show_what_the_file_has() {
        let content = r#"{"mimeType":"marca","text":"marca"}"#;
        let mut response = with_content(content);
        response.method = Some("marca".to_owned());
        response.url = Some("https://ana:marca@loja.exemplo/?token=marca".to_owned());
        response.error = Some("marca".to_owned());
        response.resource_type = Some("marca".to_owned());
        let shown = format!("{response:?}");
        assert!(shown.contains("position: 2"), "{shown}");
        assert!(shown.contains("5 bytes"), "{shown}");
        for leaked in ["marca", "loja", "109, 97"] {
            assert!(!shown.contains(leaked), "{shown}");
        }
    }
}
