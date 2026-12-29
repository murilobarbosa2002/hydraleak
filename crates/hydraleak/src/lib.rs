#![forbid(
    clippy::dbg_macro,
    clippy::disallowed_methods,
    clippy::disallowed_types,
    clippy::print_stderr,
    clippy::print_stdout,
    reason = "a biblioteca só tem regras: disco, tela, ambiente, relógio e rede ficam em src/bin/hydraleak"
)]

mod cpf;
pub mod examination;
pub mod extraction;
pub mod findings;
pub mod framework;
mod html_pieces;
mod inertia;
mod json_reader;
mod key_words;
mod livewire;
mod next_pages_router;
pub mod places;
pub mod rules;
pub mod unread_framework;
mod value_pattern;
pub mod visible_text;
