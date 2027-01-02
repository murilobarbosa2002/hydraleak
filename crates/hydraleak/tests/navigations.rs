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
    run(folder, &["--format", format, "--har", "-"], file)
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
não lida: resposta 7, GET https://loja.exemplo/v1/perdida: o corpo se perdeu, e o arquivo mostra que havia um
examinada em parte: resposta 23, GET https://loja.exemplo/pedidos: o Inertia busca depois: total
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
    let at_the_end: Vec<_> = lines
        .iter()
        .rev()
        .take(3)
        .map(|line| &line["entry"])
        .collect();
    assert_eq!(at_the_end, [&json!(null), &json!(23), &json!(7)]);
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
fn a_livewire_answer_with_a_skipped_component_is_not_a_clean_one() {
    let child = r#"<div wire:snapshot="{&quot;data&quot;:{&quot;password&quot;:&quot;inventada-1&quot;}}">"#;
    let update = json!({
        "components": [
            {"snapshot": r#"{"data":{"total":1}}"#, "effects": {"html": child}},
            {"skip": true, "id": "b2"},
        ],
        "assets": [],
    });
    let update = entry("/livewire/update", JSON, &update.to_string());
    let answer = examine(har(&[update]).as_bytes());
    assert_eq!(answer.code, Some(2));
    assert_eq!(
        answer.messages,
        "não lida: resposta 1, GET https://loja.exemplo/livewire/update: \
         o update do Livewire ainda não é lido por esta versão\n"
    );
}

#[test]
fn a_known_format_with_another_type_is_not_a_clean_answer() {
    let child =
        r#"<div wire:initial-data="{&quot;data&quot;:{&quot;password&quot;:&quot;a1&quot;}}">"#;
    let of_livewire = json!({
        "effects": {"html": child, "dirty": []},
        "serverMemo": {"checksum": "a"},
    });
    let of_the_router = r#"[{"_1":2},"routes/a",{"_3":4},"data",{"_5":6},"password","a1"]"#;
    let clean = entry("/v1/loja", JSON, r#"{"nome":"Loja"}"#);
    let stream = "application/octet-stream";
    for (address, media_type, body, name) in [
        ("/a.data", stream, of_the_router, "Remix e React Router"),
        (
            "/livewire/message/a",
            JSON,
            &of_livewire.to_string(),
            "Livewire (2 ou anterior)",
        ),
        (
            "/a.txt",
            "text/plain",
            "0:{\"password\":\"a1\"}\n",
            "Next.js (App Router)",
        ),
        (
            "/a/state.js",
            "text/javascript",
            "window.__NUXT__={password:\"a1\"};",
            "Nuxt (payload em JavaScript)",
        ),
    ] {
        let answer = examine(har(&[clean.clone(), entry(address, media_type, body)]).as_bytes());
        assert_eq!(answer.code, Some(2), "{name}");
        assert_eq!(
            answer.messages,
            format!(
                "não lida: resposta 2, GET https://loja.exemplo{address}: \
                 {name} ainda não é lido por esta versão\n"
            )
        );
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
    let never_answered = with(
        without_a_body(entry("/a", JSON, ""), 0),
        "/response/status",
        json!(0),
    );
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
            "without-responses",
            "o arquivo não tem nenhuma resposta; confira se o site abriu e grave de novo, com a aba de rede aberta antes dele",
        ),
        (
            har(&[never_answered]).into(),
            1,
            "without-responses",
            "o arquivo não tem nenhuma resposta; confira se o site abriu e grave de novo, com a aba de rede aberta antes dele",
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
        assert_eq!(
            answer.messages,
            format!("não lida: (entrada padrão): {sentence}\n")
        );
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
não lida: (entrada padrão): o arquivo está cortado, e só o que veio antes foi examinado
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
        (
            in_base64("YWJjZ"),
            "o corpo está num base64 inválido",
            "invalid-base64",
        ),
        (
            entry("/a", JSON, &large),
            "o corpo passa de 50 MiB",
            "body-too-large",
        ),
    ] {
        let answer = examine_as("jsonl", har(&[entry]).as_bytes());
        let reasons = &read_json_lines(&answer.results)[0]["reasons"];
        assert_eq!(reasons[0]["code"], code);
        let expected = format!("não lida: resposta 1, GET https://loja.exemplo/a: {sentence}\n");
        assert_eq!(answer.messages, expected);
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
fn a_key_of_a_provider_in_an_address_never_comes_out() {
    let letters = "exemploinventado";
    let key = ["sk", "_live_", letters].concat();
    let page = format!(
        r#"<!doctype html><html><script type="application/json" data-nuxt-data="a" data-src="/p/chave-{key}/_payload.json">[{{"state":1}},{{}}]</script></html>"#
    );
    let file = har(&[
        entry(&format!("/v1/chaves/{key}/uso"), JSON, CLIENT),
        entry(&format!("/v1/cortada/{key}"), JSON, "{"),
        without_a_body(entry(&format!("/v1/perdida/{key}"), JSON, ""), 900),
        entry(&format!("/conta/{key}"), "text/html", &page),
    ]);
    for format in ["text", "jsonl"] {
        let answer = examine_as(format, file.as_bytes());
        let whole = [answer.results, answer.messages]
            .concat()
            .replace(r"\u2026", "…");
        assert!(whole.contains("/v1/chaves/…/uso"), "{whole}");
        assert!(whole.contains("/v1/cortada/…"), "{whole}");
        assert!(whole.contains("/v1/perdida/…"), "{whole}");
        assert!(whole.contains("/p/…/_payload.json"), "{whole}");
        assert!(!whole.contains(letters), "{whole}");
    }
}

#[test]
fn the_password_of_a_url_inside_an_address_never_comes_out() {
    for sign in ["/", ";", "?", "#"] {
        let url = format!("postgres://loja:ficticia{sign}forte@banco.exemplo/loja");
        let page = format!(
            r#"<!doctype html><html><script type="application/json" data-nuxt-data="a" data-src="/p/{url}">[{{"state":1}},{{}}]</script></html>"#
        );
        let file = har(&[
            entry(&format!("/v1/{url}"), JSON, CLIENT),
            entry(&format!("/v1/cortada/{url}"), JSON, "{"),
            without_a_body(entry(&format!("/v1/perdida/{url}"), JSON, ""), 900),
            entry(&format!("/conta/{url}"), "text/html", &page),
        ]);
        for format in ["text", "jsonl"] {
            let answer = examine_as(format, file.as_bytes());
            let whole = [answer.results, answer.messages]
                .concat()
                .replace(r"\u2026", "…");
            for route in ["/v1/", "/v1/cortada/", "/v1/perdida/", "/conta/", "/p/"] {
                let shown = format!("{route}postgres://…");
                assert!(whole.contains(&shown), "{shown}: {whole}");
            }
            assert!(!whole.contains("ficticia"), "{whole}");
        }
    }
}

#[test]
fn the_password_of_an_encoded_or_a_jdbc_url_in_an_address_never_comes_out() {
    for (url, shown) in [
        (
            "postgres%3A//loja%3Aficticia/bem/forte%40banco.exemplo/loja",
            "…//…/loja",
        ),
        (
            "jdbc:oracle:thin:loja/ficticia/bem/forte@//banco.exemplo:1521/loja",
            "jdbc:oracle:…",
        ),
        (
            "jdbc:sqlserver://banco.exemplo;user=loja;password=ficticia/bem/forte",
            "jdbc:sqlserver:…",
        ),
    ] {
        let page = format!(
            r#"<!doctype html><html><script type="application/json" data-nuxt-data="a" data-src="/p/{url}">[{{"state":1}},{{}}]</script></html>"#
        );
        let file = har(&[
            entry(&format!("/v1/{url}"), JSON, CLIENT),
            entry(&format!("/v1/cortada/{url}"), JSON, "{"),
            without_a_body(entry(&format!("/v1/perdida/{url}"), JSON, ""), 900),
            entry(&format!("/conta/{url}"), "text/html", &page),
        ]);
        for format in ["text", "jsonl"] {
            let answer = examine_as(format, file.as_bytes());
            let whole = [answer.results, answer.messages]
                .concat()
                .replace(r"\u2026", "…");
            for route in ["/v1/", "/v1/cortada/", "/v1/perdida/", "/conta/", "/p/"] {
                let shown = format!("{route}{shown}");
                assert!(whole.contains(&shown), "{shown}: {whole}");
            }
            for piece in ["ficticia", "bem", "forte"] {
                assert!(!whole.contains(piece), "{whole}");
            }
        }
    }
}

#[test]
fn a_key_of_a_provider_in_the_name_of_a_key_never_comes_out() {
    let letters = "exemploinventado";
    let key = ["sk", "_live_", letters].concat();
    let body = format!(r#"{{"/v1/chaves/{key}/uso":{CLIENT},"cache:{key}":"{{"}}"#);
    let file = har(&[entry("/v1/uso", JSON, &body)]);
    for format in ["text", "jsonl"] {
        let answer = examine_as(format, file.as_bytes());
        let whole = [answer.results, answer.messages]
            .concat()
            .replace(r"\u2026", "…");
        assert!(whole.contains(r"…0"), "{whole}");
        assert!(whole.contains("data[0].password"), "{whole}");
        assert!(!whole.contains(letters), "{whole}");
    }
}

#[test]
fn an_answer_of_odata_without_data_is_a_clean_one() {
    let orders = json!({
        "@odata.context": "https://api.loja.exemplo/$metadata#pedidos",
        "pedidos@odata.count": 3,
        "pedidos@odata.nextLink": "https://api.loja.exemplo/pedidos?$skip=10",
        "situacao@OData.Community.Display.V1.FormattedValue": "Aberto",
    });
    let answer = examine(har(&[entry("/v1/pedidos", JSON, &orders.to_string())]).as_bytes());
    assert_eq!(answer.code, Some(0));
    assert_eq!(
        answer.results,
        "1 resposta: 1 lida, 0 em parte, 0 não lidas, 0 sem framework conhecido. 0 achados\n"
    );
    let client = json!({"membros@delta": [{"password": "a1"}]});
    let answer = examine(har(&[entry("/v1/grupos", JSON, &client.to_string())]).as_bytes());
    assert_eq!(answer.code, Some(1));
    let line = "GET https://loja.exemplo/v1/grupos  [\"membros@delta\"][0].password\n";
    assert!(answer.results.contains(line), "{}", answer.results);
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
fn the_lines_of_two_queries_are_joined_only_if_they_have_the_same_name() {
    let client = json!({"password": "inventada-1"});
    let body = json!({"ROOT_QUERY": {
        r#"clientes({"nome":"maria"})"#: client,
        r#"clientes({"nome":"rita"})"#: client,
        r#"lojistas({"nome":"maria"})"#: client,
        "lojistas…": client,
    }});
    let file = har(&[entry("/v1/a", JSON, &body.to_string())]);
    let answer = examine(file.as_bytes());
    assert_eq!(
        answer.results,
        "\
high    password             JSON  resposta 1  GET https://loja.exemplo/v1/a  ROOT_QUERY[\"clientes…0\"].password (2 lugares)
high    password             JSON  resposta 1  GET https://loja.exemplo/v1/a  ROOT_QUERY[\"lojistas…2\"].password
high    password             JSON  resposta 1  GET https://loja.exemplo/v1/a  ROOT_QUERY[\"lojistas…\"].password
1 resposta: 1 lida, 0 em parte, 0 não lidas, 0 sem framework conhecido. 4 achados: 4 high
"
    );
    let with_brackets = json!({
        "a?x=1": {"b": {"c?x=1": client}},
        "a].b[c?x=1": client,
    });
    let answer = examine(har(&[entry("/v1/a", JSON, &with_brackets.to_string())]).as_bytes());
    assert!(!answer.results.contains("lugares"), "{}", answer.results);
    let lines = examine_as("jsonl", file.as_bytes()).results;
    assert_eq!(lines.matches("\"finding\"").count(), 4);
    assert!(
        !lines.contains("maria") && !lines.contains("rita"),
        "{lines}"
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

const DEFERRED: &str = include_str!("../../../testdata/inertia/adapter-3-deferred-safe.html");
const NESTED: &str = include_str!("../../../testdata/inertia/adapter-3-nested-deferred-safe.html");
const CACHED: &str = include_str!("../../../testdata/nuxt/nuxt-4-cached-safe.html");
const WITH_ITS_DATA: &str = include_str!("../../../testdata/nuxt/nuxt-4-safe.html");
const ORDERS: &str =
    r#"{"component":"Account","props":{"errors":{},"orders":[]},"url":"/conta-adiada"}"#;
const STATS: &str =
    r#"{"component":"Account","props":{"errors":{},"stats":null},"url":"/conta-adiada"}"#;
const NOTES: &str =
    r#"{"component":"Account","props":{"errors":{},"auth":{"notes":[]}},"url":"/conta-aninhada"}"#;
const PAYLOAD: &str = r#"[{"data":1},{"a":2},"b"]"#;

fn statuses(entries: &[Value]) -> Vec<(u64, String)> {
    let mut statuses: Vec<_> = lines_of(&har(entries))
        .iter()
        .filter(|line| line["type"] == "page")
        .map(|line| {
            let names = &line["reasons"][0]["names"];
            let status = line["status"].as_str().unwrap();
            let shown = if names.is_null() {
                status.to_owned()
            } else {
                format!("{status} {names}")
            };
            (line["entry"].as_u64().unwrap(), shown)
        })
        .collect();
    statuses.sort_unstable();
    statuses
}

#[test]
fn a_page_whose_later_data_is_in_the_file_was_read() {
    let of_inertia = [
        entry("/conta-adiada", "text/html", DEFERRED),
        entry("/conta-adiada", JSON, ORDERS),
        entry("/conta-adiada", JSON, STATS),
    ];
    let inside_another = [
        entry("/conta-aninhada", "text/html", NESTED),
        entry("/conta-aninhada", JSON, NOTES),
    ];
    let of_nuxt = [
        entry("/cached-account", "text/html", CACHED),
        entry("/cached-account/_payload.json", JSON, PAYLOAD),
    ];
    for entries in [&of_inertia[..], &inside_another, &of_nuxt] {
        let answer = examine(har(entries).as_bytes());
        assert_eq!(answer.messages, "");
        let responses = entries.len();
        assert_eq!(
            answer.results,
            format!(
                "{responses} respostas: {responses} lidas, 0 em parte, 0 não lidas, 0 sem framework conhecido. 0 achados\n"
            )
        );
        assert_eq!(answer.code, Some(0));
        let page = &lines_of(&har(entries))[responses - 1];
        assert_eq!(
            (&page["entry"], &page["status"]),
            (&json!(1), &json!("read"))
        );
    }
}

#[test]
fn what_did_not_come_is_still_missing() {
    let page = || entry("/conta-adiada", "text/html", DEFERRED);
    let read = |entry: u64| (entry, "read".to_owned());
    let missing = |entry: u64, names: &str| (entry, format!("partial {names}"));
    let both = r#"["orders","stats"]"#;
    assert_eq!(
        statuses(&[page(), entry("/conta-adiada", JSON, ORDERS)]),
        [missing(1, r#"["stats"]"#), read(2)]
    );
    assert_eq!(
        statuses(&[entry("/conta-adiada", JSON, ORDERS), page()]),
        [read(1), missing(2, both)]
    );
    for (address, body) in [
        ("/conta-adiada", ORDERS.replace("Account", "Outra")),
        ("/conta-adiada", ORDERS.replace("/conta-adiada", "/outra")),
        ("/conta-adiada", ORDERS.replace("\"orders\"", "\"pedidos\"")),
        ("/conta-adiada", r#"{"orders":[],"stats":[]}"#.to_owned()),
    ] {
        let found = statuses(&[page(), entry(address, JSON, &body)]);
        assert_eq!(found, [missing(1, both), read(2)], "{body}");
    }
    let mut of_another_site = entry("/", JSON, ORDERS);
    of_another_site["request"]["url"] = json!("https://outro.exemplo/conta-adiada");
    assert_eq!(
        statuses(&[page(), of_another_site]),
        [missing(1, both), read(2)]
    );
    let cut = entry("/conta-adiada", JSON, &ORDERS[..ORDERS.len() - 2]);
    let lost = without_a_body(entry("/conta-adiada", JSON, ""), 9);
    for not_read in [cut, lost] {
        assert_eq!(
            statuses(&[page(), not_read]),
            [missing(1, both), (2, "unread".to_owned())]
        );
    }
}

#[test]
fn an_address_without_a_slash_at_the_start_shows_nothing_of_the_missing_data() {
    let page = CACHED.replace(
        "/cached-account/_payload.json",
        "./veiculos/ABC1D23/_payload.json",
    );
    let file = har(&[entry("/veiculos/ABC1D23", "text/html", &page)]);
    let answer = examine(file.as_bytes());
    assert_eq!(
        answer.messages,
        "examinada em parte: resposta 1, GET https://loja.exemplo/veiculos/…: o Nuxt busca depois: (nome omitido)\n"
    );
    let lines = lines_of(&file);
    assert_eq!(lines[0]["reasons"][0]["names"], json!(["…"]));
}

#[test]
fn the_file_of_nuxt_has_to_be_the_one_the_page_cites() {
    let page = |address: &str| {
        let html = CACHED.replace("/cached-account/_payload.json", address);
        entry("/cached-account", "text/html", &html)
    };
    let file = |address: &str| entry(address, JSON, PAYLOAD);
    for (cited, asked, came) in [
        (
            "/a/_payload.json?pagina=1&amp;_b=x",
            "/a/_payload.json?pagina=1&_b=x",
            true,
        ),
        (
            "/a/_payload.json?pagina=1",
            "/a/_payload.json?pagina=2",
            false,
        ),
        ("/a/_payload.json", "/b/_payload.json", false),
        ("/a/_payload.json", "/a/_payload.json#x", true),
        (
            "https://loja.exemplo/a/_payload.json",
            "/a/_payload.json",
            true,
        ),
        ("//loja.exemplo/a/_payload.json", "/a/_payload.json", true),
        (
            "https://cdn.exemplo/a/_payload.json",
            "/a/_payload.json",
            false,
        ),
        ("/caf\u{e9}/_payload.json", "/caf%C3%A9/_payload.json", true),
        ("a/_payload.json", "/a/_payload.json", false),
        ("/a%2Fb/_payload.json", "/a/b/_payload.json", false),
        (
            "/a/_payload.json?q=a%26b=1",
            "/a/_payload.json?q=a&b=1",
            false,
        ),
        ("/caf%E9/_payload.json", "/caf%E8/_payload.json", false),
        (
            "/a/_payload.json?u=https://x.exemplo/",
            "/a/_payload.json?u=https://x.exemplo/",
            true,
        ),
        ("/a/_payload.json?q=a b", "/a/_payload.json?q=a%20b", true),
        (
            "https://LOJA.exemplo/a/_payload.json",
            "/a/_payload.json",
            true,
        ),
    ] {
        let found = statuses(&[page(cited), file(asked)]);
        assert_eq!(found[0].1 == "read", came, "{cited} {asked} {found:?}");
        assert_eq!(found[1].1, "read");
    }
    for (media_type, body) in [
        (JSON, r#"[{"prerenderedAt":1},7]"#),
        (JSON, r#"[{"data":-1}]"#),
        (JSON, r#"[{"data":1},"erro"]"#),
        (JSON, r#"[{"data":1},{"a":99,"b":2},"b"]"#),
        (JSON, r#"{"error":true}"#),
        ("text/html", WITH_ITS_DATA),
    ] {
        let answer = entry("/cached-account/_payload.json", media_type, body);
        let found = statuses(&[page("/cached-account/_payload.json"), answer]);
        assert!(found[0].1.starts_with("partial"), "{body} {found:?}");
    }
}

#[test]
fn a_page_missing_something_else_is_still_read_in_part() {
    let cut = DEFERRED.replace("</html>", "");
    let answer = examine(
        har(&[
            entry("/conta-adiada", "text/html", &cut),
            entry("/conta-adiada", JSON, ORDERS),
            entry("/conta-adiada", JSON, STATS),
        ])
        .as_bytes(),
    );
    assert_eq!(
        answer.messages,
        "examinada em parte: resposta 1, GET https://loja.exemplo/conta-adiada: a página parece cortada, porque não tem </html>\n"
    );
}

#[test]
fn a_completed_page_still_says_what_was_not_read_in_a_text() {
    let page = DEFERRED.replace(r#""props":{"#, r#""props":{"meta":"{\"a\":","#);
    let answer = examine(
        har(&[
            entry("/conta-adiada", "text/html", &page),
            entry("/conta-adiada", JSON, ORDERS),
            entry("/conta-adiada", JSON, STATS),
        ])
        .as_bytes(),
    );
    assert_eq!(
        answer.messages,
        "examinada em parte: resposta 1, GET https://loja.exemplo/conta-adiada: o Inertia guarda em props.meta um JSON que não foi lido (cortado)\n"
    );
}

#[test]
fn a_completed_page_still_says_that_only_the_first_findings_came_out() {
    let text = Value::from_iter((0..30).map(|number| (format!("cpf {number}"), 2))).to_string();
    let list = json!([{"state": 1}, vec![2; 300], text]).to_string();
    let page = CACHED.replace(
        "</html>",
        &format!(r#"<script data-nuxt-data="a" type="application/json">{list}</script></html>"#),
    );
    let answer = examine(
        har(&[
            entry("/cached-account", "text/html", &page),
            entry("/cached-account/_payload.json", JSON, PAYLOAD),
        ])
        .as_bytes(),
    );
    assert_eq!(
        answer.messages,
        "examinada em parte: resposta 1, GET https://loja.exemplo/cached-account: o Nuxt repete demais os mesmos dados, e só os primeiros achados saíram\n"
    );
}

#[test]
fn two_apps_in_a_page_wait_each_for_its_own_data() {
    let of_inertia = |component: &str| {
        DEFERRED
            .replace("Account", component)
            .replace("<!doctype html>", "")
            .replace("</html>", "")
    };
    let page = format!(
        "<!doctype html>{}{}</html>",
        of_inertia("Um"),
        of_inertia("Outro")
    );
    let all = r#"{"component":"Um","props":{"orders":[],"stats":[]},"url":"/conta-adiada"}"#;
    let of_the_other = all.replace("Um", "Outro");
    let address = "/cached-account/_payload.json";
    let tag = |query: &str| {
        CACHED
            .replace(address, &format!("{address}?{query}"))
            .replace("</html>", "")
    };
    let nuxt = format!("{}{}</html>", tag("a=1"), tag("a=2"));
    for (page, answers) in [
        (
            page,
            [("/conta-adiada", all), ("/conta-adiada", &of_the_other)],
        ),
        (
            nuxt,
            [
                ("/cached-account/_payload.json?a=1", PAYLOAD),
                ("/cached-account/_payload.json?a=2", PAYLOAD),
            ],
        ),
    ] {
        let page = entry("/", "text/html", &page);
        let page = with(
            page,
            "/request/url",
            json!("https://loja.exemplo/conta-adiada"),
        );
        let answers = answers.map(|(address, body)| entry(address, JSON, body));
        let [first, second] = answers;
        let found = statuses(&[page.clone(), first.clone()]);
        assert!(found[0].1.starts_with("partial"), "{found:?}");
        let found = statuses(&[page, first, second]);
        assert_eq!(found[0].1, "read", "{found:?}");
    }
}

#[test]
fn the_lines_of_a_large_result_are_written_before_the_end_of_the_file() {
    let small = entry("/a", JSON, r#"{"password":"a1"}"#);
    let large = |last: char| {
        let client = |number| {
            let client = json!({"token": "a1", "nome": "b".repeat(700)});
            (format!("a{number}"), client)
        };
        let clients: Value = (0..1000).map(client).collect();
        let key = format!("{}{last}", "clientes_".repeat(700));
        entry("/a", JSON, &json!({key: clients}).to_string())
    };
    let mut entries = vec![small.clone()];
    entries.extend(('a'..='f').map(large));
    entries.push(small);
    let answer = examine(har(&entries).as_bytes());
    let of_the_small: Vec<_> = answer
        .results
        .lines()
        .filter(|line| line.starts_with("high"))
        .collect();
    assert_eq!(
        of_the_small,
        [
            "high    password             JSON  resposta 1  GET https://loja.exemplo/a  password",
            "high    password             JSON  resposta 8  GET https://loja.exemplo/a  password",
        ]
    );
}

fn a_small_answer_with_many_long_paths(number: u8) -> Value {
    let letter = char::from(b'a' + number);
    let clients: Value = (0..1_200)
        .map(|client| (format!("{}{client}", "k".repeat(4)), json!({"cpf": 2})))
        .collect();
    let body = (0..100).fold(
        clients,
        |inside, depth| json!({format!("{depth:é<41}"): inside}),
    );
    entry(&format!("/v1/{letter}"), JSON, &body.to_string())
}

#[test]
fn small_answers_with_many_long_paths_do_not_write_a_huge_result() {
    let entries: Vec<_> = (0..4).map(a_small_answer_with_many_long_paths).collect();
    let file = har(&entries);
    for (format, most_times) in [("text", 20), ("jsonl", 60)] {
        let answer = examine_as(format, file.as_bytes());
        assert_eq!((answer.code, &*answer.messages), (Some(1), ""));
        assert!(
            answer.results.len() < most_times * file.len(),
            "{format}: {} de um arquivo de {}",
            answer.results.len(),
            file.len()
        );
    }
    let mut lines = lines_of(&file);
    lines.retain(|line| line["type"] == "finding");
    assert_eq!(lines.len(), 4 * 1_200);
    for of_an_answer in lines.chunks(1_200) {
        assert!(of_an_answer[0]["key_path"].is_string());
        assert!(of_an_answer[1_199]["key_path"].is_null());
    }
}

const MANY_FINDINGS_OF_NUXT: &str = r#"{"code":"too-many-findings","framework":"nuxt"}"#;

#[test]
fn a_small_file_of_nuxt_that_cites_a_json_many_times_does_not_write_a_huge_result() {
    let names = ["cpfPwd", "pwdCpf", "cpf_pwd", "pwd_cpf", "CPFPwd", "PWDCpf"];
    let text = Value::from_iter(names.map(|name| (name, 2))).to_string();
    let list = json!([{"data": 1}, vec![2; 100], vec![3; 100], text]);
    let file = har(&[entry("/a/_payload.json", JSON, &list.to_string())]);
    let answer = examine_as("jsonl", file.as_bytes());
    assert_eq!(answer.code, Some(1));
    assert!(
        answer.results.len() < 200 * file.len(),
        "{} de um arquivo de {}",
        answer.results.len(),
        file.len()
    );
    assert!(answer.results.contains(r#""code":"payload-too-large""#));
    assert!(answer.results.contains(MANY_FINDINGS_OF_NUXT));
}

#[test]
fn many_maps_of_nuxt_with_the_same_names_do_not_write_a_huge_result() {
    let maps = 10;
    let names = 40;
    let first_name = maps + 3;
    let values = ["529.982.247-25", "ana@loja.exemplo", "a://:b@c"];
    let pairs = (first_name..first_name + names).flat_map(|name| [json!(name), json!(maps + 2)]);
    let map: Value = [json!("Map")].into_iter().chain(pairs).collect();
    let first_value = first_name + names;
    let mut list = vec![json!({"data": 1}), Value::from_iter(2..maps + 2)];
    list.extend(vec![map; maps]);
    list.push(Value::from_iter(first_value..first_value + values.len()));
    list.extend((0..names).map(|name| json!(format!("cpf pwd {name}"))));
    list.extend(values.map(Value::from));
    let body = Value::from(list).to_string();
    let lines = lines_of(&har(&[entry("/a/_payload.json", JSON, &body)]));
    let found = lines.iter().filter(|line| line["type"] == "finding");
    assert_eq!(found.count(), body.len() / 2);
    let page = lines.iter().find(|line| line["type"] == "page").unwrap();
    assert!(page.to_string().contains(MANY_FINDINGS_OF_NUXT), "{page}");
}

#[test]
fn a_page_that_repeats_its_data_says_that_only_the_first_findings_came_out() {
    let text = Value::from_iter((0..30).map(|number| (format!("cpf {number}"), 2))).to_string();
    let list = json!([{"data": 1}, vec![2; 200], text]).to_string();
    let answer = examine_as(
        "text",
        har(&[entry("/a/_payload.json", JSON, &list)]).as_bytes(),
    );
    assert_eq!(answer.code, Some(1));
    assert_eq!(
        answer.messages,
        "examinada em parte: resposta 1, GET https://loja.exemplo/a/_payload.json: o Nuxt repete demais os mesmos dados, e só os primeiros achados saíram\n"
    );
    let found = format!("{} achados: {0} medium", list.len() / 2);
    assert!(answer.results.contains(&found), "{}", answer.results);
}

#[test]
fn a_list_of_nuxt_that_shares_a_json_in_every_line_keeps_every_finding() {
    let shared = json!({"cpf": "529.982.247-25", "password": "a1", "note": "x".repeat(900)});
    let lines = 50;
    let mut list = vec![
        json!({"data": 1}),
        Value::from_iter(3..3 + lines),
        Value::from(shared.to_string()),
    ];
    list.extend((0..lines).map(|_| json!({"settings": 2})));
    let body = Value::from(list).to_string();
    let lines = lines_of(&har(&[entry("/a/_payload.json", JSON, &body)]));
    let found = lines.iter().filter(|line| line["type"] == "finding");
    assert_eq!(found.count(), 50 * 3);
    let page = lines.iter().find(|line| line["type"] == "page").unwrap();
    assert_eq!(page["status"], "read", "{page}");
}

#[test]
fn an_answer_with_nothing_but_data_keeps_every_path_and_every_value() {
    let client = json!({"usuario": {"cpf": "529.982.247-25"}});
    let pages = json!([{"items": vec![client; 200]}]);
    let queries = json!([{"state": {"data": {"pages": pages}}}]);
    let body = json!({"props": {"pageProps": {"dehydratedState": {"queries": queries}}}});
    let file = har(&[entry("/v1/clientes", JSON, &body.to_string())]);
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"));
    let arguments = ["--show-values", "--format", "jsonl", "--har", "-"];
    let mut lines = read_json_lines(&run(folder, &arguments, file.as_bytes()).results);
    lines.retain(|line| line["type"] == "finding");
    assert_eq!(lines.len(), 2 * 200);
    for line in lines {
        assert!(
            line["key_path"].is_string() && line["value"].is_string(),
            "{line}"
        );
    }
}

#[test]
fn data_in_a_json_kept_as_a_text_is_found_in_every_form() {
    let client = json!({"email": "ana@loja.exemplo", "password": "inventada-1"}).to_string();
    let twice = json!({"data": {"client": client}}).to_string();
    let emails = json!(["ana@loja.exemplo", "bia@loja.exemplo"]).to_string();
    for (body, places) in [
        (
            json!({"data": [{"id": 1, "meta": client}]}),
            vec!["data[0].meta.email", "data[0].meta.password"],
        ),
        (
            json!({"d": format!("\n[{client}] ")}),
            vec!["d[0].email", "d[0].password"],
        ),
        (
            json!({"urqlState": {"1": {"data": twice}}}),
            vec![
                "urqlState[\"1\"].data.data.client.email",
                "urqlState[\"1\"].data.data.client.password",
            ],
        ),
        (json!([client]), vec!["[0].email", "[0].password"]),
        (json!(client), vec!["email", "password"]),
        (
            json!({"d": Value::from(client.as_str()).to_string()}),
            vec!["d.email", "d.password"],
        ),
        (json!({"value": emails}), vec!["value"]),
        (json!({"values": [emails]}), vec!["values[0]"]),
        (json!(emails), vec![""]),
        (json!({"password": client}), {
            vec!["password", "password.email", "password.password"]
        }),
    ] {
        let file = har(&[entry("/v1/pedidos", JSON, &body.to_string())]);
        let lines = lines_of(&file);
        let mut found: Vec<_> = lines
            .iter()
            .filter(|line| line["type"] == "finding")
            .map(|line| line["key_path"].as_str().unwrap())
            .collect();
        found.sort_unstable();
        assert_eq!(found, places, "{body}");
        let page = lines.iter().find(|line| line["type"] == "page").unwrap();
        assert_eq!(page["status"], "read", "{body}");
    }
}

#[test]
fn a_json_kept_as_a_text_that_was_not_opened_leaves_the_answer_in_part() {
    let deep = format!("{}{}", "[".repeat(200), "]".repeat(200));
    let large = format!("[\"{}\"]", "a".repeat(6 * 1024 * 1024));
    for (body, key_path, texts, failures, sentence) in [
        (
            json!({"meta": r#"{"password":"a1","b"#}),
            "meta",
            1,
            json!(["cut"]),
            "a resposta guarda em meta um JSON que não foi lido (cortado)",
        ),
        (
            json!({"a": deep, "b": ["[\n  {\"id\":"]}),
            "a",
            2,
            json!(["cut", "invalid-json"]),
            "a resposta guarda em a e em mais 1 texto um JSON que não foi lido (cortado, JSON inválido)",
        ),
        (
            json!({"a": r#"{"nome":"Ana \ud83d"}"#}),
            "a",
            1,
            json!(["invalid-json"]),
            "a resposta guarda em a um JSON que não foi lido (JSON inválido)",
        ),
        (
            json!({"a": json!([large]).to_string()}),
            "a[0]",
            1,
            json!(["too-large"]),
            "a resposta guarda em a[0] um JSON que não foi lido (grande demais)",
        ),
        (
            json!("[{\"id\":1},"),
            "",
            1,
            json!(["cut"]),
            "a resposta guarda em (raiz) um JSON que não foi lido (cortado)",
        ),
    ] {
        let answer = examine_as(
            "jsonl",
            har(&[entry("/a", JSON, &body.to_string())]).as_bytes(),
        );
        assert_eq!(
            answer.messages,
            format!("examinada em parte: resposta 1, GET https://loja.exemplo/a: {sentence}\n")
        );
        let page = &read_json_lines(&answer.results)[0];
        assert_eq!(page["status"], "partial");
        assert_eq!(
            page["reasons"],
            json!([{
                "code": "json-in-text-not-read",
                "framework": "json",
                "key_path": key_path,
                "texts": texts,
                "failures": failures,
            }])
        );
        assert_eq!(answer.code, Some(2));
    }
}

#[test]
fn a_quoted_json_that_was_cut_is_said_in_any_type_of_response() {
    let quoted = Value::from(r#"{"password":"inventada-1","b":"#).to_string();
    let without_the_last_quote = &quoted[..quoted.len() - 1];
    for (media_type, body) in [
        (JSON, quoted.as_str()),
        ("text/plain", &quoted),
        ("text/html", &quoted),
        ("", &quoted),
        ("text/plain", without_the_last_quote),
        ("text/html", without_the_last_quote),
    ] {
        let answer = examine(har(&[entry("/a", media_type, body)]).as_bytes());
        assert_eq!(
            answer.messages,
            "examinada em parte: resposta 1, GET https://loja.exemplo/a: a resposta guarda em (raiz) um JSON que não foi lido (cortado)\n",
            "{media_type}"
        );
    }
}

#[test]
fn a_json_in_a_text_is_only_a_translation_if_it_has_nothing_but_texts() {
    let with_a_user = json!({"id": 7, "password": "flamengo"}).to_string();
    let of_the_screen = json!({"login": {"password": "Senha"}}).to_string();
    for (text, code) in [(with_a_user, 1), (of_the_screen, 0)] {
        let body = json!({"d": text}).to_string();
        let answer = examine(har(&[entry("/locales/7", JSON, &body)]).as_bytes());
        assert_eq!(answer.code, Some(code), "{text}");
    }
}

#[test]
fn a_text_that_only_looks_like_a_json_is_a_common_text() {
    let body = json!({
        "a": "{nome}",
        "b": "[FedEx] entrega",
        "c": "{{variables.hostname}}",
        "d": "{",
        "e": "[1] feito",
        "f": "{}",
        "g": "[]",
        "h": "{\"a\":1} e mais",
        "i": "[a-z]+",
        "password": "[]",
    });
    let answer = examine(har(&[entry("/a", JSON, &body.to_string())]).as_bytes());
    assert_eq!(answer.messages, "");
    assert_eq!(answer.code, Some(0));
}
