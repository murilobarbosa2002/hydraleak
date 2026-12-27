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
            predicate::str::starts_with("Acha dado sensível exposto")
                .and(predicate::str::contains("\nUso: hydraleak"))
                .and(predicate::str::contains("\nOpções:\n"))
                .and(predicate::str::contains("Mostra esta ajuda"))
                .and(predicate::str::contains("Mostra a versão")),
        )
        .stderr("");
}

#[test]
fn without_options_it_says_it_does_not_examine_pages_yet_and_fails() {
    cargo_bin_cmd!("hydraleak")
        .assert()
        .code(1)
        .stdout("")
        .stderr(predicate::str::starts_with(
            "erro: o hydraleak ainda não examina páginas",
        ));
}
