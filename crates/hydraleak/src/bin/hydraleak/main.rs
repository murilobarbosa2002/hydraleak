mod cli;
mod json_lines;
mod reading;
mod report;

use std::env;
use std::io::{self, BufWriter, ErrorKind};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::Parser;
use hydraleak::examination::examine_page;
use hydraleak::rules::Rules;

use crate::cli::{Cli, OutputFormat};
use crate::reading::read_page;
use crate::report::{Report, Source, say_if_someone_listens};

const EXAMINATION_FAILED: u8 = 2;
const INVALID_ARGUMENT: &str = "erro: argumento inválido; as opções estão em hydraleak --help\n\
    uma página salva entra com --html; a lista de URLs ainda não é lida";
const HELP_IS_NOT_ALONE: &str = "erro: --help e --version só valem sozinhos\n\
    se um arquivo tem um nome como -V.html, escreva ./-V.html";
const NOTHING_TO_EXAMINE: &str =
    "erro: diga que página examinar, como em hydraleak --html conta.html";
const URL_INSTEAD_OF_A_FILE: &str =
    "erro: --html recebe um arquivo, e não uma URL; salve a página antes, com o curl";

fn main() -> ExitCode {
    let Cli {
        html: pages,
        format,
    } = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(error) if error.use_stderr() => return refuse(INVALID_ARGUMENT),
        Err(error) if is_alone(&["-h", "--help", "-V", "--version"]) => error.exit(),
        Err(_) => return refuse(HELP_IS_NOT_ALONE),
    };
    if pages.is_empty() {
        return refuse(NOTHING_TO_EXAMINE);
    }
    if pages.iter().any(|page| is_url(page)) {
        return refuse(URL_INSTEAD_OF_A_FILE);
    }
    match Rules::of_the_project() {
        Ok(rules) => examine(&pages, format, &rules),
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

fn examine(pages: &[PathBuf], format: OutputFormat, rules: &Rules) -> ExitCode {
    let mut report = Report::new(BufWriter::new(io::stdout().lock()), format, rules);
    let written = pages
        .iter()
        .try_for_each(|page| {
            let source = Source::from(page.as_path());
            match read_page(page) {
                Ok(bytes) => report.add(&source, &examine_page(&bytes, rules)),
                Err(problem) => report.add_unread_file(&source, &problem),
            }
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
