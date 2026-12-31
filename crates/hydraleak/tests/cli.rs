use assert_cmd::cargo_bin_cmd;
use predicates::prelude::*;

#[test]
fn version_shows_the_name_and_the_package_version() {
    cargo_bin_cmd!("hydraleak")
        .arg("--version")
        .assert()
        .success()
        .stdout(format!("hydraleak {}\n", env!("CARGO_PKG_VERSION")))
        .stderr("");
}

#[test]
fn help_is_in_portuguese() {
    cargo_bin_cmd!("hydraleak")
        .arg("--help")
        .assert()
        .success()
        .stdout(
            predicate::str::starts_with("Acha dado sensível no que o servidor manda ao navegador")
                .and(predicate::str::contains(
                    "\nUso: hydraleak --html <ARQUIVO>...\n     hydraleak --har <ARQUIVO>...\n",
                ))
                .and(predicate::str::contains("\nOpções:\n"))
                .and(predicate::str::contains("sem usar a rede"))
                .and(predicate::str::contains("--format <FORMATO>"))
                .and(predicate::str::contains("--show-values"))
                .and(predicate::str::contains("possible values").not())
                .and(predicate::str::contains("default").not())
                .and(predicate::str::contains("Mostra esta ajuda"))
                .and(predicate::str::contains("Mostra a versão")),
        )
        .stderr("");
}

#[test]
fn the_short_help_is_the_long_one() {
    let long_help = cargo_bin_cmd!("hydraleak").arg("--help").output().unwrap();
    cargo_bin_cmd!("hydraleak")
        .arg("-h")
        .assert()
        .success()
        .stdout(long_help.stdout)
        .stderr("");
}

#[test]
fn the_short_version_is_the_long_one() {
    cargo_bin_cmd!("hydraleak")
        .arg("-V")
        .assert()
        .success()
        .stdout(format!("hydraleak {}\n", env!("CARGO_PKG_VERSION")))
        .stderr("");
}

#[test]
fn help_and_version_only_work_alone() {
    for arguments in [
        ["--html", "conta.html", "-V.html"].as_slice(),
        &["--html", "conta.html", "--help"],
        &["-h", "-V"],
        &["-V.html"],
        &["-help"],
    ] {
        cargo_bin_cmd!("hydraleak")
            .args(arguments)
            .assert()
            .code(2)
            .stdout("")
            .stderr(predicate::str::starts_with(
                "erro: --help e --version só valem sozinhos",
            ));
    }
}

#[test]
fn an_invalid_argument_is_refused_without_repeating_what_was_typed() {
    for arguments in [
        ["https://loja.exemplo/conta?token=ficticio"].as_slice(),
        &["--token=ficticio"],
        &["--help=ficticio"],
        &["--html"],
        &["--har"],
        &["--html", "https://loja.exemplo/conta?token=ficticio"],
        &["--html=HTTP://loja.exemplo/conta?token=ficticio"],
        &["--html", "conta.html", "--har", "ficticio.har"],
        &["--har", "ficticio.har", "--html", "conta.html"],
        &["--html", "conta.html", "--format", "ficticio"],
        &["--html", "conta.html", "--format"],
        &["--html", "conta.html", "--format", "wlbr"],
        &["--html", "conta.html", "--format", "JSONL"],
        &[
            "--html",
            "conta.html",
            "--format",
            "text",
            "--format",
            "jsonl",
        ],
        &["--format", "jsonl"],
        &["--show-values"],
        &["--show-values=ficticio", "--html", "conta.html"],
        &[
            "--html",
            "conta.html",
            "https://loja.exemplo/conta?token=ficticio",
        ],
    ] {
        cargo_bin_cmd!("hydraleak")
            .args(arguments)
            .assert()
            .code(2)
            .stdout("")
            .stderr(
                predicate::str::starts_with("erro: ")
                    .and(predicate::str::contains("--html"))
                    .and(predicate::str::contains("ficticio").not())
                    .and(predicate::str::contains("loja.exemplo").not()),
            );
    }
}

#[test]
fn an_address_instead_of_a_navigation_is_refused_without_repeating_it() {
    for arguments in [
        ["--har", "https://loja.exemplo/conta?token=ficticio"].as_slice(),
        &["--har", "a.har", "HTTP://loja.exemplo/conta?token=ficticio"],
    ] {
        cargo_bin_cmd!("hydraleak")
            .args(arguments)
            .assert()
            .code(2)
            .stdout("")
            .stderr(
                predicate::str::starts_with("erro: ")
                    .and(predicate::str::contains("--har"))
                    .and(predicate::str::contains("ficticio").not()),
            );
    }
}

#[test]
fn without_options_it_says_how_to_examine_a_page() {
    cargo_bin_cmd!("hydraleak")
        .assert()
        .code(2)
        .stdout("")
        .stderr(
            predicate::str::starts_with("erro: ")
                .and(predicate::str::contains("--html conta.html"))
                .and(predicate::str::contains("--har sessao.har")),
        );
}
