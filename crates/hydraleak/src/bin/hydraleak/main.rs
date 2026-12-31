mod cli;
mod joined_lines;
mod json_lines;
mod navigation;
mod reading;
mod report;
mod shown_value;
mod source;

use std::env;
use std::io::{self, BufWriter, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::Parser;
use hydraleak::examination::examine_page;
use hydraleak::findings::Wanted;
use hydraleak::found_value::Values;
use hydraleak::rules::Rules;

use crate::cli::{Cli, OutputFormat};
use crate::navigation::examine_navigation;
use crate::reading::read_page;
use crate::report::{Report, Unit, say_if_someone_listens};
use crate::source::{Files, Source};

const EXAMINATION_FAILED: u8 = 2;
const INVALID_ARGUMENT: &str = "erro: argumento inválido; as opções estão em hydraleak --help\n\
    uma página salva entra com --html, e uma navegação gravada, com --har; \
    a lista de URLs ainda não é lida";
const HELP_IS_NOT_ALONE: &str = "erro: --help e --version só valem sozinhos\n\
    se um arquivo tem um nome como -V.html, escreva ./-V.html";
const NOTHING_TO_EXAMINE: &str =
    "erro: diga o que examinar, como em hydraleak --html conta.html ou hydraleak --har sessao.har";
const PAGES_AND_NAVIGATIONS: &str = "erro: --html e --har não vão no mesmo comando";
const URL_INSTEAD_OF_A_FILE: &str =
    "erro: --html recebe um arquivo, e não uma URL; salve a página antes, com o curl";
const URL_INSTEAD_OF_A_HAR: &str =
    "erro: --har recebe um arquivo, e não uma URL; grave a navegação antes, com o navegador";
const VALUES_ARE_SHOWN: &str = "aviso: o resultado traz os valores achados, que podem ser dado de terceiro; \
    guarde-o como a própria página";

fn main() -> ExitCode {
    let Cli {
        html: pages,
        har: navigations,
        format,
        show_values,
    } = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(error) if error.use_stderr() => return refuse(INVALID_ARGUMENT),
        Err(error) if is_alone(&["-h", "--help", "-V", "--version"]) => error.exit(),
        Err(_) => return refuse(HELP_IS_NOT_ALONE),
    };
    match (pages.as_slice(), navigations.as_slice()) {
        ([], []) => return refuse(NOTHING_TO_EXAMINE),
        ([_, ..], [_, ..]) => return refuse(PAGES_AND_NAVIGATIONS),
        (pages, []) if pages.iter().any(|page| is_url(page)) => {
            return refuse(URL_INSTEAD_OF_A_FILE);
        }
        ([], navigations) if navigations.iter().any(|file| is_url(file)) => {
            return refuse(URL_INSTEAD_OF_A_HAR);
        }
        (_, []) | ([], _) => {}
    }
    match Rules::of_the_project() {
        Ok(rules) => {
            let values = if show_values {
                say_if_someone_listens(VALUES_ARE_SHOWN);
                Values::Kept
            } else {
                Values::LeftOut
            };
            let wanted = Wanted {
                rules: &rules,
                values,
            };
            examine(&pages, &navigations, format, wanted)
        }
        Err(problem) => refuse(&format!(
            "erro: as regras deste programa têm um defeito: {problem:?}"
        )),
    }
}

fn is_alone(options: &[&str]) -> bool {
    let arguments: Vec<_> = env::args_os().skip(1).collect();
    matches!(arguments.as_slice(), [only] if options.iter().any(|option| only == option))
}

fn refuse(message: &str) -> ExitCode {
    say_if_someone_listens(message);
    ExitCode::from(EXAMINATION_FAILED)
}

fn is_url(page: &Path) -> bool {
    page.to_string_lossy().contains("://")
}

fn examine(
    pages: &[PathBuf],
    navigations: &[PathBuf],
    format: OutputFormat,
    wanted: Wanted,
) -> ExitCode {
    let unit = if navigations.is_empty() {
        Unit::Page
    } else {
        Unit::Response
    };
    let mut report = Report::new(
        BufWriter::new(io::stdout().lock()),
        format,
        unit,
        wanted.rules,
    );
    let files = match navigations {
        [] | [_] => Files::One,
        [_, _, ..] => Files::Many,
    };
    let written = pages
        .iter()
        .try_for_each(|page| examine_a_page(page, &mut report, wanted))
        .and_then(|()| {
            navigations
                .iter()
                .try_for_each(|file| examine_navigation(file, files, &mut report, wanted))
        })
        .and_then(|()| report.finish());
    if let Err(error) = written {
        if error.kind() != ErrorKind::BrokenPipe {
            say_if_someone_listens(&format!("erro: o resultado não pôde ser escrito: {error}"));
        }
        return report.exit_code_when_cut();
    }
    report.exit_code()
}

fn examine_a_page<W: Write>(page: &Path, report: &mut Report<W>, wanted: Wanted) -> io::Result<()> {
    let source = Source::from(page);
    match read_page(page) {
        Ok(bytes) => report.add(&source, &examine_page(&bytes, wanted)),
        Err(problem) => report.add_unread_file(&source, &problem),
    }
}
