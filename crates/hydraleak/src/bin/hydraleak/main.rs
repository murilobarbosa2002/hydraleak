mod cli;

use std::process::ExitCode;

use clap::Parser;

use crate::cli::Cli;

const WRONG_USAGE: u8 = 2;

fn main() -> ExitCode {
    if let Err(error) = Cli::try_parse() {
        if error.use_stderr() {
            eprintln!(
                "erro: argumento inválido; as opções estão em hydraleak --help\n\
                 as URLs vão entrar pela entrada padrão, e não como argumento, quando o hydraleak \
                 examinar páginas"
            );
            return ExitCode::from(WRONG_USAGE);
        }
        error.exit();
    }
    eprintln!(
        "erro: o hydraleak ainda não examina páginas; por enquanto só existem --help e --version"
    );
    ExitCode::FAILURE
}
