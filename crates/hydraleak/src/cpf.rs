const CPF_LENGTH: usize = 11;
const CHECK_DIGIT_DIVISOR: u32 = 11;

pub fn is_valid(text: &str) -> bool {
    let digits: Vec<u32> = text
        .chars()
        .filter_map(|letter| letter.to_digit(10))
        .collect();
    digits.len() == CPF_LENGTH
        && digits.iter().any(|digit| *digit != digits[0])
        && has_the_right_check_digit(&digits[..CPF_LENGTH - 1])
        && has_the_right_check_digit(&digits)
}

fn has_the_right_check_digit(digits: &[u32]) -> bool {
    let sum: u32 = digits[..digits.len() - 1]
        .iter()
        .rev()
        .zip(2..)
        .map(|(digit, weight)| digit * weight)
        .sum();
    digits.last() == Some(&(sum * 10 % CHECK_DIGIT_DIVISOR % 10))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn complete(base: u32) -> String {
        let mut digits: Vec<u32> = format!("{base:09}")
            .chars()
            .filter_map(|letter| letter.to_digit(10))
            .collect();
        for weight_of_the_first in [10, 11] {
            let sum: u32 = digits
                .iter()
                .zip((2..=weight_of_the_first).rev())
                .map(|(digit, weight)| digit * weight)
                .sum();
            digits.push(if sum % 11 < 2 { 0 } else { 11 - sum % 11 });
        }
        digits.iter().map(u32::to_string).collect()
    }

    fn punctuate(digits: &str) -> String {
        format!(
            "{}.{}.{}-{}",
            &digits[..3],
            &digits[3..6],
            &digits[6..9],
            &digits[9..]
        )
    }

    #[test]
    fn a_number_whose_check_digits_match_is_valid_with_or_without_punctuation() {
        assert_eq!(complete(529_982_247), "52998224725");
        for base in (1..999_999_999).step_by(1_234_567) {
            let number = complete(base);
            assert!(is_valid(&number), "{number}");
            assert!(is_valid(&punctuate(&number)), "{number}");
        }
    }

    #[test]
    fn any_other_check_digit_is_refused() {
        for base in (7..999_999_999).step_by(12_345_678) {
            let number = complete(base);
            for (position, right) in [(9, &number[9..10]), (10, &number[10..])] {
                for digit in (0..10)
                    .map(|digit: u8| digit.to_string())
                    .filter(|digit| digit != right)
                {
                    let mut wrong = number.clone();
                    wrong.replace_range(position..=position, &digit);
                    assert!(!is_valid(&wrong), "{wrong}");
                }
            }
        }
    }

    #[test]
    fn what_is_not_a_number_of_eleven_different_digits_is_refused() {
        for text in ["", "5299822472", "529982247250", "abc", "٥٢٩٩٨٢٢٤٧٢٥"] {
            assert!(!is_valid(text), "{text}");
        }
        for digit in 0..10 {
            let repeated = digit.to_string().repeat(11);
            assert!(!is_valid(&repeated), "{repeated}");
        }
    }
}
