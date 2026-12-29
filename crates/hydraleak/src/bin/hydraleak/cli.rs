use std::path::PathBuf;

use clap::{Arg, ArgAction, Parser, ValueEnum};

#[derive(Parser)]
#[command(
    name = "hydraleak",
    version,
    about = "Acha dado sensível exposto nos payloads de hidratação de páginas web",
    override_usage = "hydraleak --html <ARQUIVO>...",
    help_template = "{about}\n\nUso: {usage}\n\nOpções:\n{options}\n",
    disable_help_flag = true,
    disable_version_flag = true,
    arg = Arg::new("help").short('h').long("help").action(ArgAction::Help).help("Mostra esta ajuda"),
    arg = Arg::new("version").short('V').long("version").action(ArgAction::Version).help("Mostra a versão")
)]
pub struct Cli {
    #[arg(
        long,
        value_name = "ARQUIVO",
        num_args = 1..,
        help = "Examina páginas salvas, sem usar a rede; - é a entrada padrão"
    )]
    pub html: Vec<PathBuf>,

    #[arg(
        long,
        value_name = "FORMATO",
        value_enum,
        default_value_t = OutputFormat::Text,
        hide_default_value = true,
        hide_possible_values = true,
        help = "Escolhe a saída: text, para ler, ou jsonl, para outro programa"
    )]
    pub format: OutputFormat,
}

#[derive(Clone, Copy, ValueEnum)]
pub enum OutputFormat {
    Text,
    Jsonl,
}
