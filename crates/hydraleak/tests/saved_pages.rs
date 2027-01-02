mod running;

use std::fs;
use std::io::{ErrorKind, Read};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use serde_json::{Value, json};

use running::{Answer, folder_of, folder_with, read_json_lines, run};

const CLEAN: &str = r#"<script data-page="app" type="application/json">{"component":"A","props":{}}</script></html>"#;
const LEAK: &str = r#"<script data-page="app" type="application/json">{"component":"A","props":{"password":"valor-ficticio"}}</script></html>"#;
const CUT: &str = r#"<script data-page="app" type="application/json">{"component":"A","props":{"a":"valor-ficticio"#;

fn examine_with_input(folder: &Path, pages: &[&str], input: &[u8]) -> Answer {
    run(folder, &[&["--html"], pages].concat(), input)
}

fn examine(folder: &Path, pages: &[&str]) -> Answer {
    examine_with_input(folder, pages, b"")
}

fn examine_as_json_lines(folder: &Path, pages: &[&str]) -> Answer {
    run(
        folder,
        &[&["--format", "jsonl", "--html"], pages].concat(),
        b"",
    )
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
        "adapter-3-nested-deferred-safe.html",
    ];
    let answer = examine(&lab_pages(), &pages);
    assert_eq!(answer.code, Some(2));
    assert_eq!(
        answer.messages,
        "examinada em parte: adapter-2-deferred-safe.html: o Inertia busca depois: orders, stats
examinada em parte: adapter-3-deferred-safe.html: o Inertia busca depois: orders, stats
examinada em parte: adapter-3-nested-deferred-safe.html: o Inertia busca depois: auth.notes
"
    );
    assert_eq!(
        answer.results,
        "3 páginas: 0 lidas, 3 em parte, 0 não lidas, 0 sem framework conhecido. 0 achados\n"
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

#[test]
fn data_in_a_json_kept_as_a_text_is_found_in_the_page_of_each_framework() {
    let user = json!({"password": "a1"}).to_string();
    let of_urql =
        json!({"props": {"pageProps": {"urqlState": {"7": {"data": user}}}}, "page": "/"});
    let with_urql =
        format!(r#"<script id="__NEXT_DATA__" type="application/json">{of_urql}</script></html>"#);
    let inertia = CLEAN.replace(
        "\"props\":{}",
        &json!({"meta": user})
            .to_string()
            .replacen('{', "\"props\":{", 1),
    );
    let snapshot =
        json!({"data": {"meta": user}, "memo": {"id": "a", "name": "a"}, "checksum": "a"});
    let livewire = format!(
        r#"<div wire:snapshot="{}"></div></html>"#,
        snapshot.to_string().replace('"', "&quot;")
    );
    let nuxt = format!(
        r#"<script type="application/json" data-nuxt-data="a">{}</script><script>window.__NUXT__={{}};window.__NUXT__.config={{public:{{}}}}</script></html>"#,
        json!([{"data": 1}, {"a": 2}, {"meta": 3}, user])
    );
    for (name, page, path) in [
        (
            "next",
            &with_urql,
            "props.pageProps.urqlState[\"7\"].data.password",
        ),
        ("inertia", &inertia, "props.meta.password"),
        ("livewire", &livewire, "data.meta.password"),
        ("nuxt", &nuxt, "data.a.meta.password"),
    ] {
        let folder = folder_with(
            &format!("json-in-text-{name}"),
            &[("a.html", page.as_bytes())],
        );
        let answer = examine_as_json_lines(&folder, &["a.html"]);
        assert_eq!(answer.messages, "", "{name}");
        let lines = read_json_lines(&answer.results);
        assert_eq!(lines.len(), 3, "{name}: {}", answer.results);
        assert_eq!(lines[0]["key_path"], path, "{name}");
        assert_eq!(lines[1]["status"], "read", "{name}");
    }
}

#[test]
fn a_text_kept_by_nuxt_that_was_not_read_is_said_once() {
    let cut = r#"{"user":{"password":"a1""#;
    let error = json!([{"error": 1}, {"data": 2}, cut]);
    let component = json!([
        {"data": 1}, {"card": 2}, ["Island", 3], {"params": 4}, {"props": 5}, cut
    ]);
    for (name, list, path) in [
        ("error", error, "error.data"),
        ("component", component, "data.card.params.props"),
    ] {
        let page = format!(r#"<script id="__NUXT_DATA__">{list}</script></html>"#);
        let folder = folder_with(
            &format!("nuxt-closed-{name}"),
            &[("a.html", page.as_bytes())],
        );
        let answer = examine(&folder, &["a.html"]);
        assert_eq!(
            answer.messages,
            format!(
                "examinada em parte: a.html: o Nuxt guarda em {path} um JSON que não foi lido (cortado)\n"
            )
        );
        assert_eq!(answer.code, Some(2), "{name}");
    }
}

#[test]
fn many_texts_that_were_not_read_are_said_in_one_sentence() {
    let page = |props: &Value| {
        format!(
            r#"<script data-page="app" type="application/json">{{"component":"A","props":{props}}}</script></html>"#
        )
    };
    let some = page(&json!({"a": "{\"b", "c": ["[\"d", "{\"e\":\"\\ud83d\"}"]}));
    let without_a_path = page(&json!({"k".repeat(11_000): "{\"b"}));
    let folder = folder_with(
        "closed-texts",
        &[
            ("some.html", some.as_bytes()),
            ("without-a-path.html", without_a_path.as_bytes()),
        ],
    );
    let answer = examine(&folder, &["some.html", "without-a-path.html"]);
    assert_eq!(
        answer.messages,
        "\
examinada em parte: some.html: o Inertia guarda em props.a e em mais 2 textos um JSON que não foi lido (cortado, JSON inválido)
examinada em parte: without-a-path.html: o Inertia guarda em (caminho omitido) um JSON que não foi lido (cortado)
"
    );
    assert_eq!(answer.code, Some(2));
    let answer = examine_as_json_lines(&folder, &["some.html"]);
    assert_eq!(
        read_json_lines(&answer.results)[0]["reasons"],
        json!([{
            "code": "json-in-text-not-read",
            "framework": "inertia",
            "key_path": "props.a",
            "texts": 3,
            "failures": ["cut", "invalid-json"],
        }])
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
            "(nome omitido)".to_owned(),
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
fn no_data_used_as_a_name_or_in_an_address_comes_out_in_any_format() {
    let clients = r#"{"component":"A","deferredProps":{"default":["pedidos.ana@loja.exemplo","otpauth://totp/Loja?secret=SEGREDODEEXEMPLO"]},
        "props":{"clientes":{"ana@loja.exemplo":{"password":"a1"},"529.982.247-25":{"password":"a1"}}}}"#;
    let inertia =
        format!(r#"<script data-page="app" type="application/json">{clients}</script></html>"#);
    let nuxt = r#"<script id="__NUXT_DATA__" type="application/json"
        data-src="/clientes/ana%40loja.exemplo/52998224725/_payload.json">[{"path":1},"/a"]</script></html>"#;
    let folder = folder_with(
        "data-in-names",
        &[("a.html", inertia.as_bytes()), ("b.html", nuxt.as_bytes())],
    );
    let text = examine(&folder, &["a.html", "b.html"]);
    assert_eq!(
        text.results,
        "\
medium  cpf-value            Inertia  a.html  props.clientes[\"…0\"]
high    password             Inertia  a.html  props.clientes[\"…0\"].password
medium  email-value          Inertia  a.html  props.clientes[\"…1\"]
high    password             Inertia  a.html  props.clientes[\"…1\"].password
2 páginas: 0 lidas, 2 em parte, 0 não lidas, 0 sem framework conhecido. 4 achados: 2 high, 2 medium
"
    );
    assert_eq!(
        text.messages,
        "\
examinada em parte: a.html: o Inertia busca depois: (nome omitido)
examinada em parte: b.html: o Nuxt busca depois: /clientes/…/…/_payload.json
"
    );
    let jsonl = examine_as_json_lines(&folder, &["a.html", "b.html"]);
    for expected in [
        r#""key_path":"props.clientes[\"\u20260\"].password""#,
        r#""key_path":"props.clientes[\"\u20261\"].password""#,
        r#""names":["\u2026"]"#,
        r#""names":["/clientes/\u2026/\u2026/_payload.json"]"#,
    ] {
        assert!(jsonl.results.contains(expected), "{expected}");
    }
    for output in [
        &text.results,
        &text.messages,
        &jsonl.results,
        &jsonl.messages,
    ] {
        for data in ["ana", "529", "SEGREDO"] {
            assert!(!output.contains(data), "{output}");
        }
    }
}

#[test]
fn no_key_of_a_provider_inside_a_name_or_an_address_comes_out_in_any_format() {
    let letters = "exemploinventado";
    let key = ["sk", "_live_", letters].concat();
    let inertia = format!(
        r#"<script data-page="app" type="application/json">{{"component":"A","deferredProps":{{"default":["api/chaves/{key}/uso"]}},"props":{{"cache:{key}":{{"password":"a1"}},"/v1/chaves/{key}/uso":{{"password":"a1"}}}}}}</script></html>"#
    );
    let nuxt = format!(
        r#"<script id="__NUXT_DATA__" type="application/json" data-src="/p/chave-{key}/_payload.json">[{{"path":1}},"/a"]</script></html>"#
    );
    let folder = folder_with(
        "keys-in-names",
        &[("a.html", inertia.as_bytes()), ("b.html", nuxt.as_bytes())],
    );
    let text = examine(&folder, &["a.html", "b.html"]);
    assert_eq!(
        text.results,
        "\
high    password             Inertia  a.html  props[\"…0\"].password
high    password             Inertia  a.html  props[\"…1\"].password
2 páginas: 0 lidas, 2 em parte, 0 não lidas, 0 sem framework conhecido. 2 achados: 2 high
"
    );
    assert_eq!(
        text.messages,
        "\
examinada em parte: a.html: o Inertia busca depois: (nome omitido)
examinada em parte: b.html: o Nuxt busca depois: /p/…/_payload.json
"
    );
    let jsonl = examine_as_json_lines(&folder, &["a.html", "b.html"]);
    for output in [&jsonl.results, &jsonl.messages] {
        assert!(!output.contains(letters), "{output}");
    }
}

#[test]
fn no_password_of_a_url_in_the_address_of_the_data_comes_out_in_any_format() {
    for (password, shown) in [
        (
            "ficticia/forte@banco.exemplo",
            "/p/postgres://…/loja/_payload.json",
        ),
        (
            "ficticia;forte@banco.exemplo",
            "/p/postgres://…/loja/_payload.json",
        ),
        ("ficticia@", "/p/postgres://…/loja/_payload.json"),
        ("ficticia?forte@banco.exemplo", "/p/postgres://…"),
        ("ficticia#forte@banco.exemplo", "/p/postgres://…"),
    ] {
        let page = format!(
            r#"<script id="__NUXT_DATA__" type="application/json" data-src="/p/postgres://loja:{password}/loja/_payload.json">[{{"path":1}},"/a"]</script></html>"#
        );
        let folder = folder_with("password-in-an-address", &[("a.html", page.as_bytes())]);
        let text = examine(&folder, &["a.html"]);
        assert_eq!(
            text.messages,
            format!("examinada em parte: a.html: o Nuxt busca depois: {shown}\n")
        );
        let jsonl = examine_as_json_lines(&folder, &["a.html"]);
        for output in [&text.results, &jsonl.results, &jsonl.messages] {
            assert!(!output.contains("ficticia"), "{output}");
        }
    }
}

#[test]
fn no_password_of_an_encoded_or_a_jdbc_url_in_the_address_of_the_data_comes_out() {
    for (url, shown) in [
        (
            "/p/postgres%3A//loja%3Aficticia/bem/forte%40banco.exemplo/loja",
            "/p/postgres%3A//…/loja/_payload.json",
        ),
        (
            "/p/postgres%3A%2F%2Floja%3Aficticia%2Fforte%40banco.exemplo%2Floja",
            "/p/…/_payload.json",
        ),
        (
            "/p/jdbc:oracle:thin:loja/ficticia@//banco.exemplo:1521/loja",
            "/p/jdbc:oracle:…",
        ),
        (
            "/p/jdbc:sqlserver://banco.exemplo;user=loja;password=fic/ticia",
            "/p/jdbc:sqlserver:…",
        ),
        (
            "https://cdn.exemplo:8443/p/jdbc:sqlserver://banco.exemplo;password=fic@ticia/forte",
            "https://cdn.exemplo:8443/p/jdbc:sqlserver:…",
        ),
        (
            "/p/token%3Dficticia%26url%3Dpostgres%3A%2F%2Floja%3Ax%40banco.exemplo%2Floja",
            "/p/…/_payload.json",
        ),
    ] {
        let page = format!(
            r#"<script id="__NUXT_DATA__" type="application/json" data-src="{url}/_payload.json">[{{"path":1}},"/a"]</script></html>"#
        );
        let folder = folder_with(
            "encoded-password-in-an-address",
            &[("a.html", page.as_bytes())],
        );
        let text = examine(&folder, &["a.html"]);
        assert_eq!(
            text.messages,
            format!("examinada em parte: a.html: o Nuxt busca depois: {shown}\n")
        );
        let jsonl = examine_as_json_lines(&folder, &["a.html"]);
        for output in [&text.results, &jsonl.results, &jsonl.messages] {
            assert!(!output.contains("ticia"), "{output}");
        }
    }
}

#[test]
fn a_page_with_data_only_in_the_names_of_the_keys_is_never_a_clean_page() {
    let folder = folder_with(
        "only-in-names",
        &[(
            "a.html",
            br#"<script data-page="app" type="application/json">
{"component": "Pedidos", "props": {"pedidos": {"ana@loja.exemplo": [1, 2], "529.982.247-25": [3]}}}
</script></html>"#,
        )],
    );
    let text = examine(&folder, &["a.html"]);
    assert_eq!(text.code, Some(1));
    assert_eq!(
        text.results,
        "\
medium  cpf-value            Inertia  a.html  props.pedidos[\"…0\"]
medium  email-value          Inertia  a.html  props.pedidos[\"…1\"]
1 página: 1 lida, 0 em parte, 0 não lidas, 0 sem framework conhecido. 2 achados: 2 medium
"
    );
    let jsonl = examine_as_json_lines(&folder, &["a.html"]);
    assert_eq!(jsonl.code, Some(1));
    for output in [&text.messages, &jsonl.results, &jsonl.messages] {
        for data in ["ana", "529"] {
            assert!(!output.contains(data), "{output}");
        }
    }
}

#[test]
fn a_password_under_a_query_with_arguments_is_never_a_clean_page() {
    let cache = json!({"ROOT_QUERY": {
        r#"clientes({"lang":"pt"})"#: {"password": "flamengo"},
        r#"password({"type":"hash"})"#: "a1",
    }});
    let content = json!({"props": {"pageProps": {"cache": cache}}, "page": "/"});
    let page =
        format!(r#"<script id="__NEXT_DATA__" type="application/json">{content}</script></html>"#);
    let folder = folder_with("query-with-arguments", &[("a.html", page.as_bytes())]);
    let answer = examine(&folder, &["a.html"]);
    assert_eq!(answer.code, Some(1));
    assert_eq!(
        answer.results,
        r#"high    password             Next.js (Pages Router)  a.html  props.pageProps.cache.ROOT_QUERY["clientes…0"].password
high    password             Next.js (Pages Router)  a.html  props.pageProps.cache.ROOT_QUERY["password…1"]
1 página: 1 lida, 0 em parte, 0 não lidas, 0 sem framework conhecido. 2 achados: 2 high
"#
    );
}

#[test]
fn a_password_under_the_name_of_a_person_is_never_a_clean_page() {
    let folder = folder_with(
        "under-a-person",
        &[(
            "a.html",
            br#"<script data-page="app" type="application/json">
{"component": "Clientes", "props": {"clientes": {"Ana Lang": {"password": "flamengo"}}}}
</script></html>"#,
        )],
    );
    let answer = examine(&folder, &["a.html"]);
    assert_eq!(answer.code, Some(1));
    assert_eq!(
        answer.results,
        "\
high    password             Inertia  a.html  props.clientes[\"Ana Lang\"].password
1 página: 1 lida, 0 em parte, 0 não lidas, 0 sem framework conhecido. 1 achado: 1 high
"
    );
}

#[test]
fn an_error_message_in_japanese_is_not_a_password() {
    let of_a_form = |password: &str| {
        format!(
            r#"<script data-page="app" type="application/json">
{{"component": "Conta", "props": {{"errors": {{"password": "{password}"}}}}, "url": "/conta"}}
</script></html>"#
        )
    };
    let folder = folder_with(
        "error-in-japanese",
        &[
            (
                "erro.html",
                of_a_form("パスワードは8文字以上にしてください。").as_bytes(),
            ),
            ("senha.html", of_a_form("inventada-1").as_bytes()),
        ],
    );
    assert_eq!(examine(&folder, &["erro.html"]).code, Some(0));
    assert_eq!(
        examine(&folder, &["senha.html"]).results,
        "\
high    password             Inertia  senha.html  props.errors.password
1 página: 1 lida, 0 em parte, 0 não lidas, 0 sem framework conhecido. 1 achado: 1 high
"
    );
}

#[test]
fn a_long_name_above_many_findings_is_compared_only_once() {
    let name = format!("{} aB3dE5fG7hJ9", "a".repeat(10_000));
    let clients = vec![r#"{"password":"a1"}"#; 40_000].join(",");
    let page = LEAK.replace(
        r#""password""#,
        &format!(r#""{name}":[{clients}],"password""#),
    );
    let folder = folder_with("long-name", &[("a.html", page.as_bytes())]);
    let answer = examine(&folder, &["a.html"]);
    assert!(answer.results.contains("  props[\"…0\"][39999].password\n"));
    assert!(answer.results.ends_with("40001 achados: 40001 high\n"));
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
fn what_is_known_of_a_page_comes_out_before_the_next_page_is_read() {
    let folder = folder_with("streaming", &[("leak.html", LEAK.as_bytes())]);
    for (arguments, first_letter, code) in [
        (&["--html", "leak.html", "-"][..], *b"h", 1),
        (
            &["--format", "jsonl", "--html", "missing.html", "-"],
            *b"{",
            2,
        ),
    ] {
        let mut program = Command::new(env!("CARGO_BIN_EXE_hydraleak"))
            .current_dir(&*folder)
            .args(arguments)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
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
        let status = program.wait().unwrap();
        assert_eq!(before_the_next_page, Ok(first_letter), "{arguments:?}");
        assert_eq!(status.code(), Some(code), "{arguments:?}");
    }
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
    for format in ["text", "jsonl"] {
        let mut program = Command::new(env!("CARGO_BIN_EXE_hydraleak"))
            .current_dir(&*folder)
            .args(["--format", format, "--html", "a.html"])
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
        assert_eq!(program.wait().unwrap().code(), Some(1), "{format}");
        assert_eq!(messages, "", "{format}");
    }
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
        for format in ["text", "jsonl"] {
            let output = Command::new(env!("CARGO_BIN_EXE_hydraleak"))
                .current_dir(&*folder)
                .args(["--format", format, "--html", page])
                .stdout(fs::File::options().write(true).open("/dev/full").unwrap())
                .output()
                .unwrap();
            assert_eq!(output.status.code(), Some(code), "{page} {format}");
            let messages = String::from_utf8(output.stderr).unwrap();
            assert!(
                messages.starts_with("erro: o resultado não pôde ser escrito"),
                "{messages}"
            );
        }
    }
}

#[test]
fn the_json_lines_have_the_findings_then_the_page_and_the_summary_at_the_end() {
    let nuxt = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/nuxt");
    let answer = examine_as_json_lines(
        &nuxt,
        &["nuxt-4-shared-leaky.html", "nuxt-4-cached-safe.html"],
    );
    assert_eq!(answer.code, Some(1));
    let version = env!("CARGO_PKG_VERSION");
    assert_eq!(
        answer.results,
        [
            r#"{"type":"finding","source":"nuxt-4-shared-leaky.html","framework":"nuxt","payload":1,"rule":"password","severity":"high","key_path":"data.account.user.password"}"#,
            r#"{"type":"finding","source":"nuxt-4-shared-leaky.html","framework":"nuxt","payload":1,"rule":"password-hash-value","severity":"high","key_path":"data.account.user.password"}"#,
            r#"{"type":"page","source":"nuxt-4-shared-leaky.html","status":"read","reasons":[]}"#,
            r#"{"type":"page","source":"nuxt-4-cached-safe.html","status":"partial","reasons":[{"code":"loaded-later","framework":"nuxt","names":["/cached-account/_payload.json"]}]}"#,
            &format!(r#"{{"type":"summary","format":1,"version":"{version}","pages":2,"read":1,"partial":1,"unread":0,"unknown":0,"findings":2}}"#),
            "",
        ]
        .join("\n")
    );
    assert_eq!(
        answer.messages,
        "examinada em parte: nuxt-4-cached-safe.html: o Nuxt busca depois: /cached-account/_payload.json\n"
    );
}

#[test]
fn each_state_of_a_page_has_its_status_and_its_reasons_in_the_json_lines() {
    let invalid = LEAK.replace(r#""props""#, "props");
    let waiting = with_names_that_failed(
        &with_names_for_later(CLEAN, &["b".to_owned(), "a".to_owned()]),
        &["c".to_owned()],
    );
    let later = json!([
        {"code": "loaded-later", "framework": "inertia", "names": ["a", "b"]},
        {"code": "failed-on-the-server", "framework": "inertia", "names": ["c"]},
    ]);
    let angular = r#"<script id="ng-state" type="application/json">{}</script></html>"#;
    let old_nuxt = "<script>window.__NUXT__={}</script></html>";
    let deep = r#"<script id="__NUXT_DATA__">[["Ref",0]]</script></html>"#;
    let pages: [(&str, &[u8], &str, Value); 11] = [
        ("clean.html", CLEAN.as_bytes(), "read", json!([])),
        ("about.html", b"<p>oi</p></html>", "unknown", json!([])),
        ("empty.html", b"", "unread", json!([{"code": "empty"}])),
        (
            "packed.html",
            b"\x1f\x8b\x08\0\0",
            "unread",
            json!([{"code": "not-text"}]),
        ),
        (
            "half.html",
            b"<p>oi</p>",
            "unread",
            json!([{"code": "page-looks-cut"}]),
        ),
        (
            "without-end.html",
            CLEAN.trim_end_matches("</html>").as_bytes(),
            "partial",
            json!([{"code": "page-looks-cut"}]),
        ),
        ("waiting.html", waiting.as_bytes(), "partial", later),
        (
            "angular.html",
            angular.as_bytes(),
            "unread",
            json!([{"code": "framework-not-supported", "framework": "angular"}]),
        ),
        (
            "two.html",
            &[angular, old_nuxt].concat().into_bytes(),
            "unread",
            json!([
                {"code": "framework-not-supported", "framework": "nuxt-in-javascript"},
                {"code": "framework-not-supported", "framework": "angular"},
            ]),
        ),
        (
            "payloads.html",
            &[&invalid, CLEAN, &invalid, CUT].concat().into_bytes(),
            "unread",
            json!([
                {"code": "invalid-json", "framework": "inertia", "payload": 1},
                {"code": "invalid-json", "framework": "inertia", "payload": 3},
                {"code": "payload-cut", "framework": "inertia", "payload": 4},
            ]),
        ),
        (
            "deep.html",
            deep.as_bytes(),
            "unread",
            json!([{"code": "too-deep", "framework": "nuxt", "payload": 1}]),
        ),
    ];
    let files = pages.each_ref().map(|(name, page, ..)| (*name, *page));
    let names = files.map(|(name, _)| name);
    let answer = examine_as_json_lines(&folder_with("states", &files), &names);
    assert_eq!(answer.code, Some(2));
    let lines = read_json_lines(&answer.results);
    assert_eq!(lines.len(), pages.len() + 1);
    for (line, (name, _, status, reasons)) in lines.iter().zip(&pages) {
        assert_eq!(
            *line,
            json!({"type": "page", "source": name, "status": status, "reasons": reasons})
        );
    }
}

#[test]
fn the_summary_of_the_json_lines_counts_each_status_and_the_unread_files() {
    let folder = folder_with(
        "json-summary",
        &[
            ("clean.html", CLEAN.as_bytes()),
            ("leak.html", LEAK.as_bytes()),
            ("half.html", CLEAN.trim_end_matches("</html>").as_bytes()),
            ("about.html", b"<p>oi</p></html>"),
        ],
    );
    let pages = ["clean.html", "leak.html", "half.html", "about.html"];
    let answer = examine_as_json_lines(&folder, &[&pages[..], &["missing.html", "."]].concat());
    assert_eq!(answer.code, Some(1));
    let lines = read_json_lines(&answer.results);
    let [.., missing, dot, summary] = lines.as_slice() else {
        panic!("faltam linhas: {}", answer.results);
    };
    assert_eq!(missing["reasons"], json!([{"code": "not-found"}]));
    assert_eq!(dot["reasons"], json!([{"code": "is-a-folder"}]));
    for (name, count) in [
        ("pages", 6),
        ("read", 2),
        ("partial", 1),
        ("unread", 2),
        ("unknown", 1),
        ("findings", 1),
    ] {
        assert_eq!(summary[name], count, "{name}");
    }
}

#[test]
fn the_two_formats_agree_on_every_saved_page() {
    let saved_pages = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata");
    for folder in fs::read_dir(saved_pages).unwrap() {
        let folder = folder.unwrap().path();
        let names: Vec<_> = fs::read_dir(&folder)
            .unwrap()
            .map(|page| page.unwrap().file_name().into_string().unwrap())
            .collect();
        let names: Vec<_> = names.iter().map(String::as_str).collect();
        let text = examine(&folder, &names);
        let json = examine_as_json_lines(&folder, &names);
        assert_eq!(text.code, json.code, "{folder:?}");
        assert_eq!(text.messages, json.messages, "{folder:?}");
        let lines = read_json_lines(&json.results);
        let of_type = |kind| {
            let is_of_the_type = move |line: &&Value| line["type"] == kind;
            lines.iter().filter(is_of_the_type).collect::<Vec<_>>()
        };
        let findings = of_type("finding");
        assert_eq!(of_type("page").len(), names.len());
        assert_eq!(of_type("summary"), [lines.last().unwrap()]);
        assert_eq!(lines.last().unwrap()["findings"], findings.len());
        assert_eq!(text.results.lines().count(), findings.len() + 1);
        for (line, finding) in text.results.lines().zip(findings) {
            for part in ["severity", "rule", "source", "key_path"] {
                let part = finding[part].as_str().unwrap();
                assert!(line.contains(part), "{line}: {part}");
            }
        }
    }
}

#[test]
fn the_json_lines_only_have_ascii_and_give_back_the_exact_names() {
    let hostile = "a\"b\\c\u{1b}[2K\n\u{7f}\u{9b}\u{202e}ção😀";
    let key = serde_json::to_string(hostile).unwrap();
    let page = LEAK.replace(
        r#""props":{"#,
        &format!(r#""deferredProps":{{"default":[{key}]}},"props":{{{key}:{{"token":"a1"}},"#),
    );
    let folder = folder_with("ação 😀", &[("ação 😀.html", page.as_bytes())]);
    let answer = examine_as_json_lines(&folder, &["ação 😀.html", hostile]);
    assert_eq!(answer.code, Some(1));
    assert!(
        answer
            .results
            .bytes()
            .all(|byte| byte == b'\n' || (b' '..=b'~').contains(&byte)),
        "{}",
        answer.results
    );
    let lines = read_json_lines(&answer.results);
    assert_eq!(lines.len(), 5);
    assert_eq!(lines[3]["source"], hostile);
    for line in &lines[..3] {
        assert_eq!(line["source"], "ação 😀.html");
    }
    assert_eq!(lines[1]["key_path"], "props.password");
    assert_eq!(lines[2]["reasons"][0]["names"], json!([hostile]));
}

#[test]
fn a_finding_without_a_path_has_a_null_in_the_json_lines_and_no_value_comes_out() {
    let page = LEAK.replace(
        r#""props":{"#,
        &format!(
            r#""props":{{"{}":{{"token":"outro-ficticio"}},"#,
            "k".repeat(20_000)
        ),
    );
    let folder = folder_with("json-without-path", &[("a.html", page.as_bytes())]);
    let answer = examine_as_json_lines(&folder, &["a.html"]);
    let lines = read_json_lines(&answer.results);
    assert_eq!(lines[0]["rule"], "token");
    assert_eq!(lines[0].get("key_path"), Some(&Value::Null));
    assert_eq!(lines[1]["key_path"], "props.password");
    assert!(!answer.results.contains("ficticio"), "{}", answer.results);
}

#[test]
fn the_json_lines_say_which_payload_and_call_the_standard_input_by_its_argument() {
    let page = [CLEAN, LEAK].concat();
    let folder = folder_of("json-input");
    let answer = run(
        &folder,
        &["--html", "-", "--format", "jsonl"],
        page.as_bytes(),
    );
    let lines = read_json_lines(&answer.results);
    assert_eq!(lines[0]["source"], "-");
    assert_eq!(lines[0]["payload"], 2);
    assert_eq!(lines[1]["source"], "-");
}
