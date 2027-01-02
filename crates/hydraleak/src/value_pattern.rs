use std::collections::BTreeSet;
use std::iter::Peekable;
use std::str::Chars;

use regex_lite::Regex;

const MOST_REPETITIONS: u32 = 1000;

#[derive(Debug)]
pub struct ValuePattern {
    text: String,
    whole: Regex,
    signs: RequiredSigns,
}

#[derive(Debug)]
pub struct AnyPattern {
    any: Option<Regex>,
    signs: Vec<RequiredSigns>,
}

type RequiredSigns = BTreeSet<char>;

impl PartialEq for ValuePattern {
    fn eq(&self, other: &Self) -> bool {
        self.text == other.text
    }
}

impl Eq for ValuePattern {}

impl PartialEq for AnyPattern {
    fn eq(&self, other: &Self) -> bool {
        self.any.as_ref().map(Regex::as_str) == other.any.as_ref().map(Regex::as_str)
    }
}

impl Eq for AnyPattern {}

impl AnyPattern {
    pub fn of<'p>(patterns: impl Iterator<Item = &'p ValuePattern>) -> Result<Self, String> {
        let (choices, signs): (Vec<_>, Vec<_>) = patterns
            .map(|pattern| (pattern.text.as_str(), pattern.signs.clone()))
            .unzip();
        if choices.is_empty() {
            return Ok(Self { any: None, signs });
        }
        let choices = choices.join("|");
        match Regex::new(&choices) {
            Ok(any) => Ok(Self {
                any: Some(any),
                signs,
            }),
            Err(_) => Err(choices),
        }
    }

    pub fn is_inside(&self, text: &str) -> bool {
        self.signs.iter().any(|signs| has_every_sign(text, signs))
            && self.any.as_ref().is_some_and(|any| any.is_match(text))
    }
}

impl ValuePattern {
    pub fn read(pattern: &str) -> Option<Self> {
        let mut rest = pattern.chars().peekable();
        let signs = read_choices(&mut rest)?;
        if rest.next().is_some() {
            return None;
        }
        Some(Self {
            text: pattern.to_owned(),
            whole: Regex::new(&format!(r"\A(?:{pattern})\z")).ok()?,
            signs,
        })
    }

    pub fn matches_the_whole(&self, value: &str) -> bool {
        has_every_sign(value, &self.signs) && self.whole.is_match(value)
    }
}

enum Piece {
    Sign(char),
    Class,
    Group(RequiredSigns),
}

enum Presence {
    Required,
    Optional,
}

fn has_every_sign(text: &str, signs: &RequiredSigns) -> bool {
    signs.iter().all(|sign| text.contains(*sign))
}

fn read_choices(rest: &mut Peekable<Chars>) -> Option<RequiredSigns> {
    let mut signs = read_sequence(rest)?;
    while rest.next_if_eq(&'|').is_some() {
        let others = read_sequence(rest)?;
        signs.retain(|sign| others.contains(sign));
    }
    Some(signs)
}

fn read_sequence(rest: &mut Peekable<Chars>) -> Option<RequiredSigns> {
    let mut signs = RequiredSigns::new();
    let mut is_empty = true;
    while rest.peek().is_some_and(|next| !matches!(next, '|' | ')')) {
        let piece = read_piece(rest)?;
        match (read_repetition(rest, &piece)?, piece) {
            (Presence::Required, Piece::Sign(sign)) => signs.extend([sign]),
            (Presence::Required, Piece::Group(inside)) => signs.extend(inside),
            (Presence::Required, Piece::Class) | (Presence::Optional, _) => {}
        }
        is_empty = false;
    }
    (!is_empty).then_some(signs)
}

fn read_piece(rest: &mut Peekable<Chars>) -> Option<Piece> {
    match rest.next()? {
        '(' => {
            (rest.next()? == '?' && rest.next()? == ':').then_some(())?;
            let inside = read_choices(rest)?;
            rest.next_if_eq(&')')?;
            Some(Piece::Group(inside))
        }
        '[' => read_class(rest).map(|()| Piece::Class),
        '\\' => rest
            .next_if(|sign| stands_for_one_letter(*sign) && !matches!(sign, '<' | '>'))
            .map(|sign| Piece::Sign(unescape(sign))),
        letter => is_plain(letter).then_some(Piece::Sign(letter)),
    }
}

fn unescape(escaped: char) -> char {
    match escaped {
        'n' => '\n',
        'r' => '\r',
        't' => '\t',
        sign => sign,
    }
}

fn stands_for_one_letter(escaped: char) -> bool {
    escaped.is_ascii_punctuation() || matches!(escaped, 'n' | 'r' | 't')
}

fn is_plain(letter: char) -> bool {
    is_visible_or_space(letter) && !"^$.*+?()[]{}|\\".contains(letter)
}

fn is_visible_or_space(letter: char) -> bool {
    letter.is_ascii_graphic() || letter == ' '
}

fn read_repetition(rest: &mut Peekable<Chars>, piece: &Piece) -> Option<Presence> {
    if rest.next_if_eq(&'?').is_some() {
        return Some(Presence::Optional);
    }
    let is_repeated = rest
        .peek()
        .is_some_and(|next| matches!(next, '*' | '+' | '{'));
    match (is_repeated, piece) {
        (false, _) => Some(Presence::Required),
        (true, Piece::Group(_)) => None,
        (true, Piece::Sign(_) | Piece::Class) => match rest.next()? {
            '{' => read_limits(rest),
            '+' => Some(Presence::Required),
            _ => Some(Presence::Optional),
        },
    }
}

fn read_limits(rest: &mut Peekable<Chars>) -> Option<Presence> {
    let least = read_number(rest)?;
    if rest.next_if_eq(&',').is_some() && rest.peek() != Some(&'}') {
        (read_number(rest)? >= least).then_some(())?;
    }
    rest.next_if_eq(&'}')?;
    Some(if least == 0 {
        Presence::Optional
    } else {
        Presence::Required
    })
}

fn read_number(rest: &mut Peekable<Chars>) -> Option<u32> {
    let mut digits = String::new();
    while let Some(digit) = rest.next_if(char::is_ascii_digit) {
        digits.push(digit);
    }
    if digits.len() > 1 && digits.starts_with('0') {
        return None;
    }
    digits
        .parse()
        .ok()
        .filter(|number| *number <= MOST_REPETITIONS)
}

fn read_class(rest: &mut Peekable<Chars>) -> Option<()> {
    let mut is_empty = true;
    while rest.next_if_eq(&']').is_none() {
        let first = rest.next()?;
        if first == '\\' {
            rest.next_if(|sign| stands_for_one_letter(*sign))?;
        } else if first.is_ascii_alphanumeric() {
            if rest.next_if_eq(&'-').is_some() && rest.peek() != Some(&']') {
                rest.next_if(|last| last.is_ascii_alphanumeric() && *last >= first)?;
            }
        } else if first == '-' {
            (rest.peek() == Some(&']')).then_some(())?;
        } else {
            (is_visible_or_space(first) && !"[^&~".contains(first)).then_some(())?;
        }
        is_empty = false;
    }
    (!is_empty).then_some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pattern_that_rust_go_and_java_read_the_same_way_is_accepted() {
        for (pattern, value) in [
            ("abc", "abc"),
            ("a b@c:/#_", "a b@c:/#_"),
            (r"\$2[abxy]\$[0-9]{2}\.\\\-", r"$2b$12.\-"),
            ("[A-Za-z0-9._+-]+", "a.B_9+-"),
            ("[a b]+", "b a"),
            ("a<b>", "a<b>"),
            ("a{0}b{10}", "bbbbbbbbbb"),
            (r"[\]\^\\-]+", r"]^\-"),
            ("a?b*c+d{2}e{1,3}f{2,}", "bbcddeeff"),
            ("(?:abc|d)?e", "abce"),
            ("(?:a|(?:b|c))d", "cd"),
            ("a|b", "b"),
            ("[a-z]{1000}", &"a".repeat(1000)),
            (r"a\r\n\tb", "a\r\n\tb"),
            (r"a\n{2}b", "a\n\nb"),
            (r"[\r\n\t ]+", " \t\n\r"),
            (r"[a\n-]+", "-\na"),
        ] {
            let read = ValuePattern::read(pattern).unwrap_or_else(|| panic!("{pattern}"));
            assert!(read.matches_the_whole(value), "{pattern}");
        }
    }

    #[test]
    fn the_whole_value_has_to_match() {
        let either = ValuePattern::read("ab|c").unwrap();
        for value in ["ab", "c"] {
            assert!(either.matches_the_whole(value));
        }
        for value in [
            "", "xab", "abx", "cx", "xc", "ab\n", "\nab", "ab\r\n", "abc", "AB",
        ] {
            assert!(!either.matches_the_whole(value), "{value:?}");
        }
    }

    #[test]
    fn any_pattern_is_found_in_the_middle_of_a_text() {
        let patterns = ["ab|c", "d[0-9]{2}"].map(|text| ValuePattern::read(text).unwrap());
        let any = AnyPattern::of(patterns.iter()).unwrap();
        for text in ["ab", "xabx", "xc", "d12", "x-d12-x"] {
            assert!(any.is_inside(text), "{text}");
        }
        for text in ["", "a", "xb", "d1", "D12"] {
            assert!(!any.is_inside(text), "{text}");
        }
        let none = AnyPattern::of([].iter()).unwrap();
        assert!(!none.is_inside("") && !none.is_inside("ab"));
    }

    #[test]
    fn a_sign_is_required_only_if_no_text_goes_without_it() {
        for (pattern, required) in [
            ("ba", "ab"),
            ("a?b*c+d{2}e{1,3}f{0,2}g{0}", "cde"),
            ("(?:abc|dbe)", "b"),
            ("(?:ab)?c", "c"),
            ("a|b", ""),
            ("ab|cb", "b"),
            ("(?:a|(?:ab|ca))d", "ad"),
            ("[a-z]=[A]", "="),
            (r"\$a\n\t\r", "\t\n\r$a"),
        ] {
            let signs: String = ValuePattern::read(pattern).unwrap().signs.iter().collect();
            assert_eq!(signs, required, "{pattern}");
        }
    }

    #[test]
    fn what_each_language_reads_in_its_own_way_is_refused() {
        for pattern in [
            "",
            "^a",
            "a$",
            "a.b",
            r"\d",
            r"\w+",
            r"\s",
            r"\ba",
            r"\pL",
            r"\x41",
            r"\f",
            r"\v",
            r"\0",
            r"\R",
            r"\N",
            r"\Aa",
            r"\Qa\E",
            r"\1",
            r"\<a",
            r"a\>",
            r"[\<]",
            "(a)",
            "(?i)a",
            "(?i:a)",
            "(?=a)",
            "(?!a)",
            "(?<=a)b",
            "(?P<n>a)",
            "(?<n>a)",
            "(?>a)",
            "(?:ab)*",
            "(?:ab)+",
            "(?:ab){2}",
            "a+?",
            "a*?",
            "a??",
            "a++",
            "a{2}{3}",
            "a{2}+",
            "[^a]",
            "[a&&b]",
            "[a~~b]",
            "[a--b]",
            "[[:alpha:]]",
            "[a[b]]",
            "[]",
            "[]+-[]",
            "[z-a]",
            "[a-]b-[",
            "[é]",
            "[a",
            r"[\d]",
            r"[\w-]",
            r"[\f]",
            r"[\n-a]",
            r"[a-\n]",
            "[a\n]",
            r"[a-\]]",
            "[a-z-9]",
            "a{1001}",
            "a{2,1001}",
            "a{3,2}",
            "a{,3}",
            "a{03}",
            "a{1,03}",
            "a{00}",
            "a{x}",
            "a{",
            "a}",
            "a{}",
            "é",
            "a\nb",
            "a\tb",
            "(?:a",
            "a)",
            "a)|(?:b",
            "a)(",
            "*a",
            "+a",
            "?a",
            "a|*",
            "(?:|a)",
            "a||b",
            "|a",
            "a|",
            r"a\",
            r"\é",
            "]",
        ] {
            assert_eq!(ValuePattern::read(pattern), None, "{pattern:?}");
        }
    }
}
