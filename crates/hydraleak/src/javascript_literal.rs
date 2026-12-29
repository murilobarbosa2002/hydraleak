use std::borrow::Cow;

const UNDEFINED: &str = "void 0";

pub fn write_as_json(literal: &str) -> Option<String> {
    let mut json = String::with_capacity(literal.len());
    let mut rest = literal;
    while let Some(first) = rest.chars().next() {
        let (piece, size) = match first {
            '{' | '}' | '[' | ']' | ',' | ':' | ' ' | '\n' => (Cow::from(&rest[..1]), 1),
            '"' => take(rest, measure_text(rest)?),
            '0'..='9' | '.' | '-' => write_number(rest),
            'a'..='z' | 'A'..='Z' | '_' | '$' => write_name(rest),
            _ => return None,
        };
        json.push_str(&piece);
        rest = &rest[size..];
    }
    Some(json)
}

fn take(rest: &str, size: usize) -> (Cow<'_, str>, usize) {
    (Cow::from(&rest[..size]), size)
}

fn measure_text(rest: &str) -> Option<usize> {
    let mut is_escaped = false;
    let end = rest[1..].find(|letter| {
        let is_the_end = letter == '"' && !is_escaped;
        is_escaped = letter == '\\' && !is_escaped;
        is_the_end
    })?;
    Some(end + 2)
}

fn write_number(rest: &str) -> (Cow<'_, str>, usize) {
    let is_over = |letter: char| !(letter.is_ascii_alphanumeric() || ".+-".contains(letter));
    let (number, size) = take(rest, rest.find(is_over).unwrap_or(rest.len()));
    let (sign, digits) = match number.strip_prefix('-') {
        Some(digits) => ("-", digits),
        None => ("", number.as_ref()),
    };
    if digits.starts_with('.') {
        return (Cow::from(format!("{sign}0{digits}")), size);
    }
    (number, size)
}

fn write_name(rest: &str) -> (Cow<'_, str>, usize) {
    let is_over = |letter: char| !(letter.is_ascii_alphanumeric() || "_$".contains(letter));
    let (name, size) = take(rest, rest.find(is_over).unwrap_or(rest.len()));
    if rest[size..].trim_start().starts_with(':') {
        return (Cow::from(format!("\"{name}\"")), size);
    }
    if rest.starts_with(UNDEFINED) {
        return (Cow::from("null"), UNDEFINED.len());
    }
    (name, size)
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    fn read(literal: &str) -> Option<Value> {
        serde_json::from_str(&write_as_json(literal)?).ok()
    }

    #[test]
    fn a_simple_literal_is_read_as_the_value_it_has() {
        for (literal, value) in [
            (
                r#"{public:{shopName:"Loja Exemplo"},app:{baseURL:"/",cdnURL:""}}"#,
                json!({"public": {"shopName": "Loja Exemplo"}, "app": {"baseURL": "/", "cdnURL": ""}}),
            ),
            (
                r#"{"com-hifen":1,"0":"n",$a_1:true,b:false,c:null,d:void 0}"#,
                json!({"com-hifen": 1, "0": "n", "$a_1": true, "b": false, "c": null, "d": null}),
            ),
            (
                "[.5,-.5,-3,1e+21,1e-7,1.25,0]",
                json!([0.5, -0.5, -3, 1e21, 1e-7, 1.25, 0]),
            ),
            (
                r#"{a:"\u003C/script>\u2028b\"'{x:1}, \\",b:[]}"#,
                json!({"a": "</script>\u{2028}b\"'{x:1}, \\", "b": []}),
            ),
            (
                "{ true : 1 ,\n null:2,void:3}",
                json!({"true": 1, "null": 2, "void": 3}),
            ),
            (r#"{a:"ação 😀"}"#, json!({"a": "ação 😀"})),
        ] {
            assert_eq!(read(literal), Some(value), "{literal}");
        }
    }

    #[test]
    fn what_is_not_a_simple_literal_is_refused() {
        for literal in [
            "",
            "{",
            r#"{a:"b"#,
            r#"{a:"b\"#,
            "{a:b}",
            "{a:new Date(0)}",
            "{a:Object(1)}",
            "{a:void 1}",
            "{a:void}",
            "{a:NaN}",
            "{a:12n}",
            "{a:'b'}",
            "{a:`b`}",
            "{a:/b/}",
            "{ação:1}",
            "[,1]",
            "{a:1};b()",
            "(function(a){a.a=1;return {public:a}}({}))",
            "(function(){let a={};a.a=1;return {public:a}}())",
        ] {
            assert_eq!(read(literal), None, "{literal}");
        }
    }
}
