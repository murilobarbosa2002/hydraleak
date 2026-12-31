use crate::address::is_an_address;

const START_OF_A_QUERY: char = '?';
const START_OF_THE_ARGUMENTS: char = '(';
const NO_ARGUMENTS: &str = "({})";
const START_OF_AN_INFINITE_KEY_OF_SWR: &str = "$inf$";
const START_OF_A_LIST_OF_SWR: char = '@';
const START_OF_AN_OBJECT_OF_SWR: char = '#';
const END_OF_A_KEY_OF_SWR: char = ',';
const END_OF_THE_NAME_OF_AN_ARGUMENT: char = ':';
const SIGN_BETWEEN_A_NAME_AND_ITS_PARAMETERS: char = ':';
const QUOTE: char = '"';
const SIGNS_BEFORE_A_QUOTED_ARGUMENT: [char; 7] = ['(', '{', '[', ':', ',', '@', '$'];
const SIGNS_THAT_END_A_NAME: [char; 6] = [
    START_OF_THE_ARGUMENTS,
    '{',
    '[',
    START_OF_A_LIST_OF_SWR,
    START_OF_AN_OBJECT_OF_SWR,
    QUOTE,
];

#[must_use]
pub fn before_the_parameters(name: &str) -> &str {
    [find_a_query(name), find_the_arguments(name)]
        .into_iter()
        .flatten()
        .min()
        .map_or(name, |start| {
            name[..start].trim_end_matches(SIGN_BETWEEN_A_NAME_AND_ITS_PARAMETERS)
        })
}

fn find_a_query(name: &str) -> Option<usize> {
    let text = if is_an_address(without_the_mark_of_swr(name)) {
        name.trim_end()
    } else {
        before_a_space(name)
    };
    let (address, query) = text.split_once(START_OF_A_QUERY)?;
    (!query.is_empty()).then_some(address.len())
}

fn find_the_arguments(name: &str) -> Option<usize> {
    let without_spaces = before_a_space(name);
    let has_arguments = has_a_quoted_argument(without_spaces)
        || has_a_named_argument(without_spaces)
        || without_spaces.contains(NO_ARGUMENTS)
        || is_a_key_of_swr(name);
    has_arguments
        .then(|| name.find(SIGNS_THAT_END_A_NAME))
        .flatten()
}

fn without_the_mark_of_swr(name: &str) -> &str {
    name.strip_prefix(START_OF_AN_INFINITE_KEY_OF_SWR)
        .unwrap_or(name)
}

fn before_a_space(name: &str) -> &str {
    name.split(char::is_whitespace).next().unwrap_or_default()
}

fn has_a_quoted_argument(name: &str) -> bool {
    name.split_once(QUOTE)
        .is_some_and(|(before, _)| before.ends_with(SIGNS_BEFORE_A_QUOTED_ARGUMENT))
}

fn has_a_named_argument(name: &str) -> bool {
    name.split_once(START_OF_THE_ARGUMENTS)
        .and_then(|(_, arguments)| arguments.split_once(END_OF_THE_NAME_OF_AN_ARGUMENT))
        .is_some_and(|(argument, _)| is_a_word(argument))
}

fn is_a_key_of_swr(name: &str) -> bool {
    let key = without_the_mark_of_swr(name);
    let is_a_list = key.starts_with(START_OF_A_LIST_OF_SWR);
    let is_an_object =
        key.starts_with(START_OF_AN_OBJECT_OF_SWR) && key.contains(END_OF_THE_NAME_OF_AN_ARGUMENT);
    key.ends_with(END_OF_A_KEY_OF_SWR) && (is_a_list || is_an_object)
}

fn is_a_word(text: &str) -> bool {
    !text.is_empty()
        && text
            .chars()
            .all(|sign| sign.is_alphanumeric() || sign == '_')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_form_the_libraries_write_ends_where_the_parameters_start() {
        for (name, before) in [
            ("/api/clientes?nome=maria&page=1", "/api/clientes"),
            ("https://a.exemplo/b?maria", "https://a.exemplo/b"),
            ("api/clientes?nome=maria silva", "api/clientes"),
            ("/api/maria silva?page=1", "/api/maria silva"),
            (
                "https://a.exemplo/maria silva?b",
                "https://a.exemplo/maria silva",
            ),
            ("$inf$/api/clientes?page=1", "$inf$/api/clientes"),
            (r#"@"/api/clientes",#nome:"maria",,"#, ""),
            (r#"#url:"/api/clientes",nome:"maria","#, ""),
            (r#"$inf$@"/api/clientes","maria","#, "$inf$"),
            (r#"arg$"/api/clientes"$"maria"$42"#, "arg$"),
            (r#"@42,"maria","#, ""),
            (r#"#nome:"maria silva",lang:"pt","#, ""),
            ("#page:1,ativo:true,", ""),
            (r#"#nome completo:"maria","#, ""),
            ("$inf$#nome completo:7,", "$inf$"),
            ("$inf$/api/maria silva?page=1", "$inf$/api/maria silva"),
            ("@7,true,", ""),
            ("@7,#lang:null,,", ""),
            ("$inf$#page:0,ativo:true,", "$inf$"),
            (r#"clientes({"nome":"maria silva"})"#, "clientes"),
            (r#"clientes({"limite":10})"#, "clientes"),
            (
                r#"clientes:filtrada({"nome":"maria"})"#,
                "clientes:filtrada",
            ),
            (r#"clientes({"a":"b"})@upper({"c":"d"})"#, "clientes"),
            (r#"Cliente:{"placa":"ABC1D23"}"#, "Cliente"),
            (r#"getCliente("maria")"#, "getCliente"),
            (r#"getClientes(["maria"])"#, "getClientes"),
            (r#"clientes(first:10,nome:"maria")"#, "clientes"),
            ("clientes(per_page:10)", "clientes"),
            ("clientes({})", "clientes"),
            (r#"getCliente(42,"maria")"#, "getCliente"),
            (r#"nome:"maria silva""#, "nome"),
            (r#"busca@"maria""#, "busca"),
            (r#"client:root:conta(nome:"maria")"#, "client:root:conta"),
            (r#"["clientes",{"nome":"maria"}]"#, ""),
            (r#"clientes({"url":"/a?b=c"})"#, "clientes"),
            (r#"/api/clientes?filtro={"nome":"maria"}"#, "/api/clientes"),
        ] {
            assert_eq!(before_the_parameters(name), before, "{name}");
        }
    }

    #[test]
    fn a_name_without_parameters_stays_whole() {
        for name in [
            "",
            "?",
            "password",
            "/api/clientes",
            "/clientes/{id}",
            "http://schema.org/email",
            "Cliente:7",
            "getCliente(42)",
            "getClientes(undefined)",
            "Password?",
            "Esqueceu a senha?",
            "Esqueceu a senha? Clique (aqui:agora)",
            "Olá, {nome}",
            "({count} selected)",
            r#"Close "{dialogTitle}" dialog"#,
            r#"a[href="x"]"#,
            r#"text/html; charset="utf-8""#,
            "(:nome)",
            "users[0]",
            "message(s)",
            "#menu:hover",
            "#ffffff,",
            "#menu:hover #a",
            "@click",
            "/ajuda ?",
            "/ajuda? ",
            r#"Cliente novo ("Ana")"#,
            "Nome, telefone,",
            "ana@loja.exemplo",
        ] {
            assert_eq!(before_the_parameters(name), name, "{name}");
        }
    }
}
