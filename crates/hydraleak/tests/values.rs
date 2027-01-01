mod running;

use std::path::Path;

use serde_json::{Value, json};

use running::{Answer, folder_with, read_json_lines, run};

const WARNING: &str = "aviso: o resultado traz os valores achados, que podem ser dado de terceiro; guarde-o como a própria página\n";
const END: &str = "</html>";

fn run_here(arguments: &[&str], input: &str) -> Answer {
    run(
        Path::new(env!("CARGO_MANIFEST_DIR")),
        arguments,
        input.as_bytes(),
    )
}

fn inertia(props: &Value) -> String {
    format!(
        r#"<script data-page="app" type="application/json">{{"component":"A","props":{props}}}</script>{END}"#
    )
}

fn har(bodies: &[&Value]) -> String {
    let texts: Vec<_> = bodies.iter().map(ToString::to_string).collect();
    har_with(&texts)
}

fn har_with(texts: &[String]) -> String {
    let entries: Vec<_> = texts
        .iter()
        .map(|text| {
            json!({
                "request": {"method": "GET", "url": "https://loja.exemplo/v1/a"},
                "response": {
                    "status": 200,
                    "headers": [],
                    "content": {"size": text.len(), "mimeType": "application/json", "text": text},
                },
            })
        })
        .collect();
    json!({"log": {"version": "1.2", "entries": entries}}).to_string()
}

fn show_page(props: &Value) -> String {
    let answer = run_here(&["--show-values", "--html", "-"], &inertia(props));
    assert_eq!(answer.messages, WARNING);
    answer.results
}

fn findings_in(arguments: &[&str], input: &str) -> Vec<Value> {
    let arguments = [&["--show-values", "--format", "jsonl"], arguments].concat();
    let mut lines = read_json_lines(&run_here(&arguments, input).results);
    lines.retain(|line| line["type"] == "finding");
    lines
}

#[test]
fn the_values_only_come_out_if_someone_asks_for_them() {
    let props = json!({"password": "inventada-1", "ana@loja.exemplo": [2]});
    let folder = folder_with(
        "values",
        &[
            ("a.html", inertia(&props).as_bytes()),
            ("b.har", har(&[&props]).as_bytes()),
        ],
    );
    for file in [["--html", "a.html"], ["--har", "b.har"]] {
        for format in ["text", "jsonl"] {
            let hidden = [&["--format", format], &file[..]].concat();
            let shown = run(&folder, &[&["--show-values"], &hidden[..]].concat(), b"");
            let hidden = run(&folder, &hidden, b"");
            assert_eq!((hidden.code, shown.code), (Some(1), Some(1)));
            assert_eq!((&*hidden.messages, &*shown.messages), ("", WARNING));
            for value in ["inventada-1", "ana@loja.exemplo"] {
                assert!(shown.results.contains(value), "{}", shown.results);
                assert!(!hidden.results.contains(value), "{}", hidden.results);
            }
            for field in ["\"value\":", "found_in", "valor:"] {
                assert!(!hidden.results.contains(field), "{}", hidden.results);
            }
        }
    }
}

#[test]
fn the_text_shows_the_value_under_the_line_of_the_finding() {
    let props = json!({
        "ana@loja.exemplo": [2],
        "isAdmin": true,
        "password": "a \"b\"\n\\c",
        "token": 81_234,
    });
    assert_eq!(
        show_page(&props),
        r#"medium  email-value          Inertia  (entrada padrão)  props["…0"]
        nome da chave: "ana@loja.exemplo"
low     admin-flag           Inertia  (entrada padrão)  props.isAdmin
        valor: true
high    password             Inertia  (entrada padrão)  props.password
        valor: "a \"b\"\n\\c"
medium  token                Inertia  (entrada padrão)  props.token
        valor: 81234
1 página: 1 lida, 0 em parte, 0 não lidas, 0 sem framework conhecido. 4 achados: 1 high, 2 medium, 1 low
"#
    );
}

#[test]
fn a_line_that_joins_many_places_shows_the_value_of_the_first() {
    let clients = json!({"data": [{"password": "inventada-1"}, {"password": "inventada-2"}]});
    let another = json!({"data": [{"password": "inventada-3"}]});
    let answer = run_here(
        &["--show-values", "--har", "-"],
        &har(&[&clients, &another]),
    );
    assert_eq!(
        answer.results,
        r#"high    password             JSON  resposta 1  GET https://loja.exemplo/v1/a  data[0].password (3 lugares, em 2 respostas)
        valor: "inventada-1"
2 respostas: 2 lidas, 0 em parte, 0 não lidas, 0 sem framework conhecido. 3 achados: 3 high
"#
    );
}

#[test]
fn each_framework_and_a_plain_json_give_the_value_that_was_found() {
    let pages_router = json!({"props": {"pageProps": {"password": "inventada-1"}}, "page": "/"});
    let livewire = json!({
        "data": {"user": [{"password": "inventada-1"}, {"s": "arr"}]},
        "memo": {"id": "a", "name": "a"},
        "checksum": "a",
    });
    let nuxt = json!([{"data": 1}, {"a": 2}, {"password": 3}, "inventada-1"]);
    let config = "<script>window.__NUXT__={};window.__NUXT__.config={public:{}}</script>";
    for (page, path) in [
        (
            inertia(&json!({"password": "inventada-1"})),
            "props.password",
        ),
        (
            inertia(&json!({"meta": json!({"password": "inventada-1"}).to_string()})),
            "props.meta.password",
        ),
        (
            format!(
                r#"<script id="__NEXT_DATA__" type="application/json">{pages_router}</script>{END}"#
            ),
            "props.pageProps.password",
        ),
        (
            format!(
                r#"<div wire:snapshot="{}"></div>{END}"#,
                livewire.to_string().replace('"', "&quot;")
            ),
            "data.user.password",
        ),
        (
            format!(r#"<script id="__NUXT_DATA__">{nuxt}</script>{config}{END}"#),
            "data.a.password",
        ),
    ] {
        let found = findings_in(&["--html", "-"], &page);
        assert_eq!(found.len(), 1, "{page}");
        assert_eq!(found[0]["key_path"], path);
        assert_eq!(found[0]["value"], "inventada-1", "{path}");
        assert_eq!(found[0]["found_in"], "value", "{path}");
        assert_eq!(found[0].get("value_length"), None, "{path}");
    }
    for (body, value, found_in) in [
        (
            json!({"password": "inventada-1"}),
            json!("inventada-1"),
            "value",
        ),
        (json!({"password": 81_234}), json!(81_234), "value"),
        (json!({"is_admin": true}), json!(true), "value"),
        (
            json!({"password": [null, ["", "a1"], "b2"]}),
            json!("a1"),
            "value",
        ),
        (
            json!({"contatos": ["Ana", "ana@loja.exemplo"]}),
            json!("ana@loja.exemplo"),
            "value",
        ),
        (
            json!("ana@loja.exemplo"),
            json!("ana@loja.exemplo"),
            "value",
        ),
        (
            json!({"ana%40loja.exemplo": 7}),
            json!("ana%40loja.exemplo"),
            "name",
        ),
        (
            json!({"ana@loja.exemplo": "bia@loja.exemplo"}),
            json!("bia@loja.exemplo"),
            "value",
        ),
    ] {
        let found = findings_in(&["--har", "-"], &har(&[&body]));
        assert_eq!(found.len(), 1, "{body}");
        assert_eq!(
            (&found[0]["value"], &found[0]["found_in"]),
            (&value, &json!(found_in)),
            "{body}"
        );
    }
}

#[test]
fn a_loose_text_that_is_data_gives_its_value() {
    let loose = har_with(&["ana@loja.exemplo".to_owned()]);
    let found = findings_in(&["--har", "-"], &loose);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0]["key_path"], "");
    assert_eq!(found[0]["value"], "ana@loja.exemplo");
}

#[test]
fn a_long_value_is_cut_and_says_how_long_it_is() {
    let exact = "é".repeat(200);
    let long = "é".repeat(201);
    assert!(show_page(&json!({"password": exact})).contains(&format!("valor: \"{exact}\"\n")));
    assert!(
        show_page(&json!({"password": long}))
            .contains(&format!("valor: \"{exact}\" (200 de 201 caracteres)\n"))
    );
    let most = 8 * 1024;
    for (size, length) in [(most, None), (most + 1, Some(json!(most + 1)))] {
        let page = inertia(&json!({"password": "a".repeat(size)}));
        let found = &findings_in(&["--html", "-"], &page)[0];
        assert_eq!(found["value"].as_str().unwrap().len(), most, "{size}");
        assert_eq!(found.get("value_length"), length.as_ref(), "{size}");
    }
    let page = inertia(&json!({"password": format!("a{}", "é".repeat(most))}));
    let found = &findings_in(&["--html", "-"], &page)[0];
    assert_eq!(found["value"].as_str().unwrap().len(), most - 1);
    assert_eq!(found["value_length"], most + 1);
    assert!(
        show_page(&json!({"password": "a".repeat(20_000)}))
            .contains("\" (200 de 20000 caracteres)\n")
    );
}

#[test]
fn a_small_answer_that_cites_a_long_value_many_times_shows_it_a_few_times() {
    let long = format!("{}@loja.exemplo", "a".repeat(7_000));
    let mut list = vec![json!({"data": 1}), (3..103).collect(), json!(long)];
    list.extend(vec![json!({"email": 2}); 100]);
    let text = Value::from(list).to_string();
    let size = text.len();
    let file = har_with(&[text]).replace("/v1/a", "/_payload.json");
    let found = findings_in(&["--har", "-"], &file);
    let shown = found.iter().filter_map(|line| line["value"].as_str());
    assert_eq!(found.len(), 100);
    assert_eq!(shown.count(), 10 * size / long.len());
}

#[test]
fn a_hostile_value_does_not_command_the_terminal() {
    let hostile = "a\u{1b}[2K\r\t\u{202e}\u{200b}b";
    assert!(
        show_page(&json!({"password": hostile}))
            .contains(r#"valor: "a\u{1b}[2K\r\t\u{202e}\u{200b}b""#)
    );
    let page = inertia(&json!({"password": hostile}));
    let arguments = ["--show-values", "--format", "jsonl", "--html", "-"];
    let answer = run_here(&arguments, &page);
    assert!(answer.results.is_ascii());
    assert_eq!(read_json_lines(&answer.results)[0]["value"], hostile);
}
