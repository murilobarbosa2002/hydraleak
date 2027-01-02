#![forbid(
    clippy::dbg_macro,
    clippy::disallowed_methods,
    clippy::disallowed_types,
    clippy::print_stderr,
    clippy::print_stdout,
    reason = "a biblioteca só tem regras: disco, tela, ambiente, relógio e rede ficam em src/bin/hydraleak"
)]

pub mod address;
mod annotations_in_names;
mod cpf;
mod data_in_names;
mod devalue;
pub mod examination;
pub mod extraction;
pub mod findings;
pub mod found_value;
pub mod framework;
pub mod har;
mod html_pieces;
mod inertia;
mod javascript_literal;
pub mod json_in_text;
mod json_reader;
mod key_words;
pub mod later_data;
mod livewire;
pub mod lost_bodies;
pub mod media_type;
mod next_pages_router;
mod nuxt;
pub mod outcome;
mod parameters_in_names;
pub mod places;
pub mod response;
pub mod rules;
mod scripts_without_spaces;
mod sveltekit;
mod text_of_the_screen;
mod unread_answers;
pub mod unread_framework;
mod value_pattern;
pub mod visible_text;
mod whole_field;
