const BLANK_LETTERS: [char; 8] = [
    '\u{115f}',
    '\u{1160}',
    '\u{2800}',
    '\u{3164}',
    '\u{ffa0}',
    '\u{13441}',
    '\u{13442}',
    '\u{1d159}',
];

#[must_use]
pub fn escape_what_the_terminal_would_obey(text: &str) -> String {
    text.chars()
        .map(|letter| {
            if is_visible(letter) || is_quote_or_slash(letter) || is_an_accent(letter) {
                letter.to_string()
            } else {
                letter.escape_unicode().to_string()
            }
        })
        .collect()
}

#[must_use]
pub fn write_in_quotes(text: &str) -> String {
    let written: String = text
        .chars()
        .map(|letter| match letter {
            '"' | '\\' => format!("\\{letter}"),
            '\n' => "\\n".to_owned(),
            '\r' => "\\r".to_owned(),
            '\t' => "\\t".to_owned(),
            _ => escape_what_the_terminal_would_obey(letter.encode_utf8(&mut [0; 4])),
        })
        .collect();
    format!("\"{written}\"")
}

pub(crate) fn is_visible(letter: char) -> bool {
    letter == '\'' || !BLANK_LETTERS.contains(&letter) && letter.escape_debug().eq([letter])
}

fn is_quote_or_slash(letter: char) -> bool {
    matches!(letter, '"' | '\\')
}

fn is_an_accent(letter: char) -> bool {
    matches!(letter, '\u{300}'..='\u{34e}' | '\u{350}'..='\u{36f}')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_person_reads_stays_as_it_is() {
        for text in [
            "relatório 1.html",
            "relato\u{301}rio",
            r"C:\páginas\d'água.html",
            "\"a\" #2 (b)",
            "ação",
            "日本",
        ] {
            assert_eq!(escape_what_the_terminal_would_obey(text), text);
        }
    }

    #[test]
    fn a_text_in_quotes_stays_in_one_line_and_can_be_read_back() {
        for (text, written) in [
            ("ação", r#""ação""#),
            (r#"a "b" \c"#, r#""a \"b\" \\c""#),
            ("a\r\n\tb", r#""a\r\n\tb""#),
            ("\u{1b}[2K\u{202e}", r#""\u{1b}[2K\u{202e}""#),
        ] {
            assert_eq!(write_in_quotes(text), written);
        }
    }

    #[test]
    fn what_the_terminal_would_obey_or_hide_is_escaped() {
        for (text, shown) in [
            ("a\nb", r"a\u{a}b"),
            ("\u{1b}[2K", r"\u{1b}[2K"),
            ("a\u{9b}31m", r"a\u{9b}31m"),
            ("a\u{202e}lmth", r"a\u{202e}lmth"),
            ("a\u{200b}b", r"a\u{200b}b"),
            ("a\u{34f}b", r"a\u{34f}b"),
            ("a\u{3164}", r"a\u{3164}"),
            ("a\u{a0}b", r"a\u{a0}b"),
        ] {
            assert_eq!(escape_what_the_terminal_would_obey(text), shown);
        }
    }
}
