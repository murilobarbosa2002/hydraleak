use std::collections::BTreeSet;
use std::slice;

use crate::examination::{EndOfThePage, Examination, FrameworkInPage};
use crate::extraction::{LeftOut, Unreadable};
use crate::findings::FindingsKept;
use crate::framework::Framework;
use crate::json_in_text::ClosedTexts;
use crate::media_type::{Kind, UnreadFormat};
use crate::response::{NotRead, ResponseExamination};
use crate::unread_framework::UnreadFramework;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Status {
    Read,
    InPart,
    Unread,
    UnknownFramework,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Reason<'e> {
    Empty,
    NotText,
    LooksCut,
    PayloadsNotRead(&'e FrameworkInPage<'e>),
    FrameworksNotReadYet(&'e [UnreadFramework]),
    LoadedLater(Framework, &'e BTreeSet<String>),
    FailedOnTheServer(Framework, &'e BTreeSet<String>),
    MissingEnd,
    JsonInTextNotRead(Option<Framework>, &'e ClosedTexts),
    TooManyFindings(Option<Framework>),
    JsonNotRead(Unreadable),
    BodyLost,
    BodyTooLarge,
    BodyInInvalidBase64,
    FormatNotReadYet(UnreadFormat),
}

#[derive(Debug, PartialEq, Eq)]
pub enum Verdict<'e> {
    Counted(Outcome<'e>),
    NotExamined(Kind),
    Nothing,
}

impl<'e> Verdict<'e> {
    #[must_use]
    pub fn of(examination: &'e ResponseExamination<'e>) -> Self {
        Self::Counted(match examination {
            ResponseExamination::Json {
                found: Ok(_),
                closed_texts,
                findings_kept,
            } => Outcome::of_what_is_missing(
                find_what_the_search_left(None, closed_texts, *findings_kept).collect(),
            ),
            ResponseExamination::Json {
                found: Err(reason), ..
            } => Outcome::unread(Reason::JsonNotRead(*reason)),
            ResponseExamination::Framework(examined) => {
                let read = slice::from_ref(examined);
                Outcome::of_the_recognized(read, &[], EndOfThePage::Found)
            }
            ResponseExamination::Html(examination) => Outcome::of(examination),
            ResponseExamination::NotRead(reason) => Outcome::unread(match reason {
                NotRead::LostBody => Reason::BodyLost,
                NotRead::LargeBody => Reason::BodyTooLarge,
                NotRead::InvalidBase64 => Reason::BodyInInvalidBase64,
                NotRead::Format(format) => Reason::FormatNotReadYet(*format),
            }),
            ResponseExamination::NotExamined(kind) => return Self::NotExamined(*kind),
            ResponseExamination::Nothing => return Self::Nothing,
        })
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Outcome<'e> {
    pub status: Status,
    pub reasons: Vec<Reason<'e>>,
}

impl<'e> Outcome<'e> {
    #[must_use]
    pub fn of(examination: &'e Examination<'e>) -> Self {
        match examination {
            Examination::Empty => Self::unread(Reason::Empty),
            Examination::NotText => Self::unread(Reason::NotText),
            Examination::LooksCut => Self::unread(Reason::LooksCut),
            Examination::UnknownFramework => Self {
                status: Status::UnknownFramework,
                reasons: Vec::new(),
            },
            Examination::Recognized { read, unread, end } => {
                Self::of_the_recognized(read, unread, *end)
            }
        }
    }

    fn unread(reason: Reason<'e>) -> Self {
        Self {
            status: Status::Unread,
            reasons: vec![reason],
        }
    }

    fn of_the_recognized(
        read: &'e [FrameworkInPage<'e>],
        unread: &'e [UnreadFramework],
        end: EndOfThePage,
    ) -> Self {
        let not_read: Vec<_> = read
            .iter()
            .filter(|examined| examined.payloads.iter().any(Result::is_err))
            .map(Reason::PayloadsNotRead)
            .chain((!unread.is_empty()).then_some(Reason::FrameworksNotReadYet(unread)))
            .collect();
        let left_out = read.iter().flat_map(|examined| {
            let LeftOut {
                asked_for_later,
                failed_on_the_server,
            } = &examined.left_out;
            [
                (!asked_for_later.is_empty())
                    .then_some(Reason::LoadedLater(examined.framework, asked_for_later)),
                (!failed_on_the_server.is_empty()).then_some(Reason::FailedOnTheServer(
                    examined.framework,
                    failed_on_the_server,
                )),
            ]
            .into_iter()
            .flatten()
            .chain(find_what_the_search_left(
                Some(examined.framework),
                &examined.closed_texts,
                examined.findings_kept,
            ))
        });
        if !not_read.is_empty() {
            return Self {
                status: Status::Unread,
                reasons: not_read.into_iter().chain(left_out).collect(),
            };
        }
        let missing_end = match end {
            EndOfThePage::Found => None,
            EndOfThePage::Missing => Some(Reason::MissingEnd),
        };
        Self::of_what_is_missing(left_out.chain(missing_end).collect())
    }

    fn of_what_is_missing(reasons: Vec<Reason<'e>>) -> Self {
        Self {
            status: if reasons.is_empty() {
                Status::Read
            } else {
                Status::InPart
            },
            reasons,
        }
    }
}

fn find_what_the_search_left(
    framework: Option<Framework>,
    closed_texts: &ClosedTexts,
    findings_kept: FindingsKept,
) -> impl Iterator<Item = Reason<'_>> {
    let too_many_findings = match findings_kept {
        FindingsKept::All => None,
        FindingsKept::OnlyTheFirst => Some(Reason::TooManyFindings(framework)),
    };
    (closed_texts.count > 0)
        .then_some(Reason::JsonInTextNotRead(framework, closed_texts))
        .into_iter()
        .chain(too_many_findings)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::examination::examine_page;
    use crate::har::{Body, Response};
    use crate::later_data::LaterData;
    use crate::response::examine_response;
    use crate::rules::Rules;

    const CLEAN: &str =
        r#"<script data-page="app" type="application/json">{"component":"A","props":{}}</script>"#;
    const CUT: &str = r#"<script data-page="app" type="application/json">{"component":"#;
    const ANGULAR: &str = r#"<script id="ng-state" type="application/json">{}</script>"#;
    const END: &str = "</html>";

    fn waiting_for(names: &str) -> String {
        CLEAN.replace(
            r#""props""#,
            &format!(r#""deferredProps":{{"default":{names}}},"rescuedProps":{names},"props""#),
        )
    }

    fn describe(page: &str) -> (Status, Vec<String>) {
        let rules = Rules::of_the_project().unwrap();
        let examination = examine_page(page.as_bytes(), (&rules).into());
        let outcome = Outcome::of(&examination);
        let reasons = outcome.reasons.iter().map(|reason| match reason {
            Reason::Empty => "empty".to_owned(),
            Reason::NotText => "not text".to_owned(),
            Reason::LooksCut => "looks cut".to_owned(),
            Reason::PayloadsNotRead(examined) => format!("not read: {:?}", examined.framework),
            Reason::FrameworksNotReadYet(frameworks) => format!("not yet: {frameworks:?}"),
            Reason::LoadedLater(framework, names) => format!("later: {framework:?} {names:?}"),
            Reason::FailedOnTheServer(framework, names) => {
                format!("failed: {framework:?} {names:?}")
            }
            Reason::MissingEnd => "missing end".to_owned(),
            Reason::JsonInTextNotRead(framework, closed_texts) => {
                format!("closed: {framework:?} {closed_texts:?}")
            }
            Reason::TooManyFindings(framework) => format!("too many: {framework:?}"),
            Reason::JsonNotRead(_)
            | Reason::BodyLost
            | Reason::BodyTooLarge
            | Reason::BodyInInvalidBase64
            | Reason::FormatNotReadYet(_) => panic!("não é o motivo de uma página: {reason:?}"),
        });
        (outcome.status, reasons.collect())
    }

    #[test]
    fn each_response_counts_as_a_page_or_by_its_type_or_not_at_all() {
        let rules = Rules::of_the_project().unwrap();
        let of = |media_type: &str, body: Body| Response {
            url: Some("https://loja.exemplo/a".to_owned()),
            status: Some(200),
            media_type: Some(media_type.to_owned()),
            size: Some(9),
            body,
            ..Response::default()
        };
        let read = |media_type: &str, body: &str| of(media_type, Body::Read(body.into()));
        let page = [CLEAN, END].concat();
        let part = r#"{"component":"A","props":{},"url":"/","deferredProps":{"a":["b"]}}"#;
        for (response, status, reasons) in [
            (read("application/json", "{}"), Status::Read, "[]"),
            (
                read("application/json", "{"),
                Status::Unread,
                "[JsonNotRead(CutShort)]",
            ),
            (
                read("application/json", part),
                Status::InPart,
                r#"[LoadedLater(Inertia, {"b"})]"#,
            ),
            (read("text/html", &page), Status::Read, "[]"),
            (read("text/html", CLEAN), Status::InPart, "[MissingEnd]"),
            (
                read("text/html", "<p></p></html>"),
                Status::UnknownFramework,
                "[]",
            ),
            (
                of("application/json", Body::Absent),
                Status::Unread,
                "[BodyLost]",
            ),
            (
                of("application/json", Body::TooLarge),
                Status::Unread,
                "[BodyTooLarge]",
            ),
            (
                of("application/json", Body::InvalidBase64),
                Status::Unread,
                "[BodyInInvalidBase64]",
            ),
            (
                read("application/x-ndjson", "{}"),
                Status::Unread,
                "[FormatNotReadYet(JsonLines)]",
            ),
        ] {
            let examination =
                examine_response(&response, (&rules).into(), &mut LaterData::default());
            let Verdict::Counted(outcome) = Verdict::of(&examination) else {
                panic!("não conta: {examination:?}");
            };
            let found = (outcome.status, format!("{:?}", outcome.reasons));
            assert_eq!(found, (status, reasons.to_owned()));
        }
        for (media_type, verdict) in [
            ("text/csv", Verdict::NotExamined(Kind::Csv)),
            ("image/png", Verdict::Nothing),
        ] {
            let examination = examine_response(
                &read(media_type, "a"),
                (&rules).into(),
                &mut LaterData::default(),
            );
            assert_eq!(Verdict::of(&examination), verdict);
        }
    }

    #[test]
    fn a_page_without_anything_missing_has_no_reasons() {
        assert_eq!(describe(&[CLEAN, END].concat()), (Status::Read, vec![]));
        assert_eq!(
            describe("<p>oi</p></html>"),
            (Status::UnknownFramework, vec![])
        );
    }

    #[test]
    fn a_page_that_could_not_be_examined_says_why() {
        for (page, reason) in [
            ("", "empty"),
            ("<p>\0</p></html>", "not text"),
            ("<p>oi</p>", "looks cut"),
        ] {
            assert_eq!(
                describe(page),
                (Status::Unread, vec![reason.to_owned()]),
                "{page:?}"
            );
        }
    }

    #[test]
    fn what_the_page_leaves_out_makes_it_examined_in_part() {
        let page = waiting_for(r#"["b","a"]"#);
        let left_out = [
            r#"later: Inertia {"a", "b"}"#.to_owned(),
            r#"failed: Inertia {"a", "b"}"#.to_owned(),
        ];
        assert_eq!(
            describe(&[&page, END].concat()),
            (Status::InPart, left_out.to_vec())
        );
        assert_eq!(
            describe(&page),
            (
                Status::InPart,
                [&left_out[..], &["missing end".to_owned()]].concat()
            )
        );
        assert_eq!(
            describe(CLEAN),
            (Status::InPart, vec!["missing end".to_owned()])
        );
    }

    #[test]
    fn what_was_not_read_wins_and_comes_first_without_the_missing_end() {
        let page = [&waiting_for(r#"["a"]"#), ANGULAR, CUT].concat();
        assert_eq!(
            describe(&page),
            (
                Status::Unread,
                vec![
                    "not read: Inertia".to_owned(),
                    "not yet: [Angular]".to_owned(),
                    r#"later: Inertia {"a"}"#.to_owned(),
                    r#"failed: Inertia {"a"}"#.to_owned(),
                ]
            )
        );
        assert_eq!(
            describe(&[CLEAN, ANGULAR, END].concat()),
            (Status::Unread, vec!["not yet: [Angular]".to_owned()])
        );
    }

    #[test]
    fn a_json_in_a_text_that_was_not_read_makes_the_page_examined_in_part() {
        let with_a_cut_text = CLEAN.replace(r#""props":{}"#, r#""props":{"meta":"{\"a\":"}"#);
        let closed = r#"closed: Some(Inertia) ClosedTexts { first: Some("props.meta"), count: 1, failures: {CutShort} }"#;
        assert_eq!(
            describe(&[with_a_cut_text.as_str(), END].concat()),
            (Status::InPart, vec![closed.to_owned()])
        );
        assert_eq!(
            describe(&[with_a_cut_text.as_str(), CUT].concat()),
            (
                Status::Unread,
                vec!["not read: Inertia".to_owned(), closed.to_owned()]
            )
        );
    }

    #[test]
    fn a_json_with_too_many_findings_is_examined_in_part() {
        let examination = ResponseExamination::Json {
            found: Ok(Vec::new()),
            closed_texts: ClosedTexts::default(),
            findings_kept: FindingsKept::OnlyTheFirst,
        };
        let outcome = Outcome {
            status: Status::InPart,
            reasons: vec![Reason::TooManyFindings(None)],
        };
        assert_eq!(Verdict::of(&examination), Verdict::Counted(outcome));
    }
}
