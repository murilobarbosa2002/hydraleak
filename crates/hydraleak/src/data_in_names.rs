use crate::key_words::KeyWords;

const SIGNS_OF_AN_EMAIL_BEFORE_THE_AT: &str = ".!#$%&'*+-=?^_`{|}~";
pub const START_OF_AN_IPV6: char = '[';
const END_OF_A_SCHEME: &str = "://";
const SIGN_BEFORE_A_PASSWORD: char = ':';
const SIGNS_OF_A_PARAMETER: [char; 2] = ['=', '"'];
const FEWEST_DIGITS_OF_AN_IDENTIFIER: usize = 7;
const GROUPS_OF_A_UUID: [usize; 5] = [8, 4, 4, 4, 12];
const SHORTEST_RANDOM_TEXT: usize = 12;
const FEWEST_SWITCHES_IN_A_RANDOM_TEXT: usize = 4;
const SHORTEST_AVERAGE_WORD: usize = 3;

pub fn looks_like_data(name: &str) -> bool {
    has_an_address(name) || has_an_identifier(name) || has_a_uuid(name) || has_a_random_text(name)
}

pub fn may_name_a_person(name: &str) -> bool {
    let decoded = decode_percents(name);
    let name = decoded.as_deref().unwrap_or(name);
    name.trim().contains(char::is_whitespace) || has_an_address(name)
}

pub fn cut_an_address(start: &str, rest: &str) -> bool {
    let [start, rest] = [start, rest].map(|part| decode_percents(part).unwrap_or(part.to_owned()));
    let name = [start.as_str(), &rest].concat();
    let host_or_path = start
        .split_once(END_OF_A_SCHEME)
        .map_or(start.as_str(), |(_, after)| after);
    let has_a_password = host_or_path.contains(SIGN_BEFORE_A_PASSWORD) && rest.contains('@');
    has_a_password
        || find_the_addresses(&name)
            .find(|at| *at >= start.len())
            .is_some_and(|at| !name[start.len()..at].contains(SIGNS_OF_A_PARAMETER))
}

pub fn decode_percents(name: &str) -> Option<String> {
    if !name.contains('%') {
        return None;
    }
    let mut decoded = Vec::with_capacity(name.len());
    let mut rest = name.as_bytes();
    while let [first, after @ ..] = rest {
        let (byte, left) = match (first, after) {
            (b'%', [high, low, left @ ..]) => {
                read_hexadecimal(*high, *low).map_or((*first, after), |byte| (byte, left))
            }
            _ => (*first, after),
        };
        decoded.push(byte);
        rest = left;
    }
    Some(String::from_utf8_lossy(&decoded).into_owned())
}

pub(crate) fn read_hexadecimal(high: u8, low: u8) -> Option<u8> {
    let digit = |byte: u8| char::from(byte).to_digit(16);
    u8::try_from(digit(high)? * 16 + digit(low)?).ok()
}

fn has_an_address(name: &str) -> bool {
    find_the_addresses(name).next().is_some()
}

fn find_the_addresses(name: &str) -> impl Iterator<Item = usize> {
    let is_text = |sign: char| sign.is_alphanumeric() || !sign.is_ascii();
    name.match_indices('@')
        .filter(move |(at, sign)| {
            let (before, after) = (&name[..*at], &name[at + sign.len()..]);
            before.ends_with(|last| is_text(last) || SIGNS_OF_AN_EMAIL_BEFORE_THE_AT.contains(last))
                && after.starts_with(|first| is_text(first) || first == START_OF_AN_IPV6)
        })
        .map(|(at, _)| at)
}

pub fn has_an_identifier(name: &str) -> bool {
    name.split(char::is_alphabetic).any(|between_letters| {
        let digits = between_letters.chars().filter(|sign| sign.is_numeric());
        digits.count() >= FEWEST_DIGITS_OF_AN_IDENTIFIER
    })
}

pub fn has_a_uuid(name: &str) -> bool {
    let hyphens = GROUPS_OF_A_UUID.len() - 1;
    let length = GROUPS_OF_A_UUID.iter().sum::<usize>() + hyphens;
    name.as_bytes().windows(length).any(|window| {
        let groups = window.split(|byte| *byte == b'-');
        let is_hexadecimal_and_hyphens = window
            .iter()
            .all(|byte| *byte == b'-' || byte.is_ascii_hexdigit());
        is_hexadecimal_and_hyphens && groups.map(<[u8]>::len).eq(GROUPS_OF_A_UUID)
    })
}

fn has_a_random_text(name: &str) -> bool {
    name.split(|sign: char| !sign.is_alphanumeric())
        .any(looks_random)
}

fn looks_random(text: &str) -> bool {
    let length = text.chars().count();
    length >= SHORTEST_RANDOM_TEXT
        && (count_switches(text) >= FEWEST_SWITCHES_IN_A_RANDOM_TEXT
            || length < SHORTEST_AVERAGE_WORD * KeyWords::of(text).count())
}

fn count_switches(text: &str) -> usize {
    text.chars()
        .zip(text.chars().skip(1))
        .filter(|(one, next)| one.is_numeric() != next.is_numeric())
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_at_sign_inside_a_text_is_an_address() {
        for name in [
            "ana@loja.exemplo",
            "ana@localhost",
            "Ana (ana@loja.exemplo)",
            "user.ana@loja.exemplo.role",
            "1@2",
            "user:ana_@loja.exemplo",
            "Ana <ana.@loja.exemplo>",
            "ana+@loja",
            "ana'@loja",
            "ana-@loja",
            "usuario:fraca!@loja.exemplo",
            "usuario:fraca$@loja.exemplo",
            "usuario:fraca=@loja.exemplo",
            "usuario:fraca@[::1]:3000",
            "jose\u{301}@loja.exemplo",
            "ana\u{200b}@loja.exemplo",
            "ana@\u{200b}loja.exemplo",
        ] {
            assert!(looks_like_data(name), "{name}");
        }
        for name in [
            "@click",
            "ana@",
            "ana @ loja",
            "a@.b",
            "pacotes/@loja",
            "(@loja)",
            "@",
            "ana",
        ] {
            assert!(!looks_like_data(name), "{name}");
        }
    }

    #[test]
    fn seven_digits_with_no_letter_between_them_are_an_identifier() {
        for name in [
            "1234567",
            "52998224725",
            "529.982.247-25",
            "111.111.111-11",
            "(00) 0000-0000",
            "pedido 12/34 567",
            "cliente_1234567",
            "2026-12-30",
        ] {
            assert!(looks_like_data(name), "{name}");
        }
        for name in [
            "123456",
            "2026-12",
            "123a4567",
            "123 de 4567",
            "1.2.3",
            "404",
        ] {
            assert!(!looks_like_data(name), "{name}");
        }
    }

    #[test]
    fn a_letter_and_a_digit_of_any_alphabet_count_and_no_symbol_interrupts() {
        for name in [
            "josé@água.exemplo",
            "\u{665}\u{662}\u{669}\u{669}\u{668}\u{662}\u{662}",
            "529_982:247,25",
            "çãB3dE5fG7hJ",
            "abcd\u{663}efgh\u{665}ijklmno",
        ] {
            assert!(looks_like_data(name), "{name}");
        }
        assert!(!looks_like_data("123ç4567"));
    }

    #[test]
    fn a_uuid_is_seen_anywhere_in_the_name() {
        for name in [
            "abcdefab-cdef-abcd-efab-cdefabcdefab",
            "ABCDEFAB-CDEF-ABCD-EFAB-CDEFABCDEFAB",
            "pedido:abcdefab-cdef-abcd-efab-cdefabcdefab/itens",
            "ação abcdefab-cdef-abcd-efab-cdefabcdefab",
        ] {
            assert!(looks_like_data(name), "{name}");
        }
        for name in [
            "abcdefab-cdef-abcd-efab-cdefabcdefag",
            "abcdefab-cdef-abcd-efab-cdefabcdefa",
            "abcdefab-cdef-abcd-efabcdefabcdefabc",
            "abcdefabc-def-abcd-efab-cdefabcdefab",
        ] {
            assert!(!looks_like_data(name), "{name}");
        }
    }

    #[test]
    fn a_random_text_changes_between_letter_and_digit_or_has_no_words() {
        for name in [
            "aB3dE5fG7hJ9",
            "$f2ajnhr9hb5apt",
            "xMHFqTzWbKpL",
            "abcd1234efgh5678ijkl",
            "abcDefGhiJkLm",
            "sessao_aB3dE5fG7hJ9",
        ] {
            assert!(looks_like_data(name), "{name}");
        }
        for name in [
            "aB3dE5fG7hJ",
            "abcd1234efgh5678",
            "abcDefGhiJkl",
            "aB3dE5-fG7hJ9",
            "çãB3dE5fG7h",
        ] {
            assert!(!looks_like_data(name), "{name}");
        }
    }

    #[test]
    fn a_name_that_someone_wrote_in_the_code_is_not_data() {
        for name in [
            "",
            "password",
            "signInResponseRefreshTokenPointer",
            "dependency_graph_autosubmit_action",
            "id_token_signing_alg_values_supported",
            "getHTTPResponseCode2xx",
            "sha256Checksum",
            "_nextI18Next",
            "pedidos.index",
            "Reset Password",
            "Não foi possível salvar.",
            "application/vnd.api+json",
            "endereçoDeCobrança",
            "住所",
        ] {
            assert!(!looks_like_data(name), "{name}");
        }
    }

    #[test]
    fn a_name_of_a_person_and_a_code_with_no_mix_are_not_seen() {
        for name in [
            "Ana Exemplo",
            "ana.exemplo",
            "ana_exemplo90",
            "ABC1D23",
            "AB123456",
            "Verao2026!",
            "ABCDE-12345-FGHIJ",
            "umtokensodeminusculas",
            "2804:14c:bf2f:8f00::1",
            "aa:bb:cc:dd:ee:ff",
        ] {
            assert!(!looks_like_data(name), "{name}");
        }
    }

    #[test]
    fn a_percent_and_two_digits_are_one_byte_and_are_undone_once() {
        for (name, decoded) in [
            ("ana%40loja.exemplo", "ana@loja.exemplo"),
            ("a%2Fb%2fc", "a/b/c"),
            ("a%C3%A7%C3%A3o", "ação"),
            ("ana%2540loja.exemplo", "ana%40loja.exemplo"),
            ("100%", "100%"),
            ("a%4", "a%4"),
            ("a%zz%+1", "a%zz%+1"),
            ("%%41", "%A"),
            ("ação%E9", "ação\u{fffd}"),
        ] {
            assert_eq!(decode_percents(name).as_deref(), Some(decoded));
        }
        for name in ["", "pedidos", "ana@loja.exemplo"] {
            assert_eq!(decode_percents(name), None);
        }
    }
}
