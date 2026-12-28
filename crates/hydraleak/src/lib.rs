#![forbid(
    clippy::dbg_macro,
    clippy::disallowed_methods,
    clippy::disallowed_types,
    clippy::print_stderr,
    clippy::print_stdout,
    reason = "a biblioteca só tem regras: disco, tela, ambiente, relógio e rede ficam em src/bin/hydraleak"
)]

pub mod extraction;
pub mod framework;
mod inertia;
pub mod places;
