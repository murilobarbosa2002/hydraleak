use crate::data_in_names::{START_OF_AN_IPV6, has_a_uuid, has_an_identifier, looks_like_data};
use crate::extraction::HIDDEN_NAME;
use crate::rules::Rules;

const STARTS_OF_AN_ADDRESS: [&str; 3] = ["/", "http://", "https://"];
const SCHEMES_WITH_A_HOST: [&str; 4] = ["http", "https", "ws", "wss"];
const SIGNS_BETWEEN_WORDS: [char; 4] = ['-', '_', '.', ':'];
const MOST_DIGITS_AFTER_A_WORD: usize = 3;
const LONGEST_WORD: usize = 40;
const LONGEST_WORD_WITH_DIGITS: usize = 12;
const LONGEST_HOST: usize = 253;
const LONGEST_PART_OF_A_HOST: usize = 40;
const MOST_DIGITS_OF_A_PORT: usize = 5;
const MOST_BYTES_SHOWN: usize = 300;
const LONGEST_METHOD: usize = 20;
const DIGIT_OF_A_LONG_NUMBER: &str = "#";
const SHORTEST_END_OF_A_SCHEME: &str = ":/";
const STAGES_OF_A_VERSION: [&str; 3] = ["alpha", "beta", "rc"];

pub(crate) fn is_an_address(name: &str) -> bool {
    STARTS_OF_AN_ADDRESS
        .iter()
        .any(|start| name.starts_with(start))
}

#[must_use]
pub(crate) fn hide_the_passwords(address: &str) -> String {
    let last_at = address.rfind('@');
    let mut shown = String::with_capacity(address.len());
    let mut rest = address;
    while let Some(scheme) = rest.find(SHORTEST_END_OF_A_SCHEME) {
        let inside = rest[scheme + SHORTEST_END_OF_A_SCHEME.len()..].trim_start_matches('/');
        shown.push_str(&rest[..rest.len() - inside.len()]);
        let start = address.len() - inside.len();
        let end_of_the_password = last_at.filter(|at| *at >= start);
        let has_a_password = after_the_user(inside)
            .is_some_and(|after| end_of_the_password.is_some() || may_be_a_password(after));
        rest = if has_a_password {
            shown.push_str(HIDDEN_NAME);
            end_of_the_password.map_or("", |at| after_the_server(&address[at + 1..]))
        } else {
            inside
        };
    }
    shown.push_str(rest);
    shown
}

#[must_use]
pub fn show_address(url: &str, rules: &Rules) -> String {
    let url = url.split(['?', '#']).next().unwrap_or_default();
    if url.starts_with('/') {
        return show_path(url, String::new(), rules);
    }
    let Some((scheme, rest)) = url.split_once(':') else {
        return HIDDEN_NAME.to_owned();
    };
    let scheme = scheme.to_ascii_lowercase();
    if !SCHEMES_WITH_A_HOST.contains(&scheme.as_str()) {
        let is_a_word = is_a_word(&scheme);
        return format!(
            "{}:{HIDDEN_NAME}",
            if is_a_word { &scheme } else { HIDDEN_NAME }
        );
    }
    let rest = rest.trim_start_matches('/');
    let (authority, path) = rest.split_at(rest.find('/').unwrap_or(rest.len()));
    let host = authority.rsplit('@').next().unwrap_or_default();
    let start = format!("{scheme}://{}", show_host(host, rules));
    show_path(path, start, rules)
}

#[must_use]
pub fn show_method(method: &str) -> &str {
    let is_a_method = !method.is_empty()
        && method.len() <= LONGEST_METHOD
        && method.bytes().all(|letter| letter.is_ascii_alphabetic());
    if is_a_method { method } else { HIDDEN_NAME }
}

fn after_the_user(url: &str) -> Option<&str> {
    let piece = url.split('/').next().unwrap_or_default();
    if piece.starts_with(START_OF_AN_IPV6) {
        return None;
    }
    piece.split_once(':').map(|(_, after)| after)
}

fn may_be_a_password(text: &str) -> bool {
    !text.is_empty() && !is_a_port(text)
}

fn after_the_server(url: &str) -> &str {
    if after_the_user(url).is_some_and(may_be_a_password) {
        return "";
    }
    &url[url.find('/').unwrap_or(url.len())..]
}

fn show_host(host: &str, rules: &Rules) -> String {
    if host.len() > LONGEST_HOST {
        return HIDDEN_NAME.to_owned();
    }
    let (name, port) = match host.rsplit_once(':') {
        Some((name, port)) if is_a_port(port) => (name, Some(port)),
        Some(_) | None => (host, None),
    };
    let is_an_ipv6 = name.starts_with(START_OF_AN_IPV6)
        && name.ends_with(']')
        && name[1..name.len() - 1]
            .bytes()
            .all(|sign| sign.is_ascii_hexdigit() || sign == b':' || sign == b'.');
    let shown = if is_an_ipv6 {
        name.to_owned()
    } else {
        let marked = mark_long_numbers(name);
        let parts: Vec<_> = name
            .split('.')
            .zip(marked.split('.'))
            .map(|(part, marked)| {
                if marked.contains(DIGIT_OF_A_LONG_NUMBER) {
                    HIDDEN_NAME
                } else {
                    show_part_of_a_host(part, rules)
                }
            })
            .collect();
        parts.join(".")
    };
    match port {
        Some(port) => format!("{shown}:{port}"),
        None => shown,
    }
}

fn mark_long_numbers(host: &str) -> String {
    if is_an_ipv4(host) {
        return host.to_owned();
    }
    host.split_inclusive(char::is_alphabetic)
        .map(|up_to_a_letter| {
            if has_an_identifier(up_to_a_letter) {
                up_to_a_letter.replace(char::is_numeric, DIGIT_OF_A_LONG_NUMBER)
            } else {
                up_to_a_letter.to_owned()
            }
        })
        .collect()
}

fn is_an_ipv4(name: &str) -> bool {
    name.split('.').count() == 4
        && name.split('.').all(|part| {
            (1..=3).contains(&part.len()) && part.bytes().all(|sign| sign.is_ascii_digit())
        })
}

fn is_a_port(port: &str) -> bool {
    (1..=MOST_DIGITS_OF_A_PORT).contains(&port.len())
        && port.bytes().all(|sign| sign.is_ascii_digit())
}

fn show_part_of_a_host<'p>(part: &'p str, rules: &Rules) -> &'p str {
    let may_be_in_a_host = |sign: u8| sign.is_ascii_alphanumeric() || sign == b'-' || sign == b'_';
    let is_shown = part.len() <= LONGEST_PART_OF_A_HOST
        && part.bytes().all(may_be_in_a_host)
        && !has_a_uuid(part)
        && !rules.know_a_shape_inside(part);
    if is_shown { part } else { HIDDEN_NAME }
}

fn show_path(path: &str, start: String, rules: &Rules) -> String {
    let mut shown = start;
    for (position, part) in hide_the_passwords(path).split('/').enumerate() {
        if position > 0 {
            shown.push('/');
        }
        if shown.len() + part.len() > MOST_BYTES_SHOWN {
            shown.push_str(HIDDEN_NAME);
            break;
        }
        let name = part.split(';').next().unwrap_or_default();
        let is_shown =
            looks_like_a_route(name) && !looks_like_data(name) && !rules.know_a_shape_inside(name);
        shown.push_str(if is_shown { name } else { HIDDEN_NAME });
    }
    shown
}

fn looks_like_a_route(name: &str) -> bool {
    is_a_version(name)
        || name.split(SIGNS_BETWEEN_WORDS).all(|word| {
            word.is_empty() || is_a_word(word) || is_a_word_with_digits(word) || is_a_version(word)
        })
}

fn is_a_word(word: &str) -> bool {
    (1..=LONGEST_WORD).contains(&word.len()) && word.bytes().all(|sign| sign.is_ascii_alphabetic())
}

fn is_a_word_with_digits(word: &str) -> bool {
    let letters = word.trim_end_matches(|sign: char| sign.is_ascii_digit());
    letters.len() <= LONGEST_WORD_WITH_DIGITS
        && word.len() - letters.len() <= MOST_DIGITS_AFTER_A_WORD
        && is_a_word(letters)
}

fn is_a_version(name: &str) -> bool {
    let Some(numbers) = name.strip_prefix(['v', 'V']) else {
        return false;
    };
    let is_a_number = |text: &str| {
        (1..=MOST_DIGITS_AFTER_A_WORD).contains(&text.len())
            && text.bytes().all(|sign| sign.is_ascii_digit())
    };
    let has_a_stage = STAGES_OF_A_VERSION.iter().any(|stage| {
        numbers.split_once(stage).is_some_and(|(number, after)| {
            is_a_number(number) && (after.is_empty() || is_a_number(after))
        })
    });
    let has_few_numbers = numbers.split('.').count() <= 3;
    has_a_stage || has_few_numbers && numbers.split('.').all(is_a_number)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn show(url: &str) -> String {
        show_address(url, &Rules::of_the_project().unwrap())
    }

    fn keys_of_a_provider_with_only_letters() -> [String; 5] {
        let letters = "exemploinventado".repeat(3);
        [
            ["sk", "_live_", &letters[..16]].concat(),
            ["rk", "_live_", &letters[..32]].concat(),
            ["ghp", "_", &letters[..36]].concat(),
            ["AK", "IA", "EXEMPLOINVENTADO"].concat(),
            ["AS", "IA", "EXEMPLOINVENTADO"].concat(),
        ]
    }

    #[test]
    fn only_what_looks_like_a_route_is_shown() {
        for (url, shown) in [
            (
                "https://api.loja.exemplo/v1/clientes/52998224725",
                "https://api.loja.exemplo/v1/clientes/…",
            ),
            (
                "https://api.loja.exemplo/v1/clientes/529.982.247-25/pedidos/88121",
                "https://api.loja.exemplo/v1/clientes/…/pedidos/…",
            ),
            (
                "https://api.loja.exemplo/v1/empresas/11.222.333%2F0001-81",
                "https://api.loja.exemplo/v1/empresas/…",
            ),
            (
                "https://pix.banco.exemplo/api/v2/entries/ana@loja.exemplo",
                "https://pix.banco.exemplo/api/v2/entries/…",
            ),
            (
                "https://pix.banco.exemplo/api/v2/entries/ana%40loja.exemplo",
                "https://pix.banco.exemplo/api/v2/entries/…",
            ),
            (
                "https://pix.banco.exemplo/api/v2/entries/+5511900000000",
                "https://pix.banco.exemplo/api/v2/entries/…",
            ),
            (
                "https://loja.exemplo/veiculos/ABC1D23/multas",
                "https://loja.exemplo/veiculos/…/multas",
            ),
            (
                "https://loja.exemplo/documentos/3f0c8a52-1111-2222-3333-444455556666",
                "https://loja.exemplo/documentos/…",
            ),
            (
                "https://loja.exemplo/reset-password/9f86d081884c7d659a2feaa0c55ad015?email=ana%40loja.exemplo",
                "https://loja.exemplo/reset-password/…",
            ),
            (
                "https://loja.exemplo/conta;jsessionid=1A2B3C4D5E6F",
                "https://loja.exemplo/conta",
            ),
            (
                "https://loja.exemplo/clientes;cpf=52998224725/pedidos#ana",
                "https://loja.exemplo/clientes/pedidos",
            ),
            (
                "https://loja.exemplo/v1.0/users('ana@loja.exemplo')/messages",
                "https://loja.exemplo/v1.0/…/messages",
            ),
            (
                "https://ana:segredo@api.loja.exemplo/v1/conta",
                "https://api.loja.exemplo/v1/conta",
            ),
            (
                "https://loja.exemplo/redefinir-senha/AbCdEfGhIjKlMnOpQrStUv",
                "https://loja.exemplo/redefinir-senha/…",
            ),
            (
                "https://loja.exemplo/pacientes/Jo%C3%A3o%20Exemplo",
                "https://loja.exemplo/pacientes/…",
            ),
            (
                "https://loja.exemplo/a\u{1b}[2Kb/c",
                "https://loja.exemplo/…/c",
            ),
            ("https://lo\u{1b}ja.exemplo/c", "https://….exemplo/c"),
            (
                "data:application/json;base64,eyJzZW5oYSI6ImExIn0=",
                "data:…",
            ),
            ("blob:https://loja.exemplo/3f0c8a52", "blob:…"),
            ("file:///C:/Users/ana/sessao.html", "file:…"),
            ("a\u{1b}b:c", "…:…"),
            ("ana", "…"),
            ("", "…"),
            (
                "/clientes/52998224725/_payload.json?_b=lab",
                "/clientes/…/_payload.json",
            ),
            (
                "/clientes/11.222.333/0001-81/_payload.json",
                "/clientes/…/…/_payload.json",
            ),
        ] {
            assert_eq!(show(url), shown, "{url}");
        }
    }

    #[test]
    fn a_key_of_a_provider_is_hidden_even_with_only_letters() {
        for key in keys_of_a_provider_with_only_letters() {
            for (url, shown) in [
                (
                    format!("https://api.loja.exemplo/v1/chaves/{key}/uso"),
                    "https://api.loja.exemplo/v1/chaves/…/uso",
                ),
                (
                    format!("https://api.loja.exemplo/v1/{key};a=b?c=d"),
                    "https://api.loja.exemplo/v1/…",
                ),
                (format!("/v1/chave-{key}/uso"), "/v1/…/uso"),
                (format!("/v1/chave.{key}.json"), "/v1/…"),
                (format!("/v1/{key}:revogar"), "/v1/…"),
                (format!("/v1/chave{key}"), "/v1/…"),
                (
                    format!("https://{key}.loja.exemplo:8443/v1"),
                    "https://….loja.exemplo:8443/v1",
                ),
                (
                    format!("https://api.chave-{key}.loja.exemplo/v1"),
                    "https://api.….loja.exemplo/v1",
                ),
            ] {
                assert_eq!(show(&url), shown);
            }
        }
    }

    #[test]
    fn a_key_of_a_provider_with_digits_is_also_hidden_in_a_host() {
        let key = ["sk", "_live_", "exemploinventado12345678"].concat();
        assert_eq!(
            show(&format!("https://{key}.loja.exemplo/v1/{key}")),
            "https://….loja.exemplo/v1/…"
        );
    }

    #[test]
    fn a_word_that_only_starts_like_a_key_of_a_provider_is_a_route() {
        for url in [
            "https://loja.exemplo/v1/sk_live/rk_live_webhooks/ghp_actions",
            "https://asia-pacific.loja.exemplo/ASIA/AKIA/asiaticos",
            "https://sk_live.loja.exemplo/v1/task_live_dashboard",
        ] {
            assert_eq!(show(url), url);
        }
    }

    #[test]
    fn a_host_only_loses_what_is_a_long_number_or_an_identifier() {
        for (url, shown) in [
            (
                "https://52998224725.clientes.loja.exemplo/api/me",
                "https://….clientes.loja.exemplo/api/me",
            ),
            (
                "https://a1b2c3d4-e5f6-a7b8-c9d0-e1f2a3b4c5d6.loja.exemplo/",
                "https://….loja.exemplo/",
            ),
            (
                "https://529.982.247-25.loja.exemplo:8443/api",
                "https://….….….loja.exemplo:8443/api",
            ),
            (
                "https://3f0c8a52-1111-2222-3333-444455556666.loja.exemplo/",
                "https://….loja.exemplo/",
            ),
            (
                "https://loja-20261230.s3.us-east-1.nuvem.exemplo/a",
                "https://….s3.us-east-1.nuvem.exemplo/a",
            ),
            (
                "https://api.529.982.247-25.api1.loja.exemplo/a",
                "https://api.….….….api1.loja.exemplo/a",
            ),
            (
                "https://ec2-203-0-113-25.sa-east-1.compute.exemplo/a",
                "https://….sa-east-1.compute.exemplo/a",
            ),
            ("https://10.20.30.40:3000/a", "https://10.20.30.40:3000/a"),
        ] {
            assert_eq!(show(url), shown, "{url}");
        }
    }

    #[test]
    fn a_route_keeps_its_words_and_its_version() {
        for url in [
            "https://loja.exemplo",
            "https://loja.exemplo/",
            "https://loja.exemplo//a//b/",
            "http://192.168.0.10:8080/api/v1/usuarios",
            "http://[::1]:3000/api",
            "wss://loja.exemplo/ws",
            "https://loja.exemplo/oauth2/token",
            "https://loja.exemplo/api/v1.0/v2.10.3/v1beta1/v2alpha/v1rc2",
            "https://loja.exemplo/_next/data/meus-pedidos.json",
            "https://loja.exemplo/.well-known/openid-configuration",
            "https://loja.exemplo/v1/accounts:lookup",
            "https://loja.exemplo/usuarios/ana.exemplo/ana90",
        ] {
            assert_eq!(show(url), url);
        }
    }

    #[test]
    fn a_word_has_a_limit_of_letters_and_of_digits() {
        let word = |letters: usize, digits: &str| format!("/{}{digits}", "a".repeat(letters));
        for (path, is_shown) in [
            (word(40, ""), true),
            (word(41, ""), false),
            (word(12, "123"), true),
            (word(13, "1"), false),
            (word(1, "1234"), false),
            ("/v1234".to_owned(), false),
            ("/v1.2.3.4".to_owned(), false),
            ("/v1.".to_owned(), true),
            ("/v1beta1234".to_owned(), false),
            ("/v1gama1".to_owned(), false),
            ("/7".to_owned(), false),
            ("/2fa".to_owned(), false),
        ] {
            let shown = show(&path);
            assert_eq!(shown == path, is_shown, "{path}");
            assert_eq!(shown == "/…", !is_shown, "{path}");
        }
    }

    #[test]
    fn a_huge_address_is_cut_between_two_parts() {
        let shown = show(&format!(
            "https://loja.exemplo{}",
            "/pedidos".repeat(100_000)
        ));
        assert!(shown.ends_with("/pedidos/…"), "{shown}");
        assert!((280..=304).contains(&shown.len()), "{}", shown.len());
        let host = show(&format!("https://{}/a", "a.".repeat(100_000)));
        assert_eq!(host, "https://…/a");
    }

    #[test]
    fn the_password_of_a_url_inside_the_path_never_is_shown() {
        for (inside, shown) in [
            (
                "postgres://loja:ficticia/forte@banco.exemplo/loja",
                "postgres://…/loja",
            ),
            (
                "postgres://loja:ficticia;forte@banco.exemplo/loja",
                "postgres://…/loja",
            ),
            (
                "postgres://loja:ficticia?forte@banco.exemplo/loja",
                "postgres://…",
            ),
            (
                "postgres://loja:ficticia#forte@banco.exemplo/loja",
                "postgres://…",
            ),
            (
                "postgres://loja:ficticia/bem/forte@banco.exemplo/loja",
                "postgres://…/loja",
            ),
            (
                "postgres://loja:ficticia/bem?forte@banco.exemplo/loja",
                "postgres://…",
            ),
            (
                "postgres://loja:/ficticia@banco.exemplo/loja",
                "postgres://…/loja",
            ),
            ("postgres://loja:ficticia/forte@/loja", "postgres://…/loja"),
            (
                "postgres:/loja:ficticia/forte@banco.exemplo/loja",
                "postgres:/…/loja",
            ),
            (
                "redis://:ficticia/forte@cache.exemplo/fila",
                "redis://…/fila",
            ),
            (
                "https://outro.exemplo/y/jdbc:mysql://loja:ficticia/forte@banco.exemplo/loja",
                "https://outro.exemplo/y/jdbc:mysql://…/loja",
            ),
            (
                "postgres://loja:ficticia/a@b.exemplo/redis://:ficticia/b@c.exemplo/fila",
                "postgres://…/fila",
            ),
            (
                "postgres://loja:12345/bem/forte@banco.exemplo/loja",
                "postgres://…/loja",
            ),
            (
                "postgres://loja:fic@ticia/bem/forte@banco.exemplo/loja",
                "postgres://…/loja",
            ),
            (
                "smtp://ana@loja.exemplo:ficticia/bem/forte@smtp.exemplo:587/fila",
                "smtp://…/fila",
            ),
            (
                "smtp://ana@loja.exemplo:ficticia/forte?a@smtp.exemplo:587/fila",
                "smtp://…",
            ),
            ("redis://:ficticia/forte@cache.exemplo", "redis://…"),
        ] {
            for site in ["https://proxy.exemplo", ""] {
                let url = format!("{site}/x/{inside}");
                assert_eq!(show(&url), format!("{site}/x/{shown}"), "{url}");
            }
        }
    }

    #[test]
    fn what_is_not_the_password_of_a_url_inside_the_path_keeps_its_route() {
        for (inside, shown) in [
            (
                "https://api.loja.exemplo/v1/contas",
                "https://api.loja.exemplo/v1/contas",
            ),
            (
                "https://api.loja.exemplo/v1/contas:buscar",
                "https://api.loja.exemplo/v1/contas:buscar",
            ),
            ("https://loja.exemplo:8443/v1/contas", "https://…/v1/contas"),
            ("https://[::1]:3000/v1/contas", "https://…/v1/contas"),
            (
                "https://ana@api.loja.exemplo/v1/contas",
                "https://…/v1/contas",
            ),
            ("contas:buscar/lojas:listar", "contas:buscar/lojas:listar"),
            (
                "drive/root:/planilha.xlsx:/content",
                "drive/root:/planilha.xlsx:/content",
            ),
            (
                "ana@loja.exemplo/drive/root:/Documentos:/children",
                "…/drive/root:/Documentos:/children",
            ),
            (
                "ana@loja.exemplo/https://[::1]:3000/v1/contas",
                "…/https://…/v1/contas",
            ),
            (
                "postgres://loja:ficticia@banco.exemplo:5432/loja/filas",
                "postgres://…/loja/filas",
            ),
        ] {
            let url = format!("https://proxy.exemplo/x/{inside}");
            assert_eq!(
                show(&url),
                format!("https://proxy.exemplo/x/{shown}"),
                "{url}"
            );
        }
    }

    #[test]
    fn a_method_is_a_word_or_is_hidden() {
        for (method, shown) in [
            ("GET", "GET"),
            ("PROPFIND", "PROPFIND"),
            ("", "…"),
            ("GET\u{1b}[2K", "…"),
            ("ana@loja.exemplo", "…"),
            ("ABCDEFGHIJKLMNOPQRSTU", "…"),
        ] {
            assert_eq!(show_method(method), shown);
        }
    }
}
