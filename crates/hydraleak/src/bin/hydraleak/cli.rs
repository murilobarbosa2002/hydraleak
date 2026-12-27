use clap::{Arg, ArgAction, Parser};

#[derive(Parser)]
#[command(
    name = "hydraleak",
    version,
    about = "Acha dado sensível exposto nos payloads de hidratação de páginas web",
    help_template = "{about}\n\nUso: {usage}\n\nOpções:\n{options}\n",
    disable_help_flag = true,
    disable_version_flag = true,
    arg = Arg::new("help").short('h').long("help").action(ArgAction::Help).help("Mostra esta ajuda"),
    arg = Arg::new("version").short('V').long("version").action(ArgAction::Version).help("Mostra a versão")
)]
pub struct Cli {}
