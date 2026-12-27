mod cli;

use std::process::ExitCode;

use clap::Parser;

use crate::cli::Cli;

fn main() -> ExitCode {
    Cli::parse();
    eprintln!(
        "erro: o hydraleak ainda não examina páginas; por enquanto só existem --help e --version"
    );
    ExitCode::FAILURE
}
