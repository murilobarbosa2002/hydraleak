use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use hydraleak::examination::{EndOfThePage, Examination, FrameworkInPage};
use hydraleak::extraction::{LeftOut, Unreadable};
use hydraleak::findings::Finding;
use hydraleak::rules::{Rules, Severity};
use hydraleak::unread_framework::UnreadFramework;
use hydraleak::visible_text::escape_what_the_terminal_would_obey;

use crate::EXAMINATION_FAILED;
use crate::reading::STANDARD_INPUT;

const LONGEST_SEVERITY: usize = "medium".len();
const MOST_NAMES_SHOWN: usize = 10;
const MOST_BYTES_OF_A_NAME_SHOWN: usize = 500;
const LOOKS_CUT: &str = "a página parece cortada, porque não tem </html>";
const NOT_TEXT: &str = "nenhum framework foi reconhecido, e há bytes que não são texto em UTF-8; \
    se a página veio comprimida, salve-a com curl --compressed";

pub struct Report<W> {
    results: W,
    longest_rule: usize,
    read: usize,
    in_part: usize,
    unread: usize,
    unknown: usize,
    findings: BTreeMap<Severity, usize>,
}

impl<W: Write> Report<W> {
    pub fn new(results: W, rules: &Rules) -> Self {
        Self {
            results,
            longest_rule: rules.longest_id(),
            read: 0,
            in_part: 0,
            unread: 0,
            unknown: 0,
            findings: BTreeMap::new(),
        }
    }

    pub fn add(&mut self, page: &Path, examination: &Examination) -> io::Result<()> {
        match examination {
            Examination::Empty => self.add_unread(page, "o arquivo está vazio"),
            Examination::NotText => self.add_unread(page, NOT_TEXT),
            Examination::LooksCut => {
                self.add_unread(
                    page,
                    &format!("nenhum framework foi reconhecido, e {LOOKS_CUT}"),
                );
            }
            Examination::UnknownFramework => {
                self.unknown += 1;
                say_if_someone_listens(&format!("sem framework conhecido: {}", show_name(page)));
            }
            Examination::Recognized { read, unread, end } => {
                let mut left_out: Vec<_> = read.iter().flat_map(describe_left_out).collect();
                let mut reasons: Vec<_> = read
                    .iter()
                    .filter_map(describe_failures)
                    .chain(describe_unread(unread))
                    .collect();
                if reasons.is_empty() {
                    left_out.extend(describe_a_missing_end(*end));
                    self.add_read(page, &left_out);
                } else {
                    reasons.extend(left_out);
                    self.add_unread(page, &reasons.join("; "));
                }
                for framework in read {
                    self.write_findings(page, framework)?;
                }
                self.results.flush()?;
            }
        }
        Ok(())
    }

    pub fn add_unread(&mut self, page: &Path, reason: &str) {
        self.unread += 1;
        say_if_someone_listens(&format!("não lida: {}: {reason}", show_name(page)));
    }

    fn add_read(&mut self, page: &Path, left_out: &[String]) {
        if left_out.is_empty() {
            self.read += 1;
            return;
        }
        self.in_part += 1;
        say_if_someone_listens(&format!(
            "examinada em parte: {}: {}",
            show_name(page),
            left_out.join("; ")
        ));
    }

    pub fn finish(&mut self) -> io::Result<()> {
        let pages = self.read + self.in_part + self.unread + self.unknown;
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
            count(pages, "página", "páginas"),
            count(self.read, "lida", "lidas"),
            self.in_part,
            count(self.unread, "não lida", "não lidas"),
            self.unknown,
            count(findings, "achado", "achados"),
        )?;
        self.results.flush()
    }

    pub fn exit_code(&self) -> ExitCode {
        if self.count_findings() == 0 && self.in_part + self.unread == 0 && self.read > 0 {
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

    fn write_findings(&mut self, page: &Path, examined: &FrameworkInPage) -> io::Result<()> {
        let page = show_name(page);
        for (position, findings) in examined.payloads.iter().enumerate() {
            let framework = if examined.payloads.len() == 1 {
                examined.framework.name().to_owned()
            } else {
                format!("{} #{}", examined.framework.name(), position + 1)
            };
            for finding in findings.iter().flatten() {
                self.write_finding(&page, &framework, finding)?;
            }
        }
        Ok(())
    }

    fn write_finding(&mut self, page: &str, framework: &str, finding: &Finding) -> io::Result<()> {
        let severity = finding.rule.severity;
        *self.findings.entry(severity).or_default() += 1;
        writeln!(
            self.results,
            "{:<LONGEST_SEVERITY$}  {:<rule_width$}  {framework}  {page}  {}",
            severity.name(),
            finding.rule.id,
            finding.path.as_deref().unwrap_or("(caminho omitido)"),
            rule_width = self.longest_rule,
        )
    }
}

pub fn say_if_someone_listens(message: &str) {
    writeln!(io::stderr(), "{message}").ok();
}

fn show_name(page: &Path) -> String {
    if page.as_os_str() == STANDARD_INPUT {
        return "(entrada padrão)".to_owned();
    }
    escape_what_the_terminal_would_obey(&page.to_string_lossy())
}

fn count(number: usize, one: &str, many: &str) -> String {
    format!("{number} {}", if number == 1 { one } else { many })
}

fn describe_failures(examined: &FrameworkInPage) -> Option<String> {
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
    (!failures.is_empty()).then(|| {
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
    })
}

fn describe_unread(frameworks: &[UnreadFramework]) -> Option<String> {
    let names: Vec<_> = frameworks
        .iter()
        .map(|framework| framework.name())
        .collect();
    let (last, others) = names.split_last()?;
    Some(if others.is_empty() {
        format!("{last} ainda não é lido por esta versão")
    } else {
        format!(
            "{} e {last} ainda não são lidos por esta versão",
            others.join(", ")
        )
    })
}

fn describe_left_out(examined: &FrameworkInPage) -> impl Iterator<Item = String> {
    let framework = examined.framework.name();
    let LeftOut {
        asked_for_later,
        failed_on_the_server,
    } = &examined.left_out;
    [
        ("busca depois", asked_for_later),
        ("não conseguiu calcular", failed_on_the_server),
    ]
    .into_iter()
    .filter(|(_, names)| !names.is_empty())
    .map(move |(what_happened, names)| {
        format!("o {framework} {what_happened}: {}", show_names(names))
    })
}

fn describe_a_missing_end(end: EndOfThePage) -> Option<String> {
    match end {
        EndOfThePage::Found => None,
        EndOfThePage::Missing => Some(LOOKS_CUT.to_owned()),
    }
}

fn show_names(names: &BTreeSet<String>) -> String {
    let shown: Vec<_> = names
        .iter()
        .take(MOST_NAMES_SHOWN)
        .map(|name| escape_what_the_terminal_would_obey(name))
        .map(|name| {
            if name.trim().is_empty() || name.len() > MOST_BYTES_OF_A_NAME_SHOWN {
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
