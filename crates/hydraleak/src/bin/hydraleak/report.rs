use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use hydraleak::examination::{Examination, FrameworkInPage};
use hydraleak::extraction::{HIDDEN_NAME, Unreadable};
use hydraleak::findings::{Finding, PATH_OF_THE_ROOT};
use hydraleak::outcome::{Outcome, Reason, Status};
use hydraleak::rules::{Rules, Severity};
use hydraleak::unread_framework::UnreadFramework;
use hydraleak::visible_text::escape_what_the_terminal_would_obey;

use crate::EXAMINATION_FAILED;
use crate::cli::OutputFormat;
use crate::json_lines::{self, Cause, Line, name_of};
use crate::reading::{LARGEST_PAGE_IN_MEBIBYTES, STANDARD_INPUT, UnreadFile};

const LONGEST_SEVERITY: usize = "medium".len();
const MOST_NAMES_SHOWN: usize = 10;
const MOST_BYTES_OF_A_NAME_SHOWN: usize = 500;
const LOOKS_CUT: &str = "a página parece cortada, porque não tem </html>";
const NOT_TEXT: &str = "nenhum framework foi reconhecido, e há bytes que não são texto em UTF-8; \
    se a página veio comprimida, salve-a com curl --compressed";

pub struct Source<'s> {
    pub name: Cow<'s, str>,
    pub shown: String,
}

impl<'s> From<&'s Path> for Source<'s> {
    fn from(file: &'s Path) -> Self {
        let name = file.to_string_lossy();
        let shown = if file.as_os_str() == STANDARD_INPUT {
            "(entrada padrão)".to_owned()
        } else {
            escape_what_the_terminal_would_obey(&name)
        };
        Self { name, shown }
    }
}

pub struct Report<W> {
    results: W,
    format: OutputFormat,
    longest_rule: usize,
    pages: BTreeMap<Status, usize>,
    findings: BTreeMap<Severity, usize>,
}

impl<W: Write> Report<W> {
    pub fn new(results: W, format: OutputFormat, rules: &Rules) -> Self {
        Self {
            results,
            format,
            longest_rule: rules.longest_id(),
            pages: BTreeMap::new(),
            findings: BTreeMap::new(),
        }
    }

    pub fn add(&mut self, source: &Source, examination: &Examination) -> io::Result<()> {
        let Outcome { status, reasons } = Outcome::of(examination);
        let sentences: Vec<_> = reasons.iter().map(describe_reason).collect();
        say_what_happened(source, status, &sentences);
        match examination {
            Examination::Empty
            | Examination::NotText
            | Examination::LooksCut
            | Examination::UnknownFramework => {}
            Examination::Recognized { read, .. } => {
                for framework in read {
                    self.write_findings(source, framework)?;
                }
            }
        }
        let causes: Vec<_> = reasons.iter().flat_map(Cause::all_of).collect();
        self.finish_page(source, status, &causes)
    }

    pub fn add_unread_file(&mut self, source: &Source, problem: &UnreadFile) -> io::Result<()> {
        say_what_happened(source, Status::Unread, &[describe_unread_file(problem)]);
        self.finish_page(source, Status::Unread, &[problem.into()])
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
            }
            .write_to(&mut self.results)?,
        }
        self.results.flush()
    }

    fn write_the_count(&mut self) -> io::Result<()> {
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
            count(self.pages.values().sum(), "página", "páginas"),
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

    fn write_findings(&mut self, source: &Source, examined: &FrameworkInPage) -> io::Result<()> {
        for (findings, payload) in examined.payloads.iter().zip(1..) {
            let mut framework = examined.framework.name().to_owned();
            if examined.payloads.len() > 1 {
                framework = format!("{framework} #{payload}");
            }
            for finding in findings.iter().flatten() {
                *self.findings.entry(finding.rule.severity).or_default() += 1;
                match self.format {
                    OutputFormat::Text => {
                        self.write_text_line(&source.shown, &framework, finding)?;
                    }
                    OutputFormat::Jsonl => Line::Finding {
                        source: &source.name,
                        framework: examined.framework.id(),
                        payload,
                        rule: &finding.rule.id,
                        severity: finding.rule.severity.name(),
                        key_path: finding.path.as_deref(),
                    }
                    .write_to(&mut self.results)?,
                }
            }
        }
        Ok(())
    }

    fn write_text_line(
        &mut self,
        page: &str,
        framework: &str,
        finding: &Finding,
    ) -> io::Result<()> {
        writeln!(
            self.results,
            "{:<LONGEST_SEVERITY$}  {:<rule_width$}  {framework}  {page}  {}",
            finding.rule.severity.name(),
            finding.rule.id,
            show_path(finding),
            rule_width = self.longest_rule,
        )
    }
}

fn say_what_happened(source: &Source, status: Status, reasons: &[String]) {
    let what_happened = match status {
        Status::Read => return,
        Status::InPart => "examinada em parte",
        Status::Unread => "não lida",
        Status::UnknownFramework => "sem framework conhecido",
    };
    let parts: Vec<_> = [what_happened, &source.shown]
        .into_iter()
        .map(str::to_owned)
        .chain((!reasons.is_empty()).then(|| reasons.join("; ")))
        .collect();
    say_if_someone_listens(&parts.join(": "));
}

fn show_path<'f>(finding: &'f Finding) -> &'f str {
    match finding.path.as_deref() {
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
        UnreadFile::TooLarge => format!("o arquivo passa de {LARGEST_PAGE_IN_MEBIBYTES} MiB"),
        UnreadFile::Failed(error) => format!("o arquivo não pôde ser lido: {error}"),
    }
}

fn describe_reason(reason: &Reason) -> String {
    match reason {
        Reason::Empty => "o arquivo está vazio".to_owned(),
        Reason::NotText => NOT_TEXT.to_owned(),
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
    use hydraleak::examination::EndOfThePage;
    use hydraleak::extraction::LeftOut;
    use hydraleak::findings::PageSearch;
    use hydraleak::framework::Framework;
    use serde_json::json;

    use super::*;

    fn write_a_finding_at_the_root(format: OutputFormat) -> String {
        let rules = Rules::of_the_project().unwrap();
        let found = PageSearch::new(&rules).find_in(&json!("ana@loja.exemplo"), &[]);
        let examination = Examination::Recognized {
            read: vec![FrameworkInPage {
                framework: Framework::Inertia,
                payloads: vec![found],
                left_out: LeftOut::default(),
            }],
            unread: Vec::new(),
            end: EndOfThePage::Found,
        };
        let mut results = Vec::new();
        Report::new(&mut results, format, &rules)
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
}
