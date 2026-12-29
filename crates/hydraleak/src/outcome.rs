use std::collections::BTreeSet;

use crate::examination::{EndOfThePage, Examination, FrameworkInPage};
use crate::extraction::LeftOut;
use crate::framework::Framework;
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
        let reasons: Vec<_> = left_out.chain(missing_end).collect();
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::examination::examine_page;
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
        let examination = examine_page(page.as_bytes(), &rules);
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
        });
        (outcome.status, reasons.collect())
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
}
