mod running;

use std::io::{ErrorKind, Read, Write};
use std::net::TcpListener;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use serde_json::{Value, json};

use running::{Answer, folder_with, read_json_lines, run};

const JSON: &str = "application/json";
const CLIENT: &str = r#"{"data":[{"document":"529.982.247-25","password":"inventada-1"}]}"#;
const PAGE: &str = include_str!("../../../testdata/inertia/adapter-3-leaky.html");

fn entry(address: &str, media_type: &str, body: &str) -> Value {
    json!({
        "_resourceType": "fetch",
        "request": {"method": "GET", "url": format!("https://loja.exemplo{address}")},
        "response": {
            "status": 200,
            "headers": [],
            "content": {"size": body.len(), "mimeType": media_type, "text": body},
        },
    })
}

fn with(mut entry: Value, pointer: &str, value: Value) -> Value {
    let (inside, name) = pointer.rsplit_once('/').unwrap();
    entry.pointer_mut(inside).unwrap()[name] = value;
    entry
}

fn without_a_body(entry: Value, size: usize) -> Value {
    let content = json!({"size": size, "mimeType": JSON});
    with(entry, "/response/content", content)
}

fn har(entries: &[Value]) -> String {
    json!({"log": {"version": "1.2", "entries": entries}}).to_string()
}

fn examine(file: &[u8]) -> Answer {
    examine_as("text", file)
}

fn examine_as(format: &str, file: &[u8]) -> Answer {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut answer = run(folder, &["--format", format, "--har", "-"], file);
    answer.messages = answer.messages.replace("(entrada padrão)", "-");
    answer
}

fn lines_of(file: &str) -> Vec<Value> {
    read_json_lines(&examine_as("jsonl", file.as_bytes()).results)
}

fn a_whole_navigation() -> Vec<Value> {
    let clients = |store: &str| {
        entry(
            &format!("/v1/lojas/{store}/clientes?token=a1"),
            JSON,
            CLIENT,
        )
    };
    let lost = without_a_body(entry("/v1/perdida", JSON, ""), 900);
    let by_the_worker =
        |entry: Value| with(entry, "/response/_fetchedViaServiceWorker", json!(true));
    let of_a_worker = r#"{"token":"t1"}"#;
    vec![
        clients("52998224725"),
        clients("52998224726"),
        clients("52998224727"),
        entry("/conta", "text/html; charset=utf-8", PAGE),
        entry(
            "/v1/chamado-de-html",
            "text/html",
            &format!("\u{feff}{CLIENT}"),
        ),
        with(
            entry(
                "/v1/em-base64",
                JSON,
                "eyJwYXNzd29yZCI6ImludmVudGFkYS0xIn0=",
            ),
            "/response/content/encoding",
            json!("base64"),
        ),
        lost,
        entry("/v1/cortada", JSON, &CLIENT[..30]),
        entry("/v1/quebrada", JSON, "{\"a\":1,}"),
        entry("/painel", "text/x-component", "0:[]"),
        entry("/painel.data", "text/x-script", "[]"),
        entry("/conta/__data.json", JSON, "{}"),
        entry("/_actions/a", "application/json+devalue", "[]"),
        entry("/conta/_payload.js", "text/javascript", "export default {}"),
        entry(
            "/livewire/update",
            JSON,
            r#"{"components":[{"snapshot":"{}"}]}"#,
        ),
        entry("/v1/linhas", "application/x-ndjson", "{}\n{}"),
        with(
            without_a_body(entry("/entrar", JSON, ""), 900),
            "/response/status",
            json!(302),
        ),
        without_a_body(entry("/v1/pelo-worker", JSON, ""), of_a_worker.len()),
        by_the_worker(entry("/v1/pelo-worker", JSON, of_a_worker)),
        entry("/locales/pt.json", JSON, r#"{"password":"Senha"}"#),
        with(
            entry("/v1/conta", JSON, r#"{"password":["Obrigatório"]}"#),
            "/response/status",
            json!(422),
        ),
        entry("/ajuda", "text/html", "<!doctype html><html></html>"),
        entry(
            "/pedidos",
            JSON,
            r#"{"component":"A","props":{},"url":"/","deferredProps":{"a":["total"]}}"#,
        ),
        entry("/lista.csv", "text/csv", "a,b"),
        entry("/outra.csv", "text/csv", "a,b"),
        entry("/app.js", "text/javascript", "1"),
        entry("/logo.png", "image/png", "x"),
    ]
}

#[test]
fn a_whole_navigation_says_what_was_found_and_what_was_not_read() {
    let answer = examine(format!("\u{feff}{}", har(&a_whole_navigation())).as_bytes());
    let page: String = [
        ("medium", "cpf-value", "orders[0].customer.document"),
        ("medium", "email-value", "orders[0].customer.email"),
        ("low", "admin-flag", "orders[0].customer.is_admin"),
        ("high", "password", "orders[0].customer.password"),
        ("high", "password-hash-value", "orders[0].customer.password"),
        ("high", "access-token", "orders[0].customer.remember_token"),
        ("medium", "cpf-value", "user.document"),
        ("medium", "email-value", "user.email"),
        ("high", "password", "user.password"),
        ("high", "password-hash-value", "user.password"),
        ("high", "access-token", "user.remember_token"),
    ]
    .map(|(severity, rule, path)| {
        format!("{severity:<6}  {rule:<19}  Inertia  resposta 4  GET https://loja.exemplo/conta  props.{path}\n")
    })
    .concat();
    assert_eq!(
        answer.results,
        format!(
            "\
medium  cpf-value            JSON  resposta 1  GET https://loja.exemplo/v1/lojas/…/clientes  data[0].document (3 lugares, em 3 respostas)
high    password             JSON  resposta 1  GET https://loja.exemplo/v1/lojas/…/clientes  data[0].password (3 lugares, em 3 respostas)
{page}\
medium  cpf-value            JSON  resposta 5  GET https://loja.exemplo/v1/chamado-de-html  data[0].document
high    password             JSON  resposta 5  GET https://loja.exemplo/v1/chamado-de-html  data[0].password
high    password             JSON  resposta 6  GET https://loja.exemplo/v1/em-base64  password
medium  token                JSON  resposta 19  GET https://loja.exemplo/v1/pelo-worker  token
não examinadas: 2 de CSV, 1 de JavaScript
21 respostas: 9 lidas, 1 em parte, 10 não lidas, 1 sem framework conhecido. 21 achados: 11 high, 9 medium, 1 low
"
        )
    );
    assert_eq!(
        answer.messages,
        "\
não lida: resposta 8, GET https://loja.exemplo/v1/cortada: o JSON não foi lido (cortado)
não lida: resposta 9, GET https://loja.exemplo/v1/quebrada: o JSON não foi lido (JSON inválido)
não lida: resposta 10, GET https://loja.exemplo/painel: Next.js (App Router) ainda não é lido por esta versão
não lida: resposta 11, GET https://loja.exemplo/painel.data: Remix e React Router ainda não é lido por esta versão
não lida: resposta 12, GET https://loja.exemplo/conta/__data.json: SvelteKit ainda não é lido por esta versão
não lida: resposta 13, GET https://loja.exemplo/_actions/a: Astro ainda não é lido por esta versão
não lida: resposta 14, GET https://loja.exemplo/conta/_payload.js: Nuxt (payload em JavaScript) ainda não é lido por esta versão
não lida: resposta 15, GET https://loja.exemplo/livewire/update: o update do Livewire ainda não é lido por esta versão
não lida: resposta 16, GET https://loja.exemplo/v1/linhas: o JSON por linha ainda não é lido por esta versão
sem framework conhecido: resposta 22, GET https://loja.exemplo/ajuda
examinada em parte: resposta 23, GET https://loja.exemplo/pedidos: o Inertia busca depois: total
não lida: resposta 7, GET https://loja.exemplo/v1/perdida: o corpo se perdeu, e o arquivo mostra que havia um
"
    );
    assert_eq!(answer.code, Some(1));
}

#[test]
fn the_json_lines_say_the_request_and_the_position_of_each_response() {
    let lines = lines_of(&har(&a_whole_navigation()));
    let of = |entry: usize| -> Vec<&Value> {
        lines.iter().filter(|line| line["entry"] == entry).collect()
    };
    let place = |kind: &str, entry: usize, url: &str| json!({"type": kind, "source": "-", "method": "GET", "url": url, "entry": entry});
    let joined = |mut start: Value, rest: Value| {
        for (name, value) in rest.as_object().unwrap() {
            start[name] = value.clone();
        }
        start
    };
    let clients = "https://loja.exemplo/v1/lojas/…/clientes";
    let finding = |rule: &str, severity: &str, path: &str| {
        let rest = json!({"framework": "json", "payload": 1, "rule": rule, "severity": severity, "key_path": path});
        joined(place("finding", 2, clients), rest)
    };
    let read = json!({"status": "read", "reasons": []});
    assert_eq!(
        of(2),
        [
            &finding("cpf-value", "medium", "data[0].document"),
            &finding("password", "high", "data[0].password"),
            &joined(place("page", 2, clients), read),
        ]
    );
    for (entry, reason) in [
        (7, json!({"code": "body-lost"})),
        (
            8,
            json!({"code": "payload-cut", "framework": "json", "payload": 1}),
        ),
        (
            9,
            json!({"code": "invalid-json", "framework": "json", "payload": 1}),
        ),
        (
            10,
            json!({"code": "framework-not-supported", "framework": "next-app-router"}),
        ),
        (
            15,
            json!({"code": "format-not-supported", "format": "livewire-update"}),
        ),
        (
            16,
            json!({"code": "format-not-supported", "format": "json-lines"}),
        ),
        (
            23,
            json!({"code": "loaded-later", "framework": "inertia", "names": ["total"]}),
        ),
    ] {
        let [line] = of(entry)[..] else {
            panic!("a resposta {entry} não tem uma linha só");
        };
        assert_eq!(line["reasons"], json!([reason]));
    }
    for entry in [17, 18, 24, 25, 26, 27] {
        assert_eq!(of(entry), [&json!(null); 0], "{entry}");
    }
    let of_the_lost = lines.iter().position(|line| line["entry"] == 7);
    assert_eq!(of_the_lost, Some(lines.len() - 2));
    assert_eq!(
        lines[lines.len() - 1],
        json!({
            "type": "summary", "format": 1, "version": env!("CARGO_PKG_VERSION"),
            "pages": 21, "read": 9, "partial": 1, "unread": 10, "unknown": 1, "findings": 21,
            "not_examined": {"csv": 2, "javascript": 1},
        })
    );
}

#[test]
fn a_value_never_changes_what_comes_out() {
    let navigation = |document: &str, password: &str, mark: &str| {
        let body = format!(
            r#"{{"data":[{{"document":"{document}","password":"{password}","nome":"{mark}"}}]}}"#
        );
        let mut entries = vec![
            entry("/v1/clientes", JSON, &body),
            entry("/v1/cortada", JSON, &body[..body.len() - 4]),
            entry("/v1/quebrada", JSON, &body.replace("}]}", "}]")),
            entry("/v1/lista.csv", "text/csv", mark),
            entry("/conta", "text/html", &PAGE.replace("Ana Exemplo", mark)),
        ];
        for entry in &mut entries {
            let header = |name: &str| json!({"name": name, "value": mark});
            let address = entry["request"]["url"].as_str().unwrap();
            let address = address.replace("//", &format!("//{mark}:{mark}@"));
            entry["request"]["url"] = json!(format!("{address};s={mark}?q={mark}#{mark}"));
            entry["request"]["headers"] = json!([header("Cookie"), header("Authorization")]);
            entry["request"]["cookies"] = json!([header("sessao")]);
            entry["request"]["postData"] = json!({"mimeType": JSON, "text": mark});
            entry["response"]["headers"] = json!([header("Set-Cookie")]);
            entry["response"]["cookies"] = json!([header("sessao")]);
            entry["response"]["redirectURL"] = json!(mark);
            entry["response"]["statusText"] = json!(mark);
            entry["_initiator"] = json!({"type": "script", "url": mark});
            entry["pageref"] = json!(mark);
        }
        let page = json!({"id": mark, "title": mark});
        json!({"log": {"pages": [page], "comment": mark, "entries": entries}}).to_string()
    };
    for format in ["text", "jsonl"] {
        let one = navigation("529.982.247-25", "inventada-1", "MARCAUM");
        let other = navigation("111.444.777-35", "fabricada-2", "OUTRADO");
        assert_eq!(one.len(), other.len());
        let one = examine_as(format, one.as_bytes());
        let other = examine_as(format, other.as_bytes());
        assert_eq!(one.results, other.results);
        assert_eq!(one.messages, other.messages);
        for value in ["529", "982", "inventada", "MARCAUM"] {
            assert!(!one.results.contains(value), "{value}\n{}", one.results);
            assert!(!one.messages.contains(value), "{value}\n{}", one.messages);
        }
        assert!(one.results.contains("v1/clientes"), "{}", one.results);
    }
}

#[test]
fn nothing_the_file_cites_is_requested() {
    let server = TcpListener::bind("127.0.0.1:0").unwrap();
    server.set_nonblocking(true).unwrap();
    let address = format!("http://{}/dados.json", server.local_addr().unwrap());
    let body = json!({"component": "A", "props": {"password": "a1"}, "url": address,
        "deferredProps": {"a": [address]}});
    let mut cited = entry("/conta", JSON, &body.to_string());
    cited["request"]["url"] = json!(address);
    cited["response"]["redirectURL"] = json!(address);
    cited["_initiator"] = json!({"type": "script", "url": address});
    let lost = without_a_body(cited.clone(), 900);
    for format in ["text", "jsonl"] {
        let answer = examine_as(format, har(&[cited.clone(), lost.clone()]).as_bytes());
        assert_eq!(answer.code, Some(1));
        assert!(answer.results.contains("127.0.0.1"), "{}", answer.results);
    }
    assert_eq!(server.accept().unwrap_err().kind(), ErrorKind::WouldBlock);
}

#[test]
fn the_code_is_0_only_if_something_was_read_and_nothing_failed() {
    let clean = || entry("/a", JSON, "{}");
    let leak = || entry("/a", JSON, CLIENT);
    let lost = || without_a_body(entry("/b", JSON, ""), 9);
    let only_shown = || entry("/a.png", "image/png", "x");
    let csv = || entry("/a.csv", "text/csv", "a");
    let page = || entry("/a", "text/html", "<!doctype html><html></html>");
    for (entries, code) in [
        (vec![clean()], 0),
        (vec![clean(), csv(), only_shown(), page()], 0),
        (vec![clean(), lost()], 2),
        (vec![leak(), lost()], 1),
        (vec![leak()], 1),
        (vec![page()], 2),
        (vec![csv(), only_shown()], 2),
        (vec![], 2),
    ] {
        for format in ["text", "jsonl"] {
            let answer = examine_as(format, har(&entries).as_bytes());
            assert_eq!(answer.code, Some(code), "{entries:?}");
        }
    }
}

#[test]
fn a_file_that_does_not_open_as_a_navigation_says_why() {
    let whole = har(&[entry("/a", JSON, "{}"), entry("/b", JSON, "{}")]);
    let half = whole.rfind("status").unwrap();
    let lost = || without_a_body(entry("/b", JSON, ""), 9);
    let with_a_wrong_field = whole.replacen("\"status\":200", "\"status\":\"x\"", 1);
    let in_utf_16: Vec<_> = [0xff, 0xfe]
        .into_iter()
        .chain(whole.encode_utf16().flat_map(u16::to_le_bytes))
        .collect();
    for (file, pages, code, sentence) in [
        (b"".to_vec(), 1, "empty", "o arquivo está vazio"),
        (b"{}".to_vec(), 1, "not-a-har", "o arquivo não é um HAR"),
        (PAGE.into(), 1, "not-a-har", "o arquivo não é um HAR"),
        (
            in_utf_16,
            1,
            "har-in-utf16",
            "o arquivo está em UTF-16; exporte-o de novo pelo navegador",
        ),
        (
            whole[..half].into(),
            2,
            "har-cut",
            "o arquivo está cortado, e só o que veio antes foi examinado",
        ),
        (
            whole[..whole.len() - 1].into(),
            3,
            "har-cut",
            "o arquivo está cortado, e só o que veio antes foi examinado",
        ),
        (
            format!("{whole}}}").into(),
            3,
            "invalid-har",
            "o arquivo tem um erro no JSON, e só o que veio antes foi examinado",
        ),
        (
            with_a_wrong_field.into(),
            1,
            "unexpected-har",
            "um campo do arquivo não tem a forma de um HAR, e só o que veio antes foi examinado",
        ),
        (
            har(&[]).into(),
            1,
            "nothing-examined",
            "nenhuma resposta é de um tipo que esta versão examina",
        ),
        (
            har(&[entry("/a.csv", "text/csv", "a")]).into(),
            1,
            "nothing-examined",
            "nenhuma resposta é de um tipo que esta versão examina",
        ),
        (
            har(&[lost(), lost()]).into(),
            3,
            "without-bodies",
            "nenhuma resposta tem corpo; exporte de novo pelo botão de exportar da aba de rede, porque o Copy all as HAR do Chrome não leva os corpos",
        ),
    ] {
        let answer = examine_as("jsonl", &file);
        let lines = read_json_lines(&answer.results);
        let [.., page, summary] = lines.as_slice() else {
            panic!("faltam linhas: {}", answer.results);
        };
        assert_eq!(
            *page,
            json!({"type": "page", "source": "-", "status": "unread", "reasons": [{"code": code}]})
        );
        assert_eq!(summary["pages"], pages, "{code}");
        assert_eq!(answer.messages, format!("não lida: -: {sentence}\n"));
        assert_eq!(answer.code, Some(2), "{code}");
        assert_eq!(examine(&file).messages, answer.messages, "{code}");
    }
}

#[test]
fn a_body_found_on_the_other_side_does_not_count_as_something_examined() {
    let text = "bom dia !";
    let lost = json!({"size": text.len(), "mimeType": "text/plain"});
    let of_the_page = with(
        entry("/aviso", "text/plain", text),
        "/response/content",
        lost,
    );
    let of_the_worker = with(
        entry("/aviso", "text/plain", text),
        "/response/_fetchedViaServiceWorker",
        json!(true),
    );
    let folder = folder_with(
        "only-text",
        &[
            ("a.har", har(&[entry("/a", JSON, "{}")]).as_bytes()),
            ("b.har", har(&[of_the_page, of_the_worker]).as_bytes()),
        ],
    );
    let answer = run(&folder, &["--har", "a.har", "b.har"], b"");
    assert_eq!(answer.code, Some(2));
    assert_eq!(
        answer.messages,
        "não lida: b.har: nenhuma resposta é de um tipo que esta versão examina\n"
    );
}

#[test]
fn a_lost_body_beside_what_is_not_examined_is_the_only_failure() {
    let lost = without_a_body(entry("/a", JSON, ""), 9);
    let answer = examine(har(&[lost, entry("/a.csv", "text/csv", "a")]).as_bytes());
    assert_eq!(
        answer.messages,
        "não lida: resposta 1, GET https://loja.exemplo/a: o corpo se perdeu, e o arquivo mostra que havia um\n"
    );
    assert_eq!(
        answer.results,
        "\
não examinadas: 1 de CSV
1 resposta: 0 lidas, 0 em parte, 1 não lida, 0 sem framework conhecido. 0 achados
"
    );
}

#[test]
fn a_cut_file_without_any_body_says_which_responses_were_lost() {
    let lost = without_a_body(entry("/a", JSON, ""), 9);
    let file = har(&[lost]);
    let answer = examine(&file.as_bytes()[..file.len() - 1]);
    assert_eq!(
        answer.messages,
        "\
não lida: resposta 1, GET https://loja.exemplo/a: o corpo se perdeu, e o arquivo mostra que havia um
não lida: -: o arquivo está cortado, e só o que veio antes foi examinado
"
    );
}

#[test]
fn a_body_that_could_not_be_opened_says_why() {
    let in_base64 = |body: &str| {
        let encoded = entry("/a", JSON, body);
        with(encoded, "/response/content/encoding", json!("base64"))
    };
    let large = "a".repeat(50 * 1024 * 1024 + 1);
    for (entry, sentence, code) in [
        (in_base64("YWJj*"), None, "invalid-json"),
        (
            in_base64("YWJjZ"),
            Some("o corpo está num base64 inválido"),
            "invalid-base64",
        ),
        (
            entry("/a", JSON, &large),
            Some("o corpo passa de 50 MiB"),
            "body-too-large",
        ),
    ] {
        let answer = examine_as("jsonl", har(&[entry]).as_bytes());
        let reasons = &read_json_lines(&answer.results)[0]["reasons"];
        assert_eq!(reasons[0]["code"], code);
        if let Some(sentence) = sentence {
            let expected =
                format!("não lida: resposta 1, GET https://loja.exemplo/a: {sentence}\n");
            assert_eq!(answer.messages, expected);
        }
    }
}

#[test]
fn a_file_that_is_not_there_is_not_a_clean_navigation() {
    let folder = folder_with(
        "without-a-har",
        &[("a.har", har(&[entry("/a", JSON, "{}")]).as_bytes())],
    );
    let answer = run(&folder, &["--har", "a.har", "falta.har", "."], b"");
    assert_eq!(answer.code, Some(2));
    assert_eq!(
        answer.messages,
        "não lida: falta.har: o arquivo não existe\nnão lida: .: é uma pasta; passe os arquivos dela\n"
    );
}

#[test]
fn with_more_than_one_file_each_line_says_its_name() {
    let leak = har(&[
        entry("/a", JSON, r#"{"password":"a1"}"#),
        entry("/b", JSON, "{"),
    ]);
    let folder = folder_with(
        "two-files",
        &[("a.har", leak.as_bytes()), ("b.har", leak.as_bytes())],
    );
    let answer = run(&folder, &["--har", "a.har", "b.har"], b"");
    assert_eq!(
        answer.results,
        "\
high    password             JSON  a.har  resposta 1  GET https://loja.exemplo/a  password
high    password             JSON  b.har  resposta 1  GET https://loja.exemplo/a  password
4 respostas: 2 lidas, 0 em parte, 2 não lidas, 0 sem framework conhecido. 2 achados: 2 high
"
    );
    assert_eq!(
        answer.messages,
        "\
não lida: a.har, resposta 2, GET https://loja.exemplo/b: o JSON não foi lido (cortado)
não lida: b.har, resposta 2, GET https://loja.exemplo/b: o JSON não foi lido (cortado)
"
    );
}

#[test]
fn a_navigation_given_as_a_page_says_which_option_to_use() {
    let small = har(&[entry("/a", "text/html", PAGE)]);
    let large = format!("{small}{}", " ".repeat(50 * 1024 * 1024));
    let in_utf_16: Vec<_> = "\u{feff}"
        .encode_utf16()
        .chain(small.encode_utf16())
        .flat_map(u16::to_le_bytes)
        .collect();
    let folder = folder_with(
        "har-as-a-page",
        &[
            ("a.har", small.as_bytes()),
            ("b.har", large.as_bytes()),
            ("c.har", &in_utf_16),
        ],
    );
    for file in ["a.har", "b.har", "c.har"] {
        let answer = run(&folder, &["--format", "jsonl", "--html", file], b"");
        assert_eq!(answer.code, Some(2));
        assert_eq!(
            answer.messages,
            format!("não lida: {file}: é um arquivo HAR; examine-o com --har\n")
        );
        let page = &read_json_lines(&answer.results)[0];
        assert_eq!(page["reasons"], json!([{"code": "is-a-har"}]));
    }
}

#[test]
fn lines_are_joined_only_if_nothing_but_a_position_changes() {
    let list = r#"{"a":[{"token":"t1"},{"token":"t2"}],"b":[{"token":"t3"}]}"#;
    let map = r#"{"ana@loja.exemplo":{"token":"t1"},"bia@loja.exemplo":{"token":"t2"}}"#;
    let answer = examine(
        har(&[
            entry("/a", JSON, list),
            with(entry("/a", JSON, list), "/request/method", json!("POST")),
            entry("/b", JSON, list),
            entry("/a?pagina=2", JSON, r#"{"a":[{"token":"t4"}]}"#),
            entry("/c", JSON, map),
        ])
        .as_bytes(),
    );
    assert_eq!(
        answer.results,
        "\
medium  token                JSON  resposta 1  GET https://loja.exemplo/a  a[0].token (3 lugares, em 2 respostas)
medium  token                JSON  resposta 1  GET https://loja.exemplo/a  b[0].token
medium  token                JSON  resposta 2  POST https://loja.exemplo/a  a[0].token (2 lugares)
medium  token                JSON  resposta 2  POST https://loja.exemplo/a  b[0].token
medium  token                JSON  resposta 3  GET https://loja.exemplo/b  a[0].token (2 lugares)
medium  token                JSON  resposta 3  GET https://loja.exemplo/b  b[0].token
medium  email-value          JSON  resposta 5  GET https://loja.exemplo/c  [\"…0\"] (2 lugares)
medium  token                JSON  resposta 5  GET https://loja.exemplo/c  [\"…0\"].token (2 lugares)
5 respostas: 5 lidas, 0 em parte, 0 não lidas, 0 sem framework conhecido. 14 achados: 14 medium
"
    );
}

#[test]
fn a_request_that_is_missing_or_hostile_does_not_command_the_terminal() {
    let mut hostile = entry("/a", JSON, r#"{"password":"a1"}"#);
    hostile["request"] =
        json!({"method": "GET\u{1b}[2J", "url": "https://loja.exemplo/\u{1b}[2J/a"});
    let mut missing = entry("/a", JSON, r#"{"password":"a1"}"#);
    missing["request"] = json!(null);
    let file = har(&[hostile, missing]);
    assert_eq!(
        examine(file.as_bytes()).results,
        "\
high    password             JSON  resposta 1  … https://loja.exemplo/…/a  password
high    password             JSON  resposta 2  (sem endereço)  password
2 respostas: 2 lidas, 0 em parte, 0 não lidas, 0 sem framework conhecido. 2 achados: 2 high
"
    );
    let lines = lines_of(&file);
    assert_eq!(lines[0]["method"], "…");
    assert_eq!(
        (&lines[2]["method"], &lines[2]["url"]),
        (&json!(null), &json!(null))
    );
}

#[test]
fn the_json_lines_come_out_while_the_file_is_still_being_read() {
    let filling = entry("/a.png", "image/png", &"a".repeat(200_000));
    let file = har(&[entry("/a", JSON, CLIENT), filling, entry("/b", JSON, "{}")]);
    let mut program = Command::new(env!("CARGO_BIN_EXE_hydraleak"))
        .args(["--format", "jsonl", "--har", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut results = program.stdout.take().unwrap();
    let mut input = program.stdin.take().unwrap();
    let (first, rest) = file.as_bytes().split_at(150_000);
    input.write_all(first).unwrap();
    input.flush().unwrap();
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut start = [0; 17];
        results.read_exact(&mut start).unwrap();
        sender.send(start).unwrap();
        results.read_to_end(&mut Vec::new()).unwrap();
    });
    let before_the_end = receiver.recv_timeout(Duration::from_secs(20));
    input.write_all(rest).unwrap();
    drop(input);
    assert_eq!(program.wait().unwrap().code(), Some(1));
    assert_eq!(before_the_end.as_ref(), Ok(br#"{"type":"finding""#));
}

#[test]
fn a_closed_output_ends_the_program_without_a_panic() {
    let entries = vec![entry("/a", JSON, CLIENT); 20_000];
    let folder = folder_with("closed-har", &[("a.har", har(&entries).as_bytes())]);
    for format in ["text", "jsonl"] {
        let mut program = Command::new(env!("CARGO_BIN_EXE_hydraleak"))
            .current_dir(&*folder)
            .args(["--format", format, "--har", "a.har"])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        drop(program.stdout.take());
        let mut messages = String::new();
        let mut errors = program.stderr.take().unwrap();
        errors.read_to_string(&mut messages).unwrap();
        assert_eq!(program.wait().unwrap().code(), Some(1), "{format}");
        assert_eq!(messages, "", "{format}");
    }
}

#[test]
fn a_closed_output_stops_the_reading_of_the_json_lines() {
    let file = har(&vec![entry("/a", JSON, CLIENT); 2_000]);
    let mut program = Command::new(env!("CARGO_BIN_EXE_hydraleak"))
        .args(["--format", "jsonl", "--har", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    drop(program.stdout.take());
    let mut input = program.stdin.take().unwrap();
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || sender.send(program.wait().unwrap().code()).unwrap());
    input.write_all(&file.as_bytes()[..file.len() - 9]).ok();
    let with_the_input_open = receiver.recv_timeout(Duration::from_secs(20));
    drop(input);
    assert_eq!(with_the_input_open, Ok(Some(1)));
}
