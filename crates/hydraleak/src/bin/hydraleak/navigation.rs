use std::collections::BTreeSet;
use std::io::{self, Write};
use std::ops::ControlFlow;
use std::path::Path;

use hydraleak::har::{End, LARGEST_FILE_IN_MEBIBYTES, Response, read_har};
use hydraleak::lost_bodies::{Fate, LostBodies};
use hydraleak::outcome::Verdict;
use hydraleak::response::examine_response;
use hydraleak::rules::Rules;

use crate::json_lines::Cause;
use crate::reading::{UnreadFile, open};
use crate::report::{Problem, Report, Voice};
use crate::source::{Files, PlaceInAFile, Source};

const WITHOUT_BODIES: &str = "nenhuma resposta tem corpo; exporte de novo pelo botão de exportar \
    da aba de rede, porque o Copy all as HAR do Chrome não leva os corpos";
const NOTHING_EXAMINED: &str = "nenhuma resposta é de um tipo que esta versão examina";
const WHAT_CAME_BEFORE: &str = "só o que veio antes foi examinado";

struct Navigation<'n, W> {
    file: &'n Path,
    files: Files,
    rules: &'n Rules,
    report: &'n mut Report<W>,
    lost_bodies: LostBodies,
    waiting: Vec<PlaceInAFile>,
    counted: usize,
    bodies: usize,
    responses: usize,
}

pub fn examine_navigation<W: Write>(
    file: &Path,
    files: Files,
    report: &mut Report<W>,
    rules: &Rules,
) -> io::Result<()> {
    let source = Source::from(file);
    let har = match open(file) {
        Ok(har) => har,
        Err(problem) => return report.add_unread_file(&source, &problem),
    };
    let mut navigation = Navigation {
        file,
        files,
        rules,
        report,
        lost_bodies: LostBodies::default(),
        waiting: Vec::new(),
        counted: 0,
        bodies: 0,
        responses: 0,
    };
    let mut written = Ok(());
    let end = read_har(har, |response| {
        written = navigation.examine(&response);
        match written {
            Ok(()) => ControlFlow::Continue(()),
            Err(_) => ControlFlow::Break(()),
        }
    });
    written?;
    navigation.finish(&source, end)
}

impl<W: Write> Navigation<'_, W> {
    fn examine(&mut self, response: &Response) -> io::Result<()> {
        self.responses += 1;
        self.bodies += usize::from(response.body.came());
        let examination = examine_response(response, self.rules);
        let fate = self.lost_bodies.note(response, &examination);
        let outcome = match Verdict::of(&examination) {
            Verdict::Counted(outcome) => outcome,
            Verdict::NotExamined(kind) => {
                self.report.count_not_examined(kind);
                return Ok(());
            }
            Verdict::Nothing => return Ok(()),
        };
        let place = PlaceInAFile::from(response);
        match fate {
            Fate::Settled => {
                self.counted += 1;
                let source = Source::of_a_response(self.file, self.files, place);
                self.report.add_response(&source, &examination, &outcome)
            }
            Fate::DependsOnTheRest => {
                self.waiting.push(place);
                Ok(())
            }
        }
    }

    fn finish(mut self, file: &Source, end: io::Result<End>) -> io::Result<()> {
        let problem = match end {
            Ok(end) => describe_the_end(end),
            Err(error) => Some(Problem::from(&UnreadFile::from(error))),
        };
        let has_no_body = self.responses > 0 && self.bodies == 0;
        let voice = if has_no_body && problem.is_none() {
            Voice::Silent
        } else {
            Voice::Heard
        };
        let still_lost: BTreeSet<_> = self.lost_bodies.still_lost().into_iter().collect();
        for place in self.waiting {
            if still_lost.contains(&place.entry) {
                self.counted += 1;
                let source = Source::of_a_response(self.file, self.files, place);
                self.report.add_lost_body(&source, voice)?;
            }
        }
        self.report.write_what_was_joined()?;
        let problem = problem.or_else(|| {
            let (sentence, cause) = if has_no_body {
                (WITHOUT_BODIES, Cause::WithoutBodies)
            } else if self.counted == 0 {
                (NOTHING_EXAMINED, Cause::NothingExamined)
            } else {
                return None;
            };
            let sentence = sentence.to_owned();
            Some(Problem { sentence, cause })
        });
        problem.map_or(Ok(()), |problem| self.report.add_problem(file, problem))
    }
}

fn describe_the_end(end: End) -> Option<Problem<'static>> {
    let (sentence, cause) = match end {
        End::Whole | End::Stopped => return None,
        End::Empty => ("o arquivo está vazio".to_owned(), Cause::Empty),
        End::Cut => (
            format!("o arquivo está cortado, e {WHAT_CAME_BEFORE}"),
            Cause::HarCut,
        ),
        End::TooLarge => (
            format!(
                "o arquivo passa de {LARGEST_FILE_IN_MEBIBYTES} MiB, e só o começo foi examinado"
            ),
            Cause::FileTooLarge,
        ),
        End::InUtf16 => (
            "o arquivo está em UTF-16; exporte-o de novo pelo navegador".to_owned(),
            Cause::HarInUtf16,
        ),
        End::InvalidJson => (
            format!("o arquivo tem um erro no JSON, e {WHAT_CAME_BEFORE}"),
            Cause::InvalidHar,
        ),
        End::UnexpectedShape => (
            format!("um campo do arquivo não tem a forma de um HAR, e {WHAT_CAME_BEFORE}"),
            Cause::UnexpectedHar,
        ),
        End::NotAHar => ("o arquivo não é um HAR".to_owned(), Cause::NotAHar),
    };
    Some(Problem { sentence, cause })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_above_the_limit_was_not_read_to_the_end() {
        let problem = describe_the_end(End::TooLarge).unwrap();
        assert_eq!(
            problem.sentence,
            "o arquivo passa de 512 MiB, e só o começo foi examinado"
        );
        assert!(matches!(problem.cause, Cause::FileTooLarge));
        assert!(describe_the_end(End::Whole).is_none());
    }
}
