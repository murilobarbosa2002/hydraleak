use std::borrow::Cow;
use std::str::from_utf8;

use crate::extraction::{Extraction, LeftOut, Payload, Unreadable};
use crate::findings::{Finding, FindingsKept, PageSearch, Wanted};
use crate::framework::Framework;
use crate::html_pieces::find_closing_tag;
use crate::json_in_text::ClosedTexts;
use crate::unread_framework::{UnreadFramework, find_unread_frameworks};

pub const LARGEST_PAGE_IN_MEBIBYTES: usize = 50;
const TAG_OF_THE_WHOLE_PAGE: &[u8] = b"html";

#[derive(Debug, PartialEq, Eq)]
pub enum Examination<'r> {
    Empty,
    NotText,
    LooksCut,
    UnknownFramework,
    Recognized {
        read: Vec<FrameworkInPage<'r>>,
        unread: Vec<UnreadFramework>,
        end: EndOfThePage,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndOfThePage {
    Found,
    Missing,
}

#[derive(Debug, PartialEq, Eq)]
pub struct FrameworkInPage<'r> {
    pub framework: Framework,
    pub payloads: Vec<Result<Vec<Finding<'r>>, Unreadable>>,
    pub left_out: LeftOut,
    pub closed_texts: ClosedTexts,
    pub findings_kept: FindingsKept,
}

impl FrameworkInPage<'_> {
    pub(crate) fn forget_the_findings(&mut self) {
        for found in self.payloads.iter_mut().flatten() {
            *found = Vec::new();
        }
    }
}

pub(crate) type SeePayload<'s> = &'s mut dyn FnMut(Framework, &Payload);

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Bytes {
    AllRead,
    LastLetterCut,
    SomeInvalid,
}

#[must_use]
pub fn examine_page<'r>(page: &[u8], wanted: Wanted<'r>) -> Examination<'r> {
    let (html, bytes) = decode(page);
    let search = PageSearch::new(wanted, page.len());
    examine_text(&html, bytes, search, &mut |_, _| {})
}

pub(crate) fn examine_text<'r>(
    html: &str,
    bytes: Bytes,
    mut search: PageSearch<'r>,
    see: SeePayload,
) -> Examination<'r> {
    if html.trim().is_empty() {
        return Examination::Empty;
    }
    let read: Vec<_> = Framework::ALL
        .into_iter()
        .filter_map(|framework| examine_framework(framework, html, &mut search, see))
        .collect();
    let unread = find_unread_frameworks(html);
    let end = find_the_end_of_the_page(html);
    if !read.is_empty() || !unread.is_empty() {
        return Examination::Recognized { read, unread, end };
    }
    if bytes == Bytes::SomeInvalid || html.contains('\0') {
        return Examination::NotText;
    }
    match end {
        EndOfThePage::Missing => Examination::LooksCut,
        EndOfThePage::Found if bytes == Bytes::LastLetterCut => Examination::NotText,
        EndOfThePage::Found => Examination::UnknownFramework,
    }
}

fn find_the_end_of_the_page(html: &str) -> EndOfThePage {
    match find_closing_tag(html, 0, TAG_OF_THE_WHOLE_PAGE) {
        Some(_) => EndOfThePage::Found,
        None => EndOfThePage::Missing,
    }
}

fn examine_framework<'r>(
    framework: Framework,
    html: &str,
    search: &mut PageSearch<'r>,
    see: SeePayload,
) -> Option<FrameworkInPage<'r>> {
    match framework.extract(html) {
        Extraction::AnotherFramework => None,
        Extraction::Recognized(readings) => {
            Some(examine_readings(framework, readings, search, see))
        }
    }
}

pub(crate) fn examine_readings<'r>(
    framework: Framework,
    readings: Vec<Result<Payload, Unreadable>>,
    search: &mut PageSearch<'r>,
    see: SeePayload,
) -> FrameworkInPage<'r> {
    let payloads: Vec<_> = readings
        .iter()
        .map(|reading| match reading {
            Ok(payload) => search.find_in(&payload.content, payload.data_starts_at),
            Err(reason) => Err(*reason),
        })
        .collect();
    let were_all_read = payloads.iter().all(Result::is_ok);
    let rules = search.rules();
    let mut left_out = LeftOut::default();
    for payload in readings.into_iter().flatten() {
        if were_all_read {
            see(framework, &payload);
        }
        left_out.append(payload.left_out);
    }
    FrameworkInPage {
        framework,
        payloads,
        left_out: left_out.hiding(|name| rules.take_for_data(name)),
        closed_texts: search.take_the_closed_texts(),
        findings_kept: search.take_the_findings_kept(),
    }
}

pub(crate) fn decode(page: &[u8]) -> (Cow<'_, str>, Bytes) {
    match page {
        [0xff, 0xfe, rest @ ..] => decode_utf_16(rest, u16::from_le_bytes),
        [0xfe, 0xff, rest @ ..] => decode_utf_16(rest, u16::from_be_bytes),
        [0xef, 0xbb, 0xbf, rest @ ..] => decode_utf_8(rest),
        _ => decode_utf_8(page),
    }
}

fn decode_utf_8(page: &[u8]) -> (Cow<'_, str>, Bytes) {
    match from_utf8(page) {
        Ok(html) => (Cow::Borrowed(html), Bytes::AllRead),
        Err(error) => {
            let bytes = if error.error_len().is_none() {
                Bytes::LastLetterCut
            } else {
                Bytes::SomeInvalid
            };
            (String::from_utf8_lossy(page), bytes)
        }
    }
}

fn decode_utf_16(page: &[u8], order: fn([u8; 2]) -> u16) -> (Cow<'static, str>, Bytes) {
    let pairs = page.chunks_exact(2);
    let mut bytes = if pairs.remainder().is_empty() {
        Bytes::AllRead
    } else {
        Bytes::SomeInvalid
    };
    let units = pairs.map(|pair| order([pair[0], pair[1]]));
    let html = char::decode_utf16(units)
        .map(|letter| {
            letter.unwrap_or_else(|_| {
                bytes = Bytes::SomeInvalid;
                char::REPLACEMENT_CHARACTER
            })
        })
        .collect();
    (html, bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::Rules;

    const LEAK: &str = r#"<script data-page="app" type="application/json">{"component":"A","props":{"usuário":{"password":"a1"}}}</script>"#;
    const CLEAN: &str =
        r#"<script data-page="app" type="application/json">{"component":"A","props":{}}</script>"#;
    const CUT: &str = r#"<script data-page="app" type="application/json">{"component":"A","pro"#;

    fn utf_16(text: &str, order: fn(u16) -> [u8; 2]) -> Vec<u8> {
        "\u{feff}"
            .encode_utf16()
            .chain(text.encode_utf16())
            .flat_map(order)
            .collect()
    }

    fn paths_in(page: &[u8]) -> Vec<Result<Vec<String>, Unreadable>> {
        let rules = Rules::of_the_project().unwrap();
        let Examination::Recognized { read, unread, .. } = examine_page(page, (&rules).into())
        else {
            panic!("a página não foi reconhecida");
        };
        assert_eq!(unread, []);
        assert_eq!(read.len(), 1);
        assert_eq!(read[0].framework, Framework::Inertia);
        let path_of = |finding: &Finding| finding.path.clone().unwrap();
        read[0]
            .payloads
            .iter()
            .map(|payload| {
                payload
                    .as_ref()
                    .map(|found| found.iter().map(path_of).collect())
                    .map_err(|reason| *reason)
            })
            .collect()
    }

    fn leak() -> Vec<Result<Vec<String>, Unreadable>> {
        vec![Ok(vec!["props.usuário.password".to_owned()])]
    }

    #[test]
    fn a_page_is_read_in_utf_8_or_in_the_utf_16_it_declares() {
        assert_eq!(paths_in(LEAK.as_bytes()), leak());
        assert_eq!(paths_in(format!("\u{feff}{LEAK}").as_bytes()), leak());
        assert_eq!(paths_in(&utf_16(LEAK, u16::to_le_bytes)), leak());
        assert_eq!(paths_in(&utf_16(LEAK, u16::to_be_bytes)), leak());
    }

    #[test]
    fn an_invalid_byte_outside_the_payload_does_not_hide_it() {
        let page = [b"<title>P\xe1gina</title>", LEAK.as_bytes()].concat();
        assert_eq!(paths_in(&page), leak());
        let mut page = utf_16(LEAK, u16::to_le_bytes);
        page.push(b'<');
        assert_eq!(paths_in(&page), leak());
    }

    #[test]
    fn a_small_page_does_not_give_many_long_paths() {
        let users = vec![serde_json::json!({"password": "a1"}); 500];
        let props = serde_json::json!({"k".repeat(1_000): users});
        let page = LEAK.replace(r#"{"usuário":{"password":"a1"}}"#, &props.to_string());
        let rules = Rules::of_the_project().unwrap();
        for byte_of_another_encoding in [b'a', 0xe1] {
            let page = [page.as_bytes(), &[byte_of_another_encoding; 5_000]].concat();
            let Examination::Recognized { read, .. } = examine_page(&page, (&rules).into()) else {
                panic!("a página não foi reconhecida");
            };
            let found = read[0].payloads[0].as_ref().unwrap();
            let paths = found.iter().filter_map(|found| found.path.as_ref());
            let shown: usize = paths.map(String::len).sum();
            assert_eq!(found.len(), 500);
            assert!(
                (10 * page.len()..10 * page.len() + 2_000).contains(&shown),
                "{shown} em uma página de {}",
                page.len()
            );
        }
    }

    #[test]
    fn an_empty_page_was_not_examined() {
        let rules = Rules::of_the_project().unwrap();
        for page in [
            &b""[..],
            b" \r\n\t",
            b"\xef\xbb\xbf",
            b"\xff\xfe",
            b"\xfe\xff\0 ",
        ] {
            assert_eq!(
                examine_page(page, (&rules).into()),
                Examination::Empty,
                "{page:?}"
            );
        }
    }

    #[test]
    fn a_page_without_a_framework_is_unknown_only_if_it_is_text() {
        let rules = Rules::of_the_project().unwrap();
        for page in [
            "<p>ação</p></html>".as_bytes(),
            b"<p>oi</HTML\n>",
            &utf_16("<p>ação</p></html>", u16::to_le_bytes),
        ] {
            assert_eq!(
                examine_page(page, (&rules).into()),
                Examination::UnknownFramework
            );
        }
        for page in [
            &b"\x1f\x8b\x08\0\0\0\0\0"[..],
            b"<p>a\xe7\xe3o</p>",
            b"\xff\xfe\0\xd8",
            b"\xff\xfea\0b",
            b"\0\0\0\0",
            b"<\0p\0>\0",
            b"\xff\xfe\0\0<\0\0\0",
            b"<p>a</p></html><!-- \xc3",
            b"<p>a\xe7\xe3o\xc3",
            b"<p>\0\xc3",
        ] {
            assert_eq!(
                examine_page(page, (&rules).into()),
                Examination::NotText,
                "{page:?}"
            );
        }
    }

    #[test]
    fn a_page_without_a_framework_and_without_its_end_looks_cut() {
        let rules = Rules::of_the_project().unwrap();
        for page in [
            "<p>ação</p>",
            "<html><body>",
            "<html></htm",
            "<html></html",
            "<html><html-editor>oi</html-editor>",
            "oi",
            r#"{"html":1}"#,
        ] {
            assert_eq!(
                examine_page(page.as_bytes(), (&rules).into()),
                Examination::LooksCut,
                "{page}"
            );
        }
    }

    #[test]
    fn a_page_cut_in_the_middle_of_a_letter_looks_cut() {
        let rules = Rules::of_the_project().unwrap();
        for page in ["<p>ação", "<p>10 €", "<p>oi 😀"] {
            for end in 1..=page.len() {
                assert_eq!(
                    examine_page(&page.as_bytes()[..end], (&rules).into()),
                    Examination::LooksCut,
                    "corte em {end}: {page}"
                );
            }
        }
    }

    #[test]
    fn a_page_of_the_lab_is_never_unknown_wherever_it_is_cut() {
        let rules = Rules::of_the_project().unwrap();
        for (page, mark) in [
            (
                include_str!("../../../testdata/inertia/adapter-2-safe.html"),
                "data-page",
            ),
            (
                include_str!("../../../testdata/inertia/adapter-3-safe.html"),
                "data-page",
            ),
            (
                include_str!("../../../testdata/next-pages-router/next-16-safe.html"),
                "__NEXT_DATA__",
            ),
            (
                include_str!("../../../testdata/nuxt/nuxt-3-safe.html"),
                "window.__NUXT__",
            ),
        ] {
            let mark = page.find(mark).unwrap();
            for end in 1..page.len() {
                let examined = examine_page(&page.as_bytes()[..end], (&rules).into());
                if end < mark {
                    assert_eq!(examined, Examination::LooksCut, "corte em {end}");
                } else {
                    assert_ne!(examined, Examination::UnknownFramework, "corte em {end}");
                }
            }
        }
    }

    #[test]
    fn a_page_of_the_lab_is_only_clean_when_its_end_arrives() {
        let rules = Rules::of_the_project().unwrap();
        let is_clean = |page: &[u8]| {
            matches!(
                examine_page(page, (&rules).into()),
                Examination::Recognized { read, unread, end: EndOfThePage::Found }
                    if unread.is_empty()
                        && read.iter().flat_map(|found| &found.payloads).all(Result::is_ok)
            )
        };
        for page in [
            include_str!("../../../testdata/inertia/adapter-3-safe.html"),
            include_str!("../../../testdata/livewire/livewire-3-safe.html"),
            include_str!("../../../testdata/next-pages-router/next-16-safe.html"),
            include_str!("../../../testdata/nuxt/nuxt-4-safe.html"),
        ] {
            let whole = page.find("</html>").unwrap() + "</html>".len();
            for end in 0..=page.len() {
                assert_eq!(
                    is_clean(&page.as_bytes()[..end]),
                    end >= whole,
                    "corte em {end}"
                );
            }
        }
    }

    #[test]
    fn each_payload_keeps_its_place_with_the_findings_or_the_failure() {
        let page = [CLEAN, LEAK, CUT].concat();
        assert_eq!(
            paths_in(page.as_bytes()),
            [Ok(vec![]), leak().remove(0), Err(Unreadable::CutShort)]
        );
    }

    #[test]
    fn the_names_that_every_payload_leaves_out_are_together_and_once() {
        let later = |names: &str| {
            CLEAN.replace(
                r#""props""#,
                &format!(r#""deferredProps":{{"default":{names}}},"rescuedProps":{names},"props""#),
            )
        };
        let page = [later(r#"["b","a"]"#), later(r#"["c","a"]"#), CUT.to_owned()].concat();
        let rules = Rules::of_the_project().unwrap();
        let Examination::Recognized { read, .. } = examine_page(page.as_bytes(), (&rules).into())
        else {
            panic!("a página não foi reconhecida");
        };
        assert_eq!(read[0].payloads.len(), 3);
        let left_out = &read[0].left_out;
        assert!(left_out.asked_for_later.iter().eq(["a", "b", "c"]));
        assert_eq!(left_out.failed_on_the_server, left_out.asked_for_later);
    }
}
