use std::ops::RangeInclusive;

const FEWEST_LETTERS_IN_A_ROW: usize = 2;
const THAI: RangeInclusive<char> = '\u{0e01}'..='\u{0e4e}';
const LAO: RangeInclusive<char> = '\u{0e81}'..='\u{0ece}';
const BURMESE: RangeInclusive<char> = '\u{1000}'..='\u{103f}';
const KHMER: RangeInclusive<char> = '\u{1780}'..='\u{17d3}';
const HIRAGANA_AND_KATAKANA: RangeInclusive<char> = '\u{3041}'..='\u{30ff}';
const HAN: RangeInclusive<char> = '\u{3400}'..='\u{9fff}';
const HAN_COMPATIBILITY: RangeInclusive<char> = '\u{f900}'..='\u{faff}';
const HALF_WIDTH_KATAKANA: RangeInclusive<char> = '\u{ff66}'..='\u{ff9f}';
const HAN_OUTSIDE_THE_FIRST_PLANE: RangeInclusive<char> = '\u{20000}'..='\u{3ffff}';
const SCRIPTS: [RangeInclusive<char>; 9] = [
    THAI,
    LAO,
    BURMESE,
    KHMER,
    HIRAGANA_AND_KATAKANA,
    HAN,
    HAN_COMPATIBILITY,
    HALF_WIDTH_KATAKANA,
    HAN_OUTSIDE_THE_FIRST_PLANE,
];

#[must_use]
pub fn has_words_without_spaces(text: &str) -> bool {
    let mut letters_in_a_row = 0;
    text.chars().any(|letter| {
        letters_in_a_row = if SCRIPTS.iter().any(|script| script.contains(&letter)) {
            letters_in_a_row + 1
        } else {
            0
        };
        letters_in_a_row == FEWEST_LETTERS_IN_A_ROW
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_letters_in_a_row_of_a_script_that_does_not_separate_words_are_enough() {
        for letters in [
            "ก\u{e4e}",
            "ກ\u{ece}",
            "ကဿ",
            "ក\u{17d3}",
            "ぁヿ",
            "㐀鿿",
            "\u{f900}\u{faff}",
            "ｦ\u{ff9f}",
            "\u{20000}\u{3ffff}",
            "漢ｶ",
        ] {
            assert!(has_words_without_spaces(letters), "{letters}");
            assert!(
                has_words_without_spaces(&format!("a1{letters}1")),
                "{letters}"
            );
        }
    }

    #[test]
    fn one_letter_alone_is_not_enough() {
        for text in ["漢", "1月", "Senha1龯", "漢1字", "ก-ข", ""] {
            assert!(!has_words_without_spaces(text), "{text}");
        }
    }

    #[test]
    fn a_number_a_sign_or_a_letter_of_a_script_with_spaces_does_not_count() {
        for letter in "aZçéжλאعह한\u{1040}๑໑១፩ሀ8８。、「」…！-_ \u{3000}".chars()
        {
            let twice = String::from_iter([letter, letter]);
            assert!(!has_words_without_spaces(&twice), "{letter}");
        }
    }
}
