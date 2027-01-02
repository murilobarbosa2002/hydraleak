use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Write};
use std::iter;
use std::process::ExitCode;
use std::slice;

use hydraleak::examination::{Examination, FrameworkInPage, LARGEST_PAGE_IN_MEBIBYTES};
use hydraleak::extraction::{HIDDEN_NAME, Unreadable};
use hydraleak::findings::{Finding, PATH_OF_THE_ROOT};
use hydraleak::framework::Framework;
use hydraleak::json_in_text::ClosedTexts;
use hydraleak::media_type::{Kind, UnreadFormat};
use hydraleak::outcome::{Outcome, Reason, Status};
use hydraleak::response::ResponseExamination;
use hydraleak::rules::{Rules, Severity};
use hydraleak::unread_framework::UnreadFramework;
use hydraleak::visible_text::escape_what_the_terminal_would_obey;

use crate::EXAMINATION_FAILED;
use crate::cli::OutputFormat;
use crate::joined_lines::{FoundInAResponse, JoinedLines, WrittenLine};
use crate::json_lines::{self, Cause, ID_OF_A_JSON, Line, name_of};
use crate::reading::UnreadFile;
use crate::shown_value::show_in_a_line;
use crate::source::Source;

const LONGEST_SEVERITY: usize = "medium".len();
const MOST_NAMES_SHOWN: usize = 10;
const MOST_BYTES_OF_A_NAME_SHOWN: usize = 500;
const LOOKS_CUT: &str = "a página parece cortada, porque não tem </html>";
const NOT_TEXT: &str = "nenhum framework foi reconhecido, e há bytes que não são texto em UTF-8";
const SAVE_IT_AGAIN: &str = "se a página veio comprimida, salve-a com curl --compressed";

#[derive(Clone, Copy)]
pub enum Unit {
    Page,
    Response,
}

#[derive(Clone, Copy)]
pub enum Voice {
    Heard,
    Silent,
}

pub struct Problem<'p> {
    pub sentence: String,
    pub cause: Cause<'p>,
}

impl From<&UnreadFile> for Problem<'_> {
    fn from(problem: &UnreadFile) -> Self {
        Self {
            sentence: describe_unread_file(problem),
            cause: problem.into(),
        }
    }
}

struct Origin<'o> {
    name: &'static str,
    id: &'static str,
    payloads: &'o [Result<Vec<Finding<'o>>, Unreadable>],
}

pub struct Report<W> {
    results: W,
    format: OutputFormat,
    unit: Unit,
    longest_rule: usize,
    pages: BTreeMap<Status, usize>,
    findings: BTreeMap<Severity, usize>,
    not_examined: BTreeMap<Kind, usize>,
    joined: JoinedLines,
}

impl<W: Write> Report<W> {
    pub fn new(results: W, format: OutputFormat, unit: Unit, rules: &Rules) -> Self {
        Self {
            results,
            format,
            unit,
            longest_rule: rules.longest_id(),
            pages: BTreeMap::new(),
            findings: BTreeMap::new(),
            not_examined: BTreeMap::new(),
            joined: JoinedLines::default(),
        }
    }

    pub fn add(&mut self, source: &Source, examination: &Examination) -> io::Result<()> {
        let outcome = Outcome::of(examination);
        say_what_happened(source, &outcome);
        self.write_a_page(source, examination)?;
        self.finish_outcome(source, &outcome)
    }

    pub fn write_response(
        &mut self,
        source: &Source,
        examination: &ResponseExamination,
    ) -> io::Result<()> {
        match examination {
            ResponseExamination::Json { found, .. } => {
                let json = Origin {
                    name: "JSON",
                    id: ID_OF_A_JSON,
                    payloads: slice::from_ref(found),
                };
                self.write_findings(source, &json)?;
            }
            ResponseExamination::Framework(examined) => {
                self.write_findings(source, &examined.into())?;
            }
            ResponseExamination::Html(examination) => self.write_a_page(source, examination)?,
            ResponseExamination::NotRead(_)
            | ResponseExamination::NotExamined(_)
            | ResponseExamination::Nothing => {}
        }
        Ok(())
    }

    pub fn finish_response(
        &mut self,
        source: &Source,
        outcome: &Outcome,
        voice: Voice,
    ) -> io::Result<()> {
        match voice {
            Voice::Heard => say_what_happened(source, outcome),
            Voice::Silent => {}
        }
        self.finish_outcome(source, outcome)
    }

    pub fn count_not_examined(&mut self, kind: Kind) {
        *self.not_examined.entry(kind).or_default() += 1;
    }

    fn write_a_page(&mut self, source: &Source, examination: &Examination) -> io::Result<()> {
        match examination {
            Examination::Empty
            | Examination::NotText
            | Examination::LooksCut
            | Examination::UnknownFramework => {}
            Examination::Recognized { read, .. } => {
                for framework in read {
                    self.write_findings(source, &framework.into())?;
                }
            }
        }
        Ok(())
    }

    fn finish_outcome(&mut self, source: &Source, outcome: &Outcome) -> io::Result<()> {
        let causes: Vec<_> = outcome.reasons.iter().flat_map(Cause::all_of).collect();
        self.finish_page(source, outcome.status, &causes)
    }

    pub fn add_unread_file(&mut self, source: &Source, problem: &UnreadFile) -> io::Result<()> {
        self.add_problem(source, problem.into())
    }

    pub fn add_problem(&mut self, source: &Source, problem: Problem) -> io::Result<()> {
        let Problem { sentence, cause } = problem;
        say(source, Status::Unread, &[sentence]);
        self.finish_page(source, Status::Unread, &[cause])
    }

    pub fn write_what_was_joined(&mut self) -> io::Result<()> {
        self.joined.write_to(&mut self.results)?;
        self.results.flush()
    }

    fn finish_page(
        &mut self,
        source: &Source,
        status: Status,
        reasons: &[Cause],
    ) -> io::Result<()> {
        *self.pages.entry(status).or_default() += 1;
        match self.format {
            OutputFormat::Text => {}
            OutputFormat::Jsonl => Line::Page {
                source: &source.name,
                response: source.response.as_ref(),
                status: name_of(status),
                reasons,
            }
            .write_to(&mut self.results)?,
        }
        self.results.flush()
    }

    fn count_pages(&self, status: Status) -> usize {
        self.pages.get(&status).copied().unwrap_or_default()
    }

    pub fn finish(&mut self) -> io::Result<()> {
        match self.format {
            OutputFormat::Text => self.write_the_count()?,
            OutputFormat::Jsonl => Line::Summary {
                format: json_lines::FORMAT,
                version: env!("CARGO_PKG_VERSION"),
                pages: self.pages.values().sum(),
                read: self.count_pages(Status::Read),
                partial: self.count_pages(Status::InPart),
                unread: self.count_pages(Status::Unread),
                unknown: self.count_pages(Status::UnknownFramework),
                findings: self.count_findings(),
                not_examined: match self.unit {
                    Unit::Page => None,
                    Unit::Response => Some(self.count_by_type()),
                },
            }
            .write_to(&mut self.results)?,
        }
        self.results.flush()
    }

    fn count_by_type(&self) -> BTreeMap<&'static str, usize> {
        self.not_examined
            .iter()
            .map(|(kind, count)| (kind.id(), *count))
            .collect()
    }

    fn write_the_count(&mut self) -> io::Result<()> {
        if !self.not_examined.is_empty() {
            let by_type: Vec<_> = self
                .not_examined
                .iter()
                .map(|(kind, count)| format!("{count} de {}", kind.name()))
                .collect();
            writeln!(self.results, "não examinadas: {}", by_type.join(", "))?;
        }
        let (one, many) = match self.unit {
            Unit::Page => ("página", "páginas"),
            Unit::Response => ("resposta", "respostas"),
        };
        let findings = self.count_findings();
        let by_severity: Vec<_> = self
            .findings
            .iter()
            .map(|(severity, count)| format!("{count} {}", severity.name()))
            .collect();
        let detail = if by_severity.is_empty() {
            String::new()
        } else {
            format!(": {}", by_severity.join(", "))
        };
        writeln!(
            self.results,
            "{}: {}, {} em parte, {}, {} sem framework conhecido. {}{detail}",
            count(self.pages.values().sum(), one, many),
            count(self.count_pages(Status::Read), "lida", "lidas"),
            self.count_pages(Status::InPart),
            count(self.count_pages(Status::Unread), "não lida", "não lidas"),
            self.count_pages(Status::UnknownFramework),
            count(findings, "achado", "achados"),
        )
    }

    pub fn exit_code(&self) -> ExitCode {
        let is_complete = self.count_pages(Status::InPart) + self.count_pages(Status::Unread) == 0;
        if self.count_findings() == 0 && is_complete && self.count_pages(Status::Read) > 0 {
            ExitCode::SUCCESS
        } else {
            self.exit_code_when_cut()
        }
    }

    pub fn exit_code_when_cut(&self) -> ExitCode {
        if self.count_findings() > 0 {
            ExitCode::FAILURE
        } else {
            ExitCode::from(EXAMINATION_FAILED)
        }
    }

    fn count_findings(&self) -> usize {
        self.findings.values().sum()
    }

    fn write_findings(&mut self, source: &Source, origin: &Origin) -> io::Result<()> {
        for (findings, payload) in origin.payloads.iter().zip(1..) {
            let mut framework = origin.name.to_owned();
            if origin.payloads.len() > 1 {
                framework = format!("{framework} #{payload}");
            }
            for finding in findings.iter().flatten() {
                *self.findings.entry(finding.rule.severity).or_default() += 1;
                match self.format {
                    OutputFormat::Text => self.write_text_line(source, &framework, finding)?,
                    OutputFormat::Jsonl => Line::Finding {
                        source: &source.name,
                        response: source.response.as_ref(),
                        framework: origin.id,
                        payload,
                        rule: &finding.rule.id,
                        severity: finding.rule.severity.name(),
                        key_path: finding.path.as_deref(),
                        value: finding.value.as_deref().map(Into::into),
                    }
                    .write_to(&mut self.results)?,
                }
            }
        }
        Ok(())
    }

    fn write_text_line(
        &mut self,
        source: &Source,
        framework: &str,
        finding: &Finding,
    ) -> io::Result<()> {
        let path = show_path(finding.path.as_deref());
        let rule = finding.rule.id.as_str();
        let write = || WrittenLine {
            text: format!(
                "{:<LONGEST_SEVERITY$}  {rule:<rule_width$}  {framework}  {}  {path}",
                finding.rule.severity.name(),
                source.in_a_line(),
                rule_width = self.longest_rule,
            ),
            value: finding.value.as_deref().map(show_in_a_line),
        };
        let Some(response) = &source.response else {
            let WrittenLine { text, value } = write();
            return iter::once(text)
                .chain(value)
                .try_for_each(|line| writeln!(self.results, "{line}"));
        };
        let found = FoundInAResponse {
            rule,
            framework,
            path,
            response,
        };
        self.joined.add(&found, write);
        if self.joined.are_too_many() {
            self.write_what_was_joined()?;
        }
        Ok(())
    }
}

impl<'o> From<&'o FrameworkInPage<'o>> for Origin<'o> {
    fn from(examined: &'o FrameworkInPage<'o>) -> Self {
        Self {
            name: examined.framework.name(),
            id: examined.framework.id(),
            payloads: &examined.payloads,
        }
    }
}

fn say_what_happened(source: &Source, outcome: &Outcome) {
    let sentences: Vec<_> = outcome
        .reasons
        .iter()
        .map(|reason| describe_reason(reason, source))
        .collect();
    say(source, outcome.status, &sentences);
}

fn say(source: &Source, status: Status, reasons: &[String]) {
    let what_happened = match status {
        Status::Read => return,
        Status::InPart => "examinada em parte",
        Status::Unread => "não lida",
        Status::UnknownFramework => "sem framework conhecido",
    };
    let parts: Vec<_> = [what_happened.to_owned(), source.in_a_message()]
        .into_iter()
        .chain((!reasons.is_empty()).then(|| reasons.join("; ")))
        .collect();
    say_if_someone_listens(&parts.join(": "));
}

fn show_path(path: Option<&str>) -> &str {
    match path {
        None => "(caminho omitido)",
        Some(PATH_OF_THE_ROOT) => "(raiz)",
        Some(path) => path,
    }
}

pub fn say_if_someone_listens(message: &str) {
    writeln!(io::stderr(), "{message}").ok();
}

fn count(number: usize, one: &str, many: &str) -> String {
    format!("{number} {}", if number == 1 { one } else { many })
}

fn describe_unread_file(problem: &UnreadFile) -> String {
    match problem {
        UnreadFile::Folder => "é uma pasta; passe os arquivos dela".to_owned(),
        UnreadFile::NotFound => "o arquivo não existe".to_owned(),
        UnreadFile::PatternNotExpanded => {
            "o arquivo não existe; o terminal não trocou o * pelos nomes dos arquivos".to_owned()
        }
        UnreadFile::WithoutPermission => "falta permissão para ler o arquivo".to_owned(),
        UnreadFile::IsAHar => "é um arquivo HAR; examine-o com --har".to_owned(),
        UnreadFile::TooLarge => format!("o arquivo passa de {LARGEST_PAGE_IN_MEBIBYTES} MiB"),
        UnreadFile::Failed(error) => format!("o arquivo não pôde ser lido: {error}"),
    }
}

fn describe_reason(reason: &Reason, source: &Source) -> String {
    match reason {
        Reason::Empty => "o arquivo está vazio".to_owned(),
        Reason::NotText if source.response.is_some() => NOT_TEXT.to_owned(),
        Reason::NotText => format!("{NOT_TEXT}; {SAVE_IT_AGAIN}"),
        Reason::LooksCut => format!("nenhum framework foi reconhecido, e {LOOKS_CUT}"),
        Reason::PayloadsNotRead(examined) => describe_failures(examined),
        Reason::FrameworksNotReadYet(frameworks) => describe_unread(frameworks),
        Reason::LoadedLater(framework, names) => {
            format!("o {} busca depois: {}", framework.name(), show_names(names))
        }
        Reason::FailedOnTheServer(framework, names) => format!(
            "o {} não conseguiu calcular: {}",
            framework.name(),
            show_names(names)
        ),
        Reason::MissingEnd => LOOKS_CUT.to_owned(),
        Reason::JsonInTextNotRead(framework, closed_texts) => {
            describe_closed_texts(*framework, closed_texts)
        }
        Reason::TooManyFindings(framework) => describe_too_many_findings(*framework),
        Reason::JsonNotRead(failure) => format!("o JSON não foi lido ({})", describe(*failure)),
        Reason::BodyLost => "o corpo se perdeu, e o arquivo mostra que havia um".to_owned(),
        Reason::BodyTooLarge => format!("o corpo passa de {LARGEST_PAGE_IN_MEBIBYTES} MiB"),
        Reason::BodyInInvalidBase64 => "o corpo está num base64 inválido".to_owned(),
        Reason::FormatNotReadYet(format) => describe_format(*format),
    }
}

fn describe_format(format: UnreadFormat) -> String {
    match format {
        UnreadFormat::Framework(framework) => describe_unread(&[framework]),
        UnreadFormat::LivewireUpdate => {
            "o update do Livewire ainda não é lido por esta versão".to_owned()
        }
        UnreadFormat::JsonLines => "o JSON por linha ainda não é lido por esta versão".to_owned(),
    }
}

fn describe_failures(examined: &FrameworkInPage) -> String {
    let failures: Vec<_> = examined
        .payloads
        .iter()
        .filter_map(|payload| payload.as_ref().err())
        .collect();
    let mut reasons = Vec::new();
    for reason in failures.iter().map(|failure| describe(**failure)) {
        if !reasons.contains(&reason) {
            reasons.push(reason);
        }
    }
    format!(
        "{} de {} do {} não {} ({})",
        failures.len(),
        count(examined.payloads.len(), "payload", "payloads"),
        examined.framework.name(),
        if failures.len() == 1 {
            "foi lido"
        } else {
            "foram lidos"
        },
        reasons.join(", "),
    )
}

fn describe_too_many_findings(framework: Option<Framework>) -> String {
    format!(
        "{} repete demais os mesmos dados, e só os primeiros achados saíram",
        name_who_sent(framework)
    )
}

fn name_who_sent(framework: Option<Framework>) -> String {
    framework.map_or("a resposta".to_owned(), |framework| {
        format!("o {}", framework.name())
    })
}

fn describe_closed_texts(framework: Option<Framework>, closed_texts: &ClosedTexts) -> String {
    let who = name_who_sent(framework);
    let others = match closed_texts.count - 1 {
        0 => String::new(),
        others => format!(" e em mais {}", count(others, "texto", "textos")),
    };
    let failures: Vec<_> = closed_texts
        .failures
        .iter()
        .copied()
        .map(describe)
        .collect();
    format!(
        "{who} guarda em {}{others} um JSON que não foi lido ({})",
        show_path(closed_texts.first.as_deref()),
        failures.join(", "),
    )
}

fn describe_unread(frameworks: &[UnreadFramework]) -> String {
    let names: Vec<_> = frameworks
        .iter()
        .map(|framework| framework.name())
        .collect();
    let are_many = names.len() > 1;
    let listed = match names.as_slice() {
        [others @ .., last] if are_many => format!("{} e {last}", others.join(", ")),
        only => only.concat(),
    };
    let not_yet = if are_many { "são lidos" } else { "é lido" };
    format!("{listed} ainda não {not_yet} por esta versão")
}

fn show_names(names: &BTreeSet<String>) -> String {
    let shown: Vec<_> = names
        .iter()
        .take(MOST_NAMES_SHOWN)
        .map(|name| escape_what_the_terminal_would_obey(name))
        .map(|name| {
            let is_too_long = name.len() > MOST_BYTES_OF_A_NAME_SHOWN;
            if name == HIDDEN_NAME || name.trim().is_empty() || is_too_long {
                "(nome omitido)".to_owned()
            } else {
                name
            }
        })
        .collect();
    let more = match names.len() - shown.len() {
        0 => String::new(),
        hidden => format!(" e mais {hidden}"),
    };
    format!("{}{more}", shown.join(", "))
}

fn describe(failure: Unreadable) -> &'static str {
    match failure {
        Unreadable::CutShort => "cortado",
        Unreadable::InvalidJson => "JSON inválido",
        Unreadable::UnexpectedShape => "forma inesperada",
        Unreadable::TooLarge => "grande demais",
        Unreadable::TooDeep => "aninhado demais",
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use hydraleak::examination::EndOfThePage;
    use hydraleak::extraction::LeftOut;
    use hydraleak::findings::{FindingsKept, PageSearch};
    use serde_json::json;

    use super::*;

    fn write_a_finding_at_the_root(format: OutputFormat) -> String {
        let rules = Rules::of_the_project().unwrap();
        let content = json!("ana@loja.exemplo");
        let found =
            PageSearch::new((&rules).into(), content.to_string().len()).find_in(&content, &[]);
        let examination = Examination::Recognized {
            read: vec![FrameworkInPage {
                framework: Framework::Inertia,
                payloads: vec![found],
                left_out: LeftOut::default(),
                closed_texts: ClosedTexts::default(),
                findings_kept: FindingsKept::All,
            }],
            unread: Vec::new(),
            end: EndOfThePage::Found,
        };
        let mut results = Vec::new();
        Report::new(&mut results, format, Unit::Page, &rules)
            .add(&Source::from(Path::new("a.html")), &examination)
            .unwrap();
        String::from_utf8(results).unwrap()
    }

    #[test]
    fn a_finding_without_any_key_says_that_it_is_at_the_root() {
        assert_eq!(
            write_a_finding_at_the_root(OutputFormat::Text),
            "medium  email-value          Inertia  a.html  (raiz)\n"
        );
        assert!(write_a_finding_at_the_root(OutputFormat::Jsonl).contains(r#""key_path":"""#));
    }

    #[test]
    fn the_message_of_too_many_findings_says_what_repeats_the_data() {
        assert_eq!(
            [None, Some(Framework::Nuxt)].map(describe_too_many_findings),
            [
                "a resposta repete demais os mesmos dados, e só os primeiros achados saíram",
                "o Nuxt repete demais os mesmos dados, e só os primeiros achados saíram",
            ]
        );
    }
}
