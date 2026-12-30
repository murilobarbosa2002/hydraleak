pub struct KeyWords {
    letters: String,
    is_word_start: Vec<bool>,
}

impl KeyWords {
    pub fn of(key: &str) -> Self {
        let mut letters = String::with_capacity(key.len());
        let mut is_word_start = Vec::with_capacity(key.len() + 1);
        let mut previous = None;
        let mut rest = key.chars().peekable();
        while let Some(letter) = rest.next() {
            if letter.is_alphanumeric() {
                is_word_start.push(starts_a_word(previous, letter, rest.peek().copied()));
                letters.extend(letter.to_lowercase());
                is_word_start.resize(letters.len(), false);
            }
            previous = Some(letter);
        }
        is_word_start.push(true);
        Self {
            letters,
            is_word_start,
        }
    }

    pub fn count(&self) -> usize {
        let starts = &self.is_word_start[..self.letters.len()];
        starts.iter().filter(|start| **start).count()
    }

    pub fn contain(&self, name: &str) -> bool {
        let letters = self.letters.as_bytes();
        (0..letters.len()).any(|start| {
            self.is_word_start[start]
                && letters[start..].starts_with(name.as_bytes())
                && self.is_word_start[start + name.len()]
        })
    }
}

fn starts_a_word(previous: Option<char>, letter: char, next: Option<char>) -> bool {
    let Some(previous) = previous.filter(|previous| previous.is_alphanumeric()) else {
        return true;
    };
    let ends_an_acronym = previous.is_uppercase() && next.is_some_and(char::is_lowercase);
    previous.is_numeric() != letter.is_numeric()
        || letter.is_uppercase() && (previous.is_lowercase() || ends_an_acronym)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_found_as_whole_words_however_they_are_joined() {
        for key in [
            "access_token",
            "accessToken",
            "AccessToken",
            "access-token",
            "access token",
            "ACCESS_TOKEN",
            "accesstoken",
            "user_access_token",
            "userAccessToken2",
            "OAuth2AccessToken",
            "XMLAccessToken",
            "meta[access.token]",
        ] {
            assert!(KeyWords::of(key).contain("accesstoken"), "{key}");
        }
    }

    #[test]
    fn a_piece_of_a_word_is_not_a_word() {
        for (key, name) in [
            ("desenha", "senha"),
            ("resenha", "senha"),
            ("senhas", "senha"),
            ("passwordless", "password"),
            ("tokenizer", "token"),
            ("cpfl", "cpf"),
            ("access_tokens", "accesstoken"),
            ("access_of_token", "accesstoken"),
            ("token_access", "accesstoken"),
            ("", "senha"),
            ("___", "senha"),
            ("senh", "senha"),
        ] {
            assert!(!KeyWords::of(key).contain(name), "{key}");
        }
    }

    #[test]
    fn a_number_and_each_piece_of_a_name_count_as_one_word() {
        for (key, words) in [
            ("", 0),
            ("___", 0),
            ("senha", 1),
            ("defaultI18nKey", 5),
            ("APIToken", 2),
            ("novaSENHA_2026", 3),
            ("Última senha", 2),
        ] {
            assert_eq!(KeyWords::of(key).count(), words, "{key}");
        }
    }

    #[test]
    fn a_word_ends_at_a_symbol_a_capital_a_number_or_the_end_of_an_acronym() {
        for (key, name) in [
            ("senhaAntiga", "senha"),
            ("senha2", "senha"),
            ("2senha", "senha"),
            ("APIToken", "api"),
            ("APIToken", "token"),
            ("userAPI", "api"),
            ("novaSENHA", "senha"),
            ("i18n", "i18n"),
            ("_nextI18Next", "i18next"),
            ("endereçoSenha", "senha"),
            ("ÚltimaSenha", "última"),
            ("🔑senha🔑", "senha"),
        ] {
            assert!(KeyWords::of(key).contain(name), "{key}");
        }
    }
}
