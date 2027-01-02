use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Write};

use hydraleak::extraction::Unreadable;
use hydraleak::framework::Framework;
use hydraleak::media_type::UnreadFormat;
use hydraleak::outcome::{Reason, Status};
use serde::Serialize;
use serde_json::ser::{Formatter, Serializer};

use crate::reading::UnreadFile;
use crate::shown_value::ValueInJson;
use crate::source::PlaceInAFile;

pub const FORMAT: u32 = 1;
pub const ID_OF_A_JSON: &str = "json";

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Line<'l> {
    Finding {
        source: &'l str,
        #[serde(flatten)]
        response: Option<&'l PlaceInAFile>,
        framework: &'static str,
        payload: usize,
        rule: &'l str,
        severity: &'static str,
        key_path: Option<&'l str>,
        #[serde(flatten)]
        value: Option<ValueInJson<'l>>,
    },
    Page {
        source: &'l str,
        #[serde(flatten)]
        response: Option<&'l PlaceInAFile>,
        status: &'static str,
        reasons: &'l [Cause<'l>],
    },
    Summary {
        format: u32,
        version: &'static str,
        pages: usize,
        read: usize,
        partial: usize,
        unread: usize,
        unknown: usize,
        findings: usize,
        #[serde(skip_serializing_if = "Option::is_none")]
        not_examined: Option<BTreeMap<&'static str, usize>>,
    },
}

#[derive(Serialize)]
#[serde(tag = "code", rename_all = "kebab-case")]
pub enum Cause<'l> {
    IsAFolder,
    NotFound,
    WithoutPermission,
    FileTooLarge,
    IsAHar,
    ReadFailed,
    Empty,
    NotText,
    PageLooksCut,
    PayloadCut {
        framework: &'static str,
        payload: usize,
    },
    InvalidJson {
        framework: &'static str,
        payload: usize,
    },
    UnexpectedShape {
        framework: &'static str,
        payload: usize,
    },
    PayloadTooLarge {
        framework: &'static str,
        payload: usize,
    },
    TooDeep {
        framework: &'static str,
        payload: usize,
    },
    FrameworkNotSupported {
        framework: &'static str,
    },
    LoadedLater {
        framework: &'static str,
        names: &'l BTreeSet<String>,
    },
    FailedOnTheServer {
        framework: &'static str,
        names: &'l BTreeSet<String>,
    },
    JsonInTextNotRead {
        framework: &'static str,
        key_path: Option<&'l str>,
        texts: usize,
        failures: Vec<&'static str>,
    },
    TooManyFindings {
        framework: &'static str,
    },
    BodyLost,
    BodyTooLarge,
    InvalidBase64,
    FormatNotSupported {
        format: &'static str,
    },
    HarCut,
    HarInUtf16,
    InvalidHar,
    UnexpectedHar,
    NotAHar,
    WithoutResponses,
    NothingExamined,
    WithoutBodies,
}

impl Line<'_> {
    pub fn write_to(&self, results: &mut impl Write) -> io::Result<()> {
        self.serialize(&mut Serializer::with_formatter(&mut *results, OnlyAscii))?;
        results.write_all(b"\n")
    }
}

struct OnlyAscii;

impl Formatter for OnlyAscii {
    fn write_string_fragment<W: ?Sized + Write>(
        &mut self,
        writer: &mut W,
        fragment: &str,
    ) -> io::Result<()> {
        for letter in fragment.chars() {
            if (' '..='~').contains(&letter) {
                writer.write_all(letter.encode_utf8(&mut [0; 4]).as_bytes())?;
            } else {
                for unit in letter.encode_utf16(&mut [0; 2]) {
                    write!(writer, "\\u{unit:04x}")?;
                }
            }
        }
        Ok(())
    }
}

impl From<&UnreadFile> for Cause<'_> {
    fn from(problem: &UnreadFile) -> Self {
        match problem {
            UnreadFile::Folder => Self::IsAFolder,
            UnreadFile::NotFound | UnreadFile::PatternNotExpanded => Self::NotFound,
            UnreadFile::WithoutPermission => Self::WithoutPermission,
            UnreadFile::TooLarge => Self::FileTooLarge,
            UnreadFile::IsAHar => Self::IsAHar,
            UnreadFile::Failed(_) => Self::ReadFailed,
        }
    }
}

impl<'l> Cause<'l> {
    pub fn all_of(reason: &Reason<'l>) -> Vec<Self> {
        match *reason {
            Reason::Empty => vec![Self::Empty],
            Reason::NotText => vec![Self::NotText],
            Reason::LooksCut | Reason::MissingEnd => vec![Self::PageLooksCut],
            Reason::PayloadsNotRead(examined) => examined
                .payloads
                .iter()
                .zip(1..)
                .filter_map(|(read, payload)| {
                    let failure = *read.as_ref().err()?;
                    Some(Self::of_a_payload(
                        failure,
                        examined.framework.id(),
                        payload,
                    ))
                })
                .collect(),
            Reason::FrameworksNotReadYet(frameworks) => frameworks
                .iter()
                .map(|framework| Self::FrameworkNotSupported {
                    framework: framework.id(),
                })
                .collect(),
            Reason::LoadedLater(framework, names) => vec![Self::LoadedLater {
                framework: framework.id(),
                names,
            }],
            Reason::FailedOnTheServer(framework, names) => vec![Self::FailedOnTheServer {
                framework: framework.id(),
                names,
            }],
            Reason::JsonInTextNotRead(framework, closed_texts) => vec![Self::JsonInTextNotRead {
                framework: framework.map_or(ID_OF_A_JSON, Framework::id),
                key_path: closed_texts.first.as_deref(),
                texts: closed_texts.count,
                failures: closed_texts.failures.iter().copied().map(id_of).collect(),
            }],
            Reason::TooManyFindings(framework) => vec![Self::TooManyFindings {
                framework: framework.map_or(ID_OF_A_JSON, Framework::id),
            }],
            Reason::JsonNotRead(failure) => vec![Self::of_a_payload(failure, ID_OF_A_JSON, 1)],
            Reason::BodyLost => vec![Self::BodyLost],
            Reason::BodyTooLarge => vec![Self::BodyTooLarge],
            Reason::BodyInInvalidBase64 => vec![Self::InvalidBase64],
            Reason::FormatNotReadYet(UnreadFormat::Framework(framework)) => {
                vec![Self::FrameworkNotSupported {
                    framework: framework.id(),
                }]
            }
            Reason::FormatNotReadYet(
                format @ (UnreadFormat::LivewireUpdate | UnreadFormat::JsonLines),
            ) => vec![Self::FormatNotSupported {
                format: format.id(),
            }],
        }
    }

    fn of_a_payload(failure: Unreadable, framework: &'static str, payload: usize) -> Self {
        match failure {
            Unreadable::CutShort => Self::PayloadCut { framework, payload },
            Unreadable::InvalidJson => Self::InvalidJson { framework, payload },
            Unreadable::UnexpectedShape => Self::UnexpectedShape { framework, payload },
            Unreadable::TooLarge => Self::PayloadTooLarge { framework, payload },
            Unreadable::TooDeep => Self::TooDeep { framework, payload },
        }
    }
}

fn id_of(failure: Unreadable) -> &'static str {
    match failure {
        Unreadable::CutShort => "cut",
        Unreadable::InvalidJson => "invalid-json",
        Unreadable::UnexpectedShape => "unexpected-shape",
        Unreadable::TooLarge => "too-large",
        Unreadable::TooDeep => "too-deep",
    }
}

pub fn name_of(status: Status) -> &'static str {
    match status {
        Status::Read => "read",
        Status::InPart => "partial",
        Status::Unread => "unread",
        Status::UnknownFramework => "unknown",
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn each_problem_of_a_file_has_its_code() {
        for (problem, code) in [
            (UnreadFile::Folder, "is-a-folder"),
            (UnreadFile::NotFound, "not-found"),
            (UnreadFile::PatternNotExpanded, "not-found"),
            (UnreadFile::WithoutPermission, "without-permission"),
            (UnreadFile::TooLarge, "file-too-large"),
            (
                UnreadFile::Failed(io::Error::other("texto do sistema")),
                "read-failed",
            ),
        ] {
            assert_eq!(json!(Cause::from(&problem)), json!({ "code": code }));
        }
    }

    #[test]
    fn each_failure_of_a_payload_has_its_code_and_says_which_one() {
        for (failure, code) in [
            (Unreadable::CutShort, "payload-cut"),
            (Unreadable::InvalidJson, "invalid-json"),
            (Unreadable::UnexpectedShape, "unexpected-shape"),
            (Unreadable::TooLarge, "payload-too-large"),
            (Unreadable::TooDeep, "too-deep"),
        ] {
            assert_eq!(
                json!(Cause::of_a_payload(failure, "nuxt", 2)),
                json!({"code": code, "framework": "nuxt", "payload": 2})
            );
        }
    }

    #[test]
    fn each_failure_of_a_json_in_a_text_has_its_name() {
        let names = [
            Unreadable::CutShort,
            Unreadable::InvalidJson,
            Unreadable::UnexpectedShape,
            Unreadable::TooLarge,
            Unreadable::TooDeep,
        ]
        .map(id_of);
        assert_eq!(
            names,
            [
                "cut",
                "invalid-json",
                "unexpected-shape",
                "too-large",
                "too-deep"
            ]
        );
    }
}
