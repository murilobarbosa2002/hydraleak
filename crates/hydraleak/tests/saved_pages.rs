use std::fs;
use std::io::{ErrorKind, Read};
use std::net::TcpListener;
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::process::{self, Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use assert_cmd::cargo_bin_cmd;

const CLEAN: &str = r#"<script data-page="app" type="application/json">{"component":"A","props":{}}</script></html>"#;
const LEAK: &str = r#"<script data-page="app" type="application/json">{"component":"A","props":{"password":"valor-ficticio"}}</script></html>"#;
const CUT: &str = r#"<script data-page="app" type="application/json">{"component":"A","props":{"a":"valor-ficticio"#;

const MOST_TIME: Duration = Duration::from_secs(60);

struct Answer {
    code: Option<i32>,
    results: String,
    messages: String,
}

struct Folder(PathBuf);

impl Deref for Folder {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.0
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn folder_of(test: &str) -> Folder {
    let of_this_run = format!("{test}-{}", process::id());
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(of_this_run);
    fs::create_dir_all(&folder).unwrap();
    Folder(folder)
}

fn folder_with(test: &str, pages: &[(&str, &[u8])]) -> Folder {
    let folder = folder_of(test);
    for (name, page) in pages {
        fs::write(folder.join(name), page).unwrap();
    }
    folder
}

fn examine_with_input(folder: &Path, pages: &[&str], input: &[u8]) -> Answer {
    let start = Instant::now();
    let output = cargo_bin_cmd!("hydraleak")
        .current_dir(folder)
        .arg("--html")
        .args(pages)
        .write_stdin(input)
        .timeout(MOST_TIME)
        .output()
        .unwrap();
    assert!(
        start.elapsed() < MOST_TIME,
        "o programa passou do limite de tempo do teste, de {MOST_TIME:?}"
    );
    Answer {
        code: output.status.code(),
        results: String::from_utf8(output.stdout).unwrap(),
        messages: String::from_utf8(output.stderr).unwrap(),
    }
}

fn examine(folder: &Path, pages: &[&str]) -> Answer {
    examine_with_input(folder, pages, b"")
}

fn lab_pages() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/inertia")
}

#[test]
fn the_leaky_pages_show_where_the_data_is_and_never_the_data() {
    let answer = examine(
        &lab_pages(),
        &["adapter-2-leaky.html", "adapter-3-leaky.html"],
    );
    assert_eq!(answer.code, Some(1));
    assert_eq!(answer.messages, "");
    assert_eq!(
        answer.results,
        "\
medium  cpf-value            Inertia  adapter-2-leaky.html  props.orders[0].customer.document
medium  email-value          Inertia  adapter-2-leaky.html  props.orders[0].customer.email
low     admin-flag           Inertia  adapter-2-leaky.html  props.orders[0].customer.is_admin
high    password             Inertia  adapter-2-leaky.html  props.orders[0].customer.password
high    password-hash-value  Inertia  adapter-2-leaky.html  props.orders[0].customer.password
high    access-token         Inertia  adapter-2-leaky.html  props.orders[0].customer.remember_token
medium  cpf-value            Inertia  adapter-2-leaky.html  props.user.document
medium  email-value          Inertia  adapter-2-leaky.html  props.user.email
high    password             Inertia  adapter-2-leaky.html  props.user.password
high    password-hash-value  Inertia  adapter-2-leaky.html  props.user.password
high    access-token         Inertia  adapter-2-leaky.html  props.user.remember_token
medium  cpf-value            Inertia  adapter-3-leaky.html  props.orders[0].customer.document
medium  email-value          Inertia  adapter-3-leaky.html  props.orders[0].customer.email
low     admin-flag           Inertia  adapter-3-leaky.html  props.orders[0].customer.is_admin
high    password             Inertia  adapter-3-leaky.html  props.orders[0].customer.password
high    password-hash-value  Inertia  adapter-3-leaky.html  props.orders[0].customer.password
high    access-token         Inertia  adapter-3-leaky.html  props.orders[0].customer.remember_token
medium  cpf-value            Inertia  adapter-3-leaky.html  props.user.document
medium  email-value          Inertia  adapter-3-leaky.html  props.user.email
high    password             Inertia  adapter-3-leaky.html  props.user.password
high    password-hash-value  Inertia  adapter-3-leaky.html  props.user.password
high    access-token         Inertia  adapter-3-leaky.html  props.user.remember_token
2 páginas: 2 lidas, 0 em parte, 0 não lidas, 0 sem framework conhecido. 22 achados: 12 high, 8 medium, 2 low
"
    );
}

#[test]
fn the_safe_pages_have_no_findings_and_nothing_to_say() {
    let answer = examine(
        &lab_pages(),
        &["adapter-2-safe.html", "adapter-3-safe.html"],
    );
    assert_eq!(answer.code, Some(0));
    assert_eq!(answer.messages, "");
    assert_eq!(
        answer.results,
        "2 páginas: 2 lidas, 0 em parte, 0 não lidas, 0 sem framework conhecido. 0 achados\n"
    );
}

#[test]
fn the_last_line_counts_each_severity() {
    let page = LEAK.replace(r#""props":{"#, r#""props":{"token":"a1","cpf":"a1","#);
    let folder = folder_with("severities", &[("a.html", page.as_bytes())]);
    let answer = examine(&folder, &["a.html"]);
    assert!(
        answer
            .results
            .starts_with("medium  cpf                  Inertia  a.html  props.cpf\n")
    );
    assert!(answer.results.ends_with(
        "\n1 página: 1 lida, 0 em parte, 0 não lidas, 0 sem framework conhecido. 3 achados: 1 high, 2 medium\n"
    ));
}

#[test]
fn a_page_that_was_not_read_gives_2_even_beside_a_clean_one() {
    let huge = vec![b' '; 50 * 1024 * 1024 + 1];
    let two = [CLEAN, CUT].concat();
    let folder = folder_with(
        "unread",
        &[
            ("clean.html", CLEAN.as_bytes()),
            ("cut.html", CUT.as_bytes()),
            ("two.html", two.as_bytes()),
            ("empty.html", b""),
            ("gzip.html", b"\x1f\x8b\x08\0\0\0\0\0"),
            ("huge.html", &huge),
        ],
    );
    fs::create_dir(folder.join("pages")).unwrap();
    for (page, message) in [
        (
            "cut.html",
            "não lida: cut.html: 1 de 1 payload do Inertia não foi lido (cortado)\n",
        ),
        (
            "two.html",
            "não lida: two.html: 1 de 2 payloads do Inertia não foi lido (cortado)\n",
        ),
        ("empty.html", "não lida: empty.html: o arquivo está vazio\n"),
        (
            "gzip.html",
            "não lida: gzip.html: nenhum framework foi reconhecido, e há bytes que não são texto em UTF-8; se a página veio comprimida, salve-a com curl --compressed\n",
        ),
        (
            "huge.html",
            "não lida: huge.html: o arquivo passa de 50 MiB\n",
        ),
        (
            "pages",
            "não lida: pages: é uma pasta; passe os arquivos dela\n",
        ),
        (
            "absent.html",
            "não lida: absent.html: o arquivo não existe\n",
        ),
        (
            "*.htm",
            "não lida: *.htm: o arquivo não existe; o terminal não trocou o * pelos nomes dos arquivos\n",
        ),
    ] {
        for pages in [[page, "clean.html"], ["clean.html", page]] {
            let answer = examine(&folder, &pages);
            assert_eq!(answer.messages, message);
            assert_eq!(answer.code, Some(2), "{page}");
            assert_eq!(
                answer.results,
                "2 páginas: 1 lida, 0 em parte, 1 não lida, 0 sem framework conhecido. 0 achados\n",
                "{page}"
            );
        }
    }
}

#[test]
fn a_finding_wins_over_a_page_that_was_not_read() {
    let folder = folder_with(
        "finding-wins",
        &[("leak.html", LEAK.as_bytes()), ("empty.html", b"")],
    );
    for pages in [["leak.html", "empty.html"], ["empty.html", "leak.html"]] {
        let answer = examine(&folder, &pages);
        assert_eq!(answer.code, Some(1));
        assert_eq!(
            answer.messages,
            "não lida: empty.html: o arquivo está vazio\n"
        );
        assert_eq!(answer.results.lines().count(), 2);
    }
}

#[test]
fn a_file_of_exactly_fifty_mebibytes_does_not_pass_the_limit() {
    let spaces = vec![b' '; 50 * 1024 * 1024];
    let folder = folder_with("fifty", &[("a.html", &spaces)]);
    assert_eq!(
        examine(&folder, &["a.html"]).messages,
        "não lida: a.html: o arquivo está vazio\n"
    );
}

#[test]
fn a_page_without_a_known_framework_only_gives_2_when_no_other_was_read() {
    let folder = folder_with(
        "unknown",
        &[
            ("clean.html", CLEAN.as_bytes()),
            ("other.html", b"<p>oi</p></html>"),
        ],
    );
    let alone = examine(&folder, &["other.html"]);
    assert_eq!(alone.code, Some(2));
    assert_eq!(alone.messages, "sem framework conhecido: other.html\n");
    assert_eq!(
        alone.results,
        "1 página: 0 lidas, 0 em parte, 0 não lidas, 1 sem framework conhecido. 0 achados\n"
    );
    let beside = examine(&folder, &["other.html", "clean.html"]);
    assert_eq!(beside.code, Some(0));
    assert_eq!(beside.messages, "sem framework conhecido: other.html\n");
}

#[test]
fn a_page_cut_before_the_data_is_never_a_clean_page() {
    let whole = fs::read_to_string(lab_pages().join("adapter-3-leaky.html")).unwrap();
    let start = &whole[..whole.find("<script data-page").unwrap()];
    let folder = folder_with(
        "cut-before",
        &[
            ("clean.html", CLEAN.as_bytes()),
            ("cut.html", start.as_bytes()),
        ],
    );
    for pages in [["cut.html", "clean.html"], ["clean.html", "cut.html"]] {
        let answer = examine(&folder, &pages);
        assert_eq!(answer.code, Some(2));
        assert_eq!(
            answer.messages,
            "não lida: cut.html: nenhum framework foi reconhecido, e a página parece cortada, porque não tem </html>\n"
        );
        assert_eq!(
            answer.results,
            "2 páginas: 1 lida, 0 em parte, 1 não lida, 0 sem framework conhecido. 0 achados\n"
        );
    }
}

#[test]
fn a_page_cut_after_the_first_data_is_examined_in_part() {
    let lab = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata");
    for page in [
        "inertia/adapter-3-safe.html",
        "livewire/livewire-3-safe.html",
        "next-pages-router/next-16-safe.html",
        "nuxt/nuxt-4-safe.html",
    ] {
        let whole = fs::read_to_string(lab.join(page)).unwrap();
        let start = &whole[..whole.find("</html").unwrap()];
        let folder = folder_with(
            "cut-after",
            &[
                ("clean.html", CLEAN.as_bytes()),
                ("cut.html", start.as_bytes()),
            ],
        );
        for pages in [["cut.html", "clean.html"], ["clean.html", "cut.html"]] {
            let answer = examine(&folder, &pages);
            assert_eq!(answer.code, Some(2), "{page}");
            assert_eq!(
                answer.messages,
                "examinada em parte: cut.html: a página parece cortada, porque não tem </html>\n"
            );
            assert_eq!(
                answer.results,
                "2 páginas: 1 lida, 1 em parte, 0 não lidas, 0 sem framework conhecido. 0 achados\n"
            );
        }
    }
}

#[test]
fn a_cut_page_keeps_its_findings_and_says_first_what_is_loaded_later() {
    let later = with_names_for_later(LEAK, &["orders".to_owned()]).replace("</html>", "");
    let folder = folder_with("cut-and-later", &[("a.html", later.as_bytes())]);
    let answer = examine(&folder, &["a.html"]);
    assert_eq!(answer.code, Some(1));
    assert_eq!(
        answer.messages,
        "examinada em parte: a.html: o Inertia busca depois: orders; a página parece cortada, porque não tem </html>\n"
    );
    assert!(answer.results.contains("a.html  props.password\n"));
}

#[test]
fn a_known_framework_that_is_not_read_yet_is_never_a_clean_page() {
    let angular = br#"<script id="ng-state" type="application/json">{"a":1}</script>"#;
    let two = br#"<div wire:initial-data="{}"></div><script>window.__NUXT__={}</script>"#;
    let folder = folder_with(
        "known",
        &[
            ("clean.html", CLEAN.as_bytes()),
            ("angular.html", angular),
            ("two.html", two),
        ],
    );
    for (page, message) in [
        (
            "angular.html",
            "não lida: angular.html: Angular ainda não é lido por esta versão\n",
        ),
        (
            "two.html",
            "não lida: two.html: Nuxt (payload em JavaScript) e Livewire (2 ou anterior) ainda não são lidos por esta versão\n",
        ),
    ] {
        let answer = examine(&folder, &["clean.html", page]);
        assert_eq!(answer.messages, message);
        assert_eq!(answer.code, Some(2));
        assert_eq!(
            answer.results,
            "2 páginas: 1 lida, 0 em parte, 1 não lida, 0 sem framework conhecido. 0 achados\n"
        );
    }
}

#[test]
fn a_page_with_inertia_and_another_framework_is_only_read_in_part() {
    let angular =
        r#"<script id="ng-state" type="application/json">{"password":"valor-ficticio"}</script>"#;
    let (clean, leak) = ([CLEAN, angular].concat(), [LEAK, angular].concat());
    let cut = [angular, CUT].concat();
    let folder = folder_with(
        "in-part",
        &[
            ("clean.html", clean.as_bytes()),
            ("leak.html", leak.as_bytes()),
            ("cut.html", cut.as_bytes()),
        ],
    );
    let answer = examine(&folder, &["clean.html"]);
    assert_eq!(answer.code, Some(2));
    assert_eq!(
        answer.messages,
        "não lida: clean.html: Angular ainda não é lido por esta versão\n"
    );
    let answer = examine(&folder, &["leak.html"]);
    assert_eq!(answer.code, Some(1));
    assert_eq!(
        answer.messages,
        "não lida: leak.html: Angular ainda não é lido por esta versão\n"
    );
    assert!(
        answer
            .results
            .starts_with("high    password             Inertia  leak.html  props.password\n")
    );
    assert!(
        answer
            .results
            .contains("1 página: 0 lidas, 0 em parte, 1 não lida,")
    );
    assert_eq!(
        examine(&folder, &["cut.html"]).messages,
        "não lida: cut.html: 1 de 1 payload do Inertia não foi lido (cortado); Angular ainda não é lido por esta versão\n"
    );
}

#[test]
fn the_pages_of_the_lab_that_leave_data_for_later_are_examined_in_part() {
    let pages = [
        "adapter-2-deferred-safe.html",
        "adapter-3-deferred-safe.html",
    ];
    let answer = examine(&lab_pages(), &pages);
    assert_eq!(answer.code, Some(2));
    assert_eq!(
        answer.messages,
        "examinada em parte: adapter-2-deferred-safe.html: o Inertia busca depois: orders, stats
examinada em parte: adapter-3-deferred-safe.html: o Inertia busca depois: orders, stats
"
    );
    assert_eq!(
        answer.results,
        "2 páginas: 0 lidas, 2 em parte, 0 não lidas, 0 sem framework conhecido. 0 achados\n"
    );
}

#[test]
fn a_component_of_livewire_that_loads_later_is_examined_in_part() {
    let lab = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/livewire");
    for version in ["livewire-3", "livewire-4"] {
        let (safe, leaky) = (
            format!("{version}-lazy-safe.html"),
            format!("{version}-lazy-leaky.html"),
        );
        let answer = examine(&lab, &[&safe]);
        assert_eq!(answer.code, Some(2));
        assert_eq!(
            answer.messages,
            format!("examinada em parte: {safe}: o Livewire busca depois: lazy-orders\n")
        );
        let answer = examine(&lab, &[&leaky]);
        assert_eq!(answer.code, Some(1));
        assert!(answer.results.contains(&format!(
            "high    password             Livewire #2  {leaky}  data.forMount.customer.password\n"
        )));
    }
}

#[test]
fn a_page_with_inertia_and_livewire_has_both_read() {
    let livewire = r#"<div wire:snapshot="{&quot;data&quot;:{&quot;password&quot;:&quot;valor-ficticio&quot;},&quot;memo&quot;:{&quot;name&quot;:&quot;a&quot;}}"></div>"#;
    let folder = folder_with(
        "inertia-and-livewire",
        &[("a.html", [LEAK, livewire].concat().as_bytes())],
    );
    let answer = examine(&folder, &["a.html"]);
    assert_eq!(answer.messages, "");
    assert_eq!(
        answer.results,
        "high    password             Inertia  a.html  props.password\n\
         high    password             Livewire  a.html  data.password\n\
         1 página: 1 lida, 0 em parte, 0 não lidas, 0 sem framework conhecido. 2 achados: 2 high\n"
    );
}

#[test]
fn a_page_of_next_that_waits_for_the_data_is_examined_in_part() {
    let waiting =
        fs::read_to_string(lab_pages().join("../next-pages-router/next-16-fallback-safe.html"))
            .unwrap();
    let leak = waiting.replace(
        r#""props":{"#,
        r#""props":{"session":{"accessToken":"a1"},"#,
    );
    let folder = folder_with(
        "next-waiting",
        &[
            ("clean.html", CLEAN.as_bytes()),
            ("waiting.html", waiting.as_bytes()),
            ("leak.html", leak.as_bytes()),
        ],
    );
    for pages in [
        ["clean.html", "waiting.html"],
        ["waiting.html", "clean.html"],
    ] {
        let answer = examine(&folder, &pages);
        assert_eq!(answer.code, Some(2));
        assert_eq!(
            answer.messages,
            "examinada em parte: waiting.html: o Next.js (Pages Router) busca depois: pageProps\n"
        );
        assert_eq!(
            answer.results,
            "2 páginas: 1 lida, 1 em parte, 0 não lidas, 0 sem framework conhecido. 0 achados\n"
        );
    }
    let answer = examine(&folder, &["leak.html"]);
    assert_eq!(answer.code, Some(1));
    assert_eq!(
        answer.results,
        "high    access-token         Next.js (Pages Router)  leak.html  props.session.accessToken
1 página: 0 lidas, 1 em parte, 0 não lidas, 0 sem framework conhecido. 1 achado: 1 high
"
    );
}

fn with_names_for_later(page: &str, names: &[String]) -> String {
    let names = serde_json::to_string(names).unwrap();
    page.replace(
        r#""props""#,
        &format!(r#""deferredProps":{{"default":{names}}},"props""#),
    )
}

#[test]
fn a_page_examined_in_part_gives_2_even_beside_a_clean_one() {
    let later = with_names_for_later(CLEAN, &["orders".to_owned()]);
    let folder = folder_with(
        "later-beside-clean",
        &[
            ("clean.html", CLEAN.as_bytes()),
            ("later.html", later.as_bytes()),
        ],
    );
    for pages in [["clean.html", "later.html"], ["later.html", "clean.html"]] {
        let answer = examine(&folder, &pages);
        assert_eq!(answer.code, Some(2));
        assert_eq!(
            answer.messages,
            "examinada em parte: later.html: o Inertia busca depois: orders\n"
        );
        assert_eq!(
            answer.results,
            "2 páginas: 1 lida, 1 em parte, 0 não lidas, 0 sem framework conhecido. 0 achados\n"
        );
    }
}

#[test]
fn a_finding_wins_over_the_data_left_for_later() {
    let page = with_names_for_later(LEAK, &["orders".to_owned()]);
    let folder = folder_with("later-and-finding", &[("a.html", page.as_bytes())]);
    let answer = examine(&folder, &["a.html"]);
    assert_eq!(answer.code, Some(1));
    assert_eq!(
        answer.messages,
        "examinada em parte: a.html: o Inertia busca depois: orders\n"
    );
    assert_eq!(
        answer.results,
        "high    password             Inertia  a.html  props.password
1 página: 0 lidas, 1 em parte, 0 não lidas, 0 sem framework conhecido. 1 achado: 1 high
"
    );
}

#[test]
fn what_was_not_read_wins_over_the_data_left_for_later() {
    let later = with_names_for_later(CLEAN, &["orders".to_owned()]);
    let cut = [later.as_str(), CUT].concat();
    let angular = [later.as_str(), r#"<script id="ng-state">{}</script>"#].concat();
    let folder = folder_with(
        "later-and-unread",
        &[
            ("cut.html", cut.as_bytes()),
            ("angular.html", angular.as_bytes()),
        ],
    );
    for (page, message) in [
        (
            "cut.html",
            "não lida: cut.html: 1 de 2 payloads do Inertia não foi lido (cortado); o Inertia busca depois: orders\n",
        ),
        (
            "angular.html",
            "não lida: angular.html: Angular ainda não é lido por esta versão; o Inertia busca depois: orders\n",
        ),
    ] {
        let answer = examine(&folder, &[page]);
        assert_eq!(answer.code, Some(2));
        assert_eq!(answer.messages, message);
        assert_eq!(
            answer.results,
            "1 página: 0 lidas, 0 em parte, 1 não lida, 0 sem framework conhecido. 0 achados\n"
        );
    }
}

#[test]
fn a_page_of_nuxt_that_only_has_the_address_of_the_data_is_examined_in_part() {
    let lab = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/nuxt");
    let pages = ["nuxt-3-cached-safe.html", "nuxt-4-cached-safe.html"];
    let answer = examine(&lab, &pages);
    assert_eq!(answer.code, Some(2));
    assert_eq!(
        answer.messages,
        "examinada em parte: nuxt-3-cached-safe.html: o Nuxt busca depois: /cached-account/_payload.json
examinada em parte: nuxt-4-cached-safe.html: o Nuxt busca depois: /cached-account/_payload.json
"
    );
    let safe = fs::read_to_string(lab.join(pages[0])).unwrap();
    let with_a_leak = safe.replace(r#""state":1"#, r#""state":9"#).replace(
        "]</script></body>",
        r#",{"$stoken":10},"a1"]</script></body>"#,
    );
    assert_ne!(safe, with_a_leak);
    let folder = folder_with("nuxt-in-part", &[("a.html", with_a_leak.as_bytes())]);
    let answer = examine(&folder, &["a.html"]);
    assert_eq!(answer.code, Some(1));
    assert_eq!(
        answer.messages,
        "examinada em parte: a.html: o Nuxt busca depois: /cached-account/_payload.json\n"
    );
    assert!(answer.results.contains("  Nuxt  a.html  state.token\n"));
}

#[test]
fn a_part_of_a_page_of_nuxt_that_was_not_read_does_not_hide_the_findings() {
    let page =
        r#"<script id="__NUXT_DATA__">[{"data":1,"state":99},{"password":2},"a1"]</script></html>"#;
    let folder = folder_with("nuxt-cut", &[("a.html", page.as_bytes())]);
    let answer = examine(&folder, &["a.html"]);
    assert_eq!(answer.code, Some(1));
    assert_eq!(
        answer.messages,
        "não lida: a.html: 1 de 2 payloads do Nuxt não foi lido (forma inesperada)\n"
    );
    assert!(
        answer
            .results
            .contains("  Nuxt #1  a.html  data.password\n")
    );
}

fn with_names_that_failed(page: &str, names: &[String]) -> String {
    let names = serde_json::to_string(names).unwrap();
    page.replace(r#""props""#, &format!(r#""rescuedProps":{names},"props""#))
}

#[test]
fn a_page_with_data_that_failed_on_the_server_is_examined_in_part() {
    let failed = with_names_that_failed(CLEAN, &["stats".to_owned(), "orders".to_owned()]);
    let both = with_names_for_later(&failed, &["user.permissions".to_owned()]);
    let cut = [both.as_str(), CUT].concat();
    let leak = with_names_that_failed(LEAK, &["orders".to_owned()]);
    let none = with_names_that_failed(CLEAN, &[]);
    let folder = folder_with(
        "failed-on-the-server",
        &[
            ("failed.html", failed.as_bytes()),
            ("both.html", both.as_bytes()),
            ("cut.html", cut.as_bytes()),
            ("leak.html", leak.as_bytes()),
            ("none.html", none.as_bytes()),
        ],
    );
    for (page, message, code) in [
        (
            "failed.html",
            "examinada em parte: failed.html: o Inertia não conseguiu calcular: orders, stats\n",
            2,
        ),
        (
            "both.html",
            "examinada em parte: both.html: o Inertia busca depois: user.permissions; o Inertia não conseguiu calcular: orders, stats\n",
            2,
        ),
        (
            "cut.html",
            "não lida: cut.html: 1 de 2 payloads do Inertia não foi lido (cortado); o Inertia busca depois: user.permissions; o Inertia não conseguiu calcular: orders, stats\n",
            2,
        ),
        (
            "leak.html",
            "examinada em parte: leak.html: o Inertia não conseguiu calcular: orders\n",
            1,
        ),
        ("none.html", "", 0),
    ] {
        let answer = examine(&folder, &[page]);
        assert_eq!(answer.messages, message);
        assert_eq!(answer.code, Some(code), "{page}");
    }
    assert_eq!(
        examine(&folder, &["none.html", "failed.html"]).results,
        "2 páginas: 1 lida, 1 em parte, 0 não lidas, 0 sem framework conhecido. 0 achados\n"
    );
}

#[test]
fn the_names_for_later_neither_command_nor_flood_the_terminal() {
    let numbered = |count: usize| -> Vec<String> {
        (0..count).map(|number| format!("n{number:03}")).collect()
    };
    let first_ten = "n000, n001, n002, n003, n004, n005, n006, n007, n008, n009";
    for (names, shown) in [
        (
            vec!["\u{1b}[2K\nlida".to_owned()],
            r"\u{1b}[2K\u{a}lida".to_owned(),
        ),
        (vec!["a".repeat(500)], "a".repeat(500)),
        (vec!["a".repeat(501)], "(nome omitido)".to_owned()),
        (vec!["ã".repeat(250)], "ã".repeat(250)),
        (vec!["ã".repeat(251)], "(nome omitido)".to_owned()),
        (vec![String::new()], "(nome omitido)".to_owned()),
        (
            vec!["  ".to_owned(), "b".to_owned()],
            "(nome omitido), b".to_owned(),
        ),
        (
            vec!["users.ana@loja.exemplo.permissions".to_owned()],
            "users.ana@loja.exemplo.permissions".to_owned(),
        ),
        (numbered(10), first_ten.to_owned()),
        (numbered(11), format!("{first_ten} e mais 1")),
        (numbered(1000), format!("{first_ten} e mais 990")),
    ] {
        let later = with_names_for_later(CLEAN, &names);
        let failed = with_names_that_failed(CLEAN, &names);
        let folder = folder_with(
            "later-names",
            &[("a.html", later.as_bytes()), ("b.html", failed.as_bytes())],
        );
        assert_eq!(
            examine(&folder, &["a.html", "b.html"]).messages,
            format!(
                "examinada em parte: a.html: o Inertia busca depois: {shown}
examinada em parte: b.html: o Inertia não conseguiu calcular: {shown}
"
            )
        );
    }
}

#[test]
fn the_payload_has_a_number_when_the_page_has_more_than_one() {
    let page = [CUT, "</script>", LEAK].concat();
    let folder = folder_with("numbers", &[("a.html", page.as_bytes())]);
    let answer = examine(&folder, &["a.html"]);
    assert_eq!(answer.code, Some(1));
    assert!(
        answer
            .results
            .starts_with("high    password             Inertia #2  a.html  props.password\n")
    );
    assert!(answer.results.contains("1 não lida,"));
    assert_eq!(answer.messages.lines().count(), 1);
}

#[test]
fn each_reason_is_said_once_for_all_the_payloads_that_failed() {
    let bad = LEAK.replace(r#""props""#, "props");
    let page = [bad.as_str(), &bad, CLEAN, CUT].concat();
    let folder = folder_with("reasons", &[("a.html", page.as_bytes())]);
    assert_eq!(
        examine(&folder, &["a.html"]).messages,
        "não lida: a.html: 3 de 4 payloads do Inertia não foram lidos (JSON inválido, cortado)\n"
    );
}

#[test]
fn the_findings_of_a_page_come_out_before_the_next_page_is_read() {
    let folder = folder_with("streaming", &[("leak.html", LEAK.as_bytes())]);
    let mut program = Command::new(env!("CARGO_BIN_EXE_hydraleak"))
        .current_dir(&*folder)
        .args(["--html", "leak.html", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut results = program.stdout.take().unwrap();
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut first_letter = [0];
        results.read_exact(&mut first_letter).unwrap();
        sender.send(first_letter).unwrap();
    });
    let before_the_next_page = receiver.recv_timeout(Duration::from_secs(20));
    drop(program.stdin.take());
    assert_eq!(before_the_next_page, Ok(*b"h"));
    assert_eq!(program.wait().unwrap().code(), Some(1));
}

#[test]
fn the_page_can_come_from_the_standard_input() {
    let folder = folder_of("input");
    let answer = examine_with_input(&folder, &["-"], LEAK.as_bytes());
    assert_eq!(answer.code, Some(1));
    assert!(
        answer.results.starts_with(
            "high    password             Inertia  (entrada padrão)  props.password\n"
        )
    );
    let twice = examine_with_input(&folder, &["-", "-"], CLEAN.as_bytes());
    assert_eq!(twice.code, Some(2));
    assert_eq!(
        twice.messages,
        "não lida: (entrada padrão): o arquivo está vazio\n"
    );
}

#[test]
fn the_name_of_a_group_of_deferred_data_is_not_a_finding() {
    let page = br#"<script data-page="app" type="application/json">{"component":"A","props":{"user":{"name":"Ana"}},"deferredProps":{"password":["orders"],"token":["stats"]}}</script>"#;
    let folder = folder_with("deferred-group", &[("a.html", page)]);
    let answer = examine(&folder, &["a.html"]);
    assert_eq!(
        answer.results,
        "1 página: 0 lidas, 1 em parte, 0 não lidas, 0 sem framework conhecido. 0 achados\n"
    );
}

#[test]
fn a_drawing_without_a_closing_tag_does_not_hide_a_leak() {
    let page = format!("<svg><title>Loja</svg>{LEAK}</html>");
    let folder = folder_with(
        "open-drawing",
        &[("a.html", page.as_bytes()), ("b.html", CLEAN.as_bytes())],
    );
    let answer = examine(&folder, &["a.html", "b.html"]);
    assert_eq!(answer.code, Some(1));
    assert_eq!(
        answer.results,
        "high    password             Inertia  a.html  props.password\n\
         2 páginas: 2 lidas, 0 em parte, 0 não lidas, 0 sem framework conhecido. 1 achado: 1 high\n"
    );
}

#[test]
fn a_drawing_made_to_be_slow_is_read_in_time() {
    let same_tag = "<script></a>".repeat(30_000);
    let other_tags: Vec<_> = (0..30_000).map(|n| format!("<a{n}></b>")).collect();
    let pages =
        [same_tag, other_tags.concat()].map(|tags| format!("<svg>{tags}</svg>{LEAK}</html>"));
    let folder = folder_with(
        "slow-drawing",
        &[
            ("a.html", pages[0].as_bytes()),
            ("b.html", pages[1].as_bytes()),
        ],
    );
    let answer = examine(&folder, &["a.html", "b.html"]);
    assert_eq!(
        answer.results,
        "high    password             Inertia  a.html  props.password\n\
         high    password             Inertia  b.html  props.password\n\
         2 páginas: 2 lidas, 0 em parte, 0 não lidas, 0 sem framework conhecido. 2 achados: 2 high\n"
    );
}

#[test]
fn a_finding_without_a_path_says_so() {
    let page = LEAK.replace(
        r#""props":{"#,
        &format!(r#""props":{{"{}":{{"token":"a1"}},"#, "k".repeat(20_000)),
    );
    let folder = folder_with("without-path", &[("a.html", page.as_bytes())]);
    let answer = examine(&folder, &["a.html"]);
    assert!(
        answer
            .results
            .starts_with("medium  token                Inertia  a.html  (caminho omitido)\n")
    );
    assert!(answer.results.contains("a.html  props.password\n"));
}

#[test]
fn the_name_of_the_file_only_loses_what_the_terminal_would_obey() {
    let names = [
        "relatório 1.html",
        "relato\u{301}rio.html",
        "d'água.html",
        "a\u{202e}lmth.html",
        "a\u{200b}b.html",
    ];
    let folder = folder_of("names");
    for (name, shown) in names.into_iter().zip([
        "relatório 1.html",
        "relato\u{301}rio.html",
        "d'água.html",
        r"a\u{202e}lmth.html",
        r"a\u{200b}b.html",
    ]) {
        assert_eq!(
            examine(&folder, &[name]).messages,
            format!("não lida: {shown}: o arquivo não existe\n")
        );
    }
    let nested = Path::new("pasta").join("a.html");
    let nested = nested.to_str().unwrap();
    assert_eq!(
        examine(&folder, &[nested]).messages,
        format!("não lida: {nested}: o arquivo não existe\n")
    );
}

#[test]
fn nothing_the_page_cites_is_requested() {
    let server = TcpListener::bind("127.0.0.1:0").unwrap();
    server.set_nonblocking(true).unwrap();
    let address = format!("http://{}/dados.json", server.local_addr().unwrap());
    let page = format!(
        r#"<link rel="preload" href="{address}"><script src="{address}"></script>{}"#,
        LEAK.replace(
            r#""props""#,
            &format!(r#""url":"{address}","deferredProps":{{"default":["orders"]}},"props""#)
        )
    );
    let nuxt = format!(
        r#"<script id="__NUXT_DATA__" data-src="{address}">[{{"state":1}},{{"password":2}},"a1"]</script></html>"#
    );
    let folder = folder_with(
        "network",
        &[("a.html", page.as_bytes()), ("b.html", nuxt.as_bytes())],
    );
    for page in ["a.html", "b.html"] {
        assert_eq!(examine(&folder, &[page]).code, Some(1), "{page}");
    }
    assert_eq!(server.accept().unwrap_err().kind(), ErrorKind::WouldBlock);
}

#[test]
fn a_closed_output_stops_the_program_without_a_panic() {
    let many = vec![r#"{"password":"a1"}"#; 50_000].join(",");
    let page = LEAK.replace(r#""props":{"#, &format!(r#""props":{{"a":[{many}],"#));
    let folder = folder_with("closed", &[("a.html", page.as_bytes())]);
    let mut program = Command::new(env!("CARGO_BIN_EXE_hydraleak"))
        .current_dir(&*folder)
        .args(["--html", "a.html"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    drop(program.stdout.take());
    let mut messages = String::new();
    program
        .stderr
        .take()
        .unwrap()
        .read_to_string(&mut messages)
        .unwrap();
    assert_eq!(program.wait().unwrap().code(), Some(1));
    assert_eq!(messages, "");
}

#[cfg(target_os = "linux")]
#[test]
fn a_full_disk_is_said_and_is_never_a_clean_page() {
    let folder = folder_with(
        "full",
        &[
            ("clean.html", CLEAN.as_bytes()),
            ("leak.html", LEAK.as_bytes()),
        ],
    );
    for (page, code) in [("clean.html", 2), ("leak.html", 1)] {
        let output = Command::new(env!("CARGO_BIN_EXE_hydraleak"))
            .current_dir(&*folder)
            .args(["--html", page])
            .stdout(fs::File::options().write(true).open("/dev/full").unwrap())
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(code));
        let messages = String::from_utf8(output.stderr).unwrap();
        assert!(
            messages.starts_with("erro: o resultado não pôde ser escrito"),
            "{messages}"
        );
    }
}
