use crate::har::{Messages, Response};
use crate::nuxt;
use crate::unread_framework::UnreadFramework;

const SHOWN_BY_THE_PAGE: [&str; 8] = [
    "image/",
    "font/",
    "application/font",
    "application/x-font",
    "application/vnd.ms-fontobject",
    "audio/",
    "video/",
    "text/css",
];
const RESOURCES_SHOWN_BY_THE_PAGE: [&str; 4] = ["image", "font", "media", "stylesheet"];
const ERROR_OF_WHAT_IS_NOT_AN_IMAGE: &str = "net::ERR_BLOCKED_BY_ORB";
const JSON_IN_EACH_LINE: [&str; 4] = ["ndjson", "jsonl", "json-seq", "stream+json"];
const FOLDER_OF_A_STATIC_NUXT: &str = "/_nuxt/static/";
const DATA_OF_A_STATIC_NUXT: [&str; 2] = ["/payload.js", "/state.js"];
const DATA_OF_SVELTEKIT: [&str; 2] = ["/__data.json", ".html__data.json"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaType {
    Json,
    Html,
    PlainText,
    Unsaid,
    ShownByThePage,
    WithoutAReader(UnreadFormat),
    Other(Kind),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnreadFormat {
    Framework(UnreadFramework),
    LivewireUpdate,
    JsonLines,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Csv,
    Xml,
    Pdf,
    Form,
    Text,
    JavaScript,
    PieceOfHtml,
    WebSocket,
    EventSource,
    Other,
}

impl UnreadFormat {
    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Self::Framework(framework) => framework.id(),
            Self::LivewireUpdate => "livewire-update",
            Self::JsonLines => "json-lines",
        }
    }
}

impl Kind {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Csv => "CSV",
            Self::Xml => "XML",
            Self::Pdf => "PDF",
            Self::Form => "formulário",
            Self::Text => "texto",
            Self::JavaScript => "JavaScript",
            Self::PieceOfHtml => "pedaço de HTML sem framework",
            Self::WebSocket => "WebSocket",
            Self::EventSource => "EventSource",
            Self::Other => "outro tipo",
        }
    }

    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Self::Csv => "csv",
            Self::Xml => "xml",
            Self::Pdf => "pdf",
            Self::Form => "form",
            Self::Text => "text",
            Self::JavaScript => "javascript",
            Self::PieceOfHtml => "piece-of-html",
            Self::WebSocket => "websocket",
            Self::EventSource => "event-source",
            Self::Other => "other",
        }
    }
}

impl MediaType {
    #[must_use]
    pub fn of(response: &Response) -> Self {
        match response.messages {
            Some(Messages::WebSocket) => return Self::Other(Kind::WebSocket),
            Some(Messages::EventSource) => return Self::Other(Kind::EventSource),
            None => {}
        }
        let declared = response.media_type.as_deref().unwrap_or_default();
        let declared = declared.to_ascii_lowercase();
        let name = declared.split(';').next().unwrap_or_default().trim();
        if let Some(format) = find_unread_format(name, response.path()) {
            return Self::WithoutAReader(format);
        }
        if SHOWN_BY_THE_PAGE
            .iter()
            .any(|start| name.starts_with(start))
        {
            return Self::ShownByThePage;
        }
        match name {
            "text/html" | "application/xhtml+xml" => Self::Html,
            "text/plain" => Self::PlainText,
            ""
            | "*/*"
            | "x-unknown"
            | "unknown/unknown"
            | "application/unknown"
            | "application/x-unknown-content-type"
            | "application/octet-stream"
            | "binary/octet-stream" => Self::Unsaid,
            "text/csv" => Self::Other(Kind::Csv),
            "application/pdf" => Self::Other(Kind::Pdf),
            "application/x-www-form-urlencoded" | "multipart/form-data" => Self::Other(Kind::Form),
            _ if name.contains("javascript") => Self::Other(Kind::JavaScript),
            _ if name.contains("json") => Self::Json,
            _ if name.contains("xml") => Self::Other(Kind::Xml),
            _ if name.starts_with("text/") => Self::Other(Kind::Text),
            _ => Self::Other(Kind::Other),
        }
    }

    #[must_use]
    pub fn kind(self) -> Kind {
        match self {
            Self::Html => Kind::PieceOfHtml,
            Self::PlainText => Kind::Text,
            Self::Other(kind) => kind,
            Self::Json | Self::Unsaid | Self::ShownByThePage | Self::WithoutAReader(_) => {
                Kind::Other
            }
        }
    }
}

pub(crate) fn was_asked_to_be_shown(response: &Response) -> bool {
    let resource = response.resource_type.as_deref().unwrap_or_default();
    RESOURCES_SHOWN_BY_THE_PAGE.contains(&resource)
        && response.error.as_deref() != Some(ERROR_OF_WHAT_IS_NOT_AN_IMAGE)
}

fn find_unread_format(name: &str, path: &str) -> Option<UnreadFormat> {
    let framework = match name {
        "text/x-component" => UnreadFramework::NextAppRouter,
        "text/x-script" | "text/x-turbo" => UnreadFramework::RemixAndReactRouter,
        "text/sveltekit-data" => UnreadFramework::SvelteKit,
        "application/json+devalue" => UnreadFramework::Astro,
        _ if DATA_OF_SVELTEKIT.iter().any(|end| path.ends_with(end)) => UnreadFramework::SvelteKit,
        _ if nuxt::is_a_file_of_the_data(path, ".js") || is_a_static_file_of_nuxt(path) => {
            UnreadFramework::NuxtInJavaScript
        }
        _ => {
            return JSON_IN_EACH_LINE
                .iter()
                .any(|mark| name.contains(mark))
                .then_some(UnreadFormat::JsonLines);
        }
    };
    Some(UnreadFormat::Framework(framework))
}

fn is_a_static_file_of_nuxt(path: &str) -> bool {
    path.contains(FOLDER_OF_A_STATIC_NUXT)
        && DATA_OF_A_STATIC_NUXT.iter().any(|end| path.ends_with(end))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_type_that_is_not_examined_has_a_name_and_a_code() {
        for (kind, name, id) in [
            (Kind::Csv, "CSV", "csv"),
            (Kind::Xml, "XML", "xml"),
            (Kind::Pdf, "PDF", "pdf"),
            (Kind::Form, "formulário", "form"),
            (Kind::Text, "texto", "text"),
            (Kind::JavaScript, "JavaScript", "javascript"),
            (
                Kind::PieceOfHtml,
                "pedaço de HTML sem framework",
                "piece-of-html",
            ),
            (Kind::WebSocket, "WebSocket", "websocket"),
            (Kind::EventSource, "EventSource", "event-source"),
            (Kind::Other, "outro tipo", "other"),
        ] {
            assert_eq!((kind.name(), kind.id()), (name, id));
        }
    }
}
