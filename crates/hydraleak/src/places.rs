use serde_json::Value;

use crate::extraction::Unreadable;
use crate::visible_text::is_visible;

pub(crate) const MOST_STEPS_IN_A_PATH: usize = 127;

#[derive(Clone, Copy)]
enum Step<'a> {
    Key(&'a str),
    Item(usize),
}

pub struct Place<'a, 's> {
    steps: &'s [Step<'a>],
    pub value: &'a Value,
}

impl<'a> Place<'a, '_> {
    #[must_use]
    pub fn key(&self) -> Option<&'a str> {
        match self.steps.last()? {
            Step::Key(key) => Some(key),
            Step::Item(_) => None,
        }
    }

    #[must_use]
    pub fn path(&self) -> String {
        self.steps
            .iter()
            .enumerate()
            .map(|(position, step)| match step {
                Step::Key(key) if !is_plain_name(key) => format!("[\"{}\"]", escape(key)),
                Step::Key(key) if position == 0 => (*key).to_owned(),
                Step::Key(key) => format!(".{key}"),
                Step::Item(item) => format!("[{item}]"),
            })
            .collect()
    }

    pub(crate) fn is_on_the_way_to(&self, paths: &[&[&str]]) -> bool {
        paths.iter().any(|path| {
            self.steps.len() <= path.len()
                && self
                    .steps
                    .iter()
                    .zip(*path)
                    .all(|(step, name)| matches!(step, Step::Key(key) if key == name))
        })
    }

    pub(crate) fn depth(&self) -> usize {
        self.steps.len()
    }

    pub(crate) fn bytes_of_names(&self) -> usize {
        self.steps
            .iter()
            .map(|step| match step {
                Step::Key(key) => key.len(),
                Step::Item(_) => 0,
            })
            .sum()
    }
}

pub fn pick_from_places<'a, Found: IntoIterator>(
    content: &'a Value,
    mut pick: impl FnMut(&Place<'a, '_>) -> Found,
) -> Result<Vec<Found::Item>, Unreadable> {
    let mut picked = Vec::new();
    visit_inside(content, &mut Vec::new(), &mut |place| {
        picked.extend(pick(place));
    })?;
    Ok(picked)
}

fn visit_inside<'a>(
    value: &'a Value,
    steps: &mut Vec<Step<'a>>,
    see: &mut impl FnMut(&Place<'a, '_>),
) -> Result<(), Unreadable> {
    match value {
        Value::Object(fields) => fields
            .iter()
            .try_for_each(|(key, value)| visit(Step::Key(key), value, steps, see)),
        Value::Array(items) => items
            .iter()
            .enumerate()
            .try_for_each(|(item, value)| visit(Step::Item(item), value, steps, see)),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => Ok(()),
    }
}

fn visit<'a>(
    step: Step<'a>,
    value: &'a Value,
    steps: &mut Vec<Step<'a>>,
    see: &mut impl FnMut(&Place<'a, '_>),
) -> Result<(), Unreadable> {
    if steps.len() == MOST_STEPS_IN_A_PATH {
        return Err(Unreadable::TooDeep);
    }
    steps.push(step);
    see(&Place { steps, value });
    visit_inside(value, steps, see)?;
    steps.pop();
    Ok(())
}

fn is_plain_name(key: &str) -> bool {
    !key.is_empty()
        && !key.starts_with(char::is_numeric)
        && key
            .chars()
            .all(|letter| (letter.is_alphanumeric() || letter == '_') && is_visible(letter))
}

fn escape(key: &str) -> String {
    key.chars()
        .map(|letter| match letter {
            '"' | '\\' => format!("\\{letter}"),
            _ if is_visible(letter) => letter.to_string(),
            _ => letter.escape_unicode().to_string(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use serde_json::json;

    use super::*;

    fn paths_in(content: &Value) -> Vec<String> {
        pick_from_places(content, |place| Some(place.path())).unwrap()
    }

    fn path_of(steps: &[Step]) -> String {
        Place {
            steps,
            value: &Value::Null,
        }
        .path()
    }

    fn lists_inside_lists(levels: usize) -> Value {
        (0..levels).fold(json!([]), |inside, _| Value::Array(vec![inside]))
    }

    #[test]
    fn every_key_and_every_item_is_a_place_with_its_path() {
        let content = json!({
            "props": {
                "users": [{"email": "ana@loja.exemplo"}, {"email": null}],
                "matrix": [[1, 2], []],
                "empty": {},
            },
            "url": "/conta",
        });
        assert_eq!(
            paths_in(&content),
            [
                "props",
                "props.empty",
                "props.matrix",
                "props.matrix[0]",
                "props.matrix[0][0]",
                "props.matrix[0][1]",
                "props.matrix[1]",
                "props.users",
                "props.users[0]",
                "props.users[0].email",
                "props.users[1]",
                "props.users[1].email",
                "url",
            ]
        );
    }

    #[test]
    fn a_list_or_a_single_value_can_be_the_whole_payload() {
        assert_eq!(paths_in(&json!([{"a": 1}])), ["[0]", "[0].a"]);
        for content in [json!([]), json!({}), json!("só texto"), json!(null)] {
            assert!(paths_in(&content).is_empty(), "{content}");
        }
    }

    #[test]
    fn a_place_has_its_value_and_only_a_key_has_a_name() {
        let content = json!({"senha": ["a", "b"]});
        let seen = pick_from_places(&content, |place| {
            Some((place.key().map(str::to_owned), place.value.clone()))
        });
        assert_eq!(
            seen.unwrap(),
            [
                (Some("senha".to_owned()), json!(["a", "b"])),
                (None, json!("a")),
                (None, json!("b")),
            ]
        );
    }

    #[test]
    fn a_place_can_give_nothing_or_many() {
        let content = json!({"a": 2, "b": 0, "c": 1});
        let picked = pick_from_places(&content, |place| {
            let times = usize::try_from(place.value.as_u64().unwrap()).unwrap();
            vec![place.path(); times]
        });
        assert_eq!(picked.unwrap(), ["a", "a", "c"]);
    }

    #[test]
    fn a_key_that_is_not_a_plain_name_goes_in_brackets_and_quotes() {
        for (key, written) in [
            ("email", "a.email"),
            ("remember_token", "a.remember_token"),
            ("endereço", "a.endereço"),
            ("_2fa", "a._2fa"),
            ("2fa", r#"a["2fa"]"#),
            ("0", r#"a["0"]"#),
            ("", r#"a[""]"#),
            ("pedidos.index", r#"a["pedidos.index"]"#),
            ("nome completo", r#"a["nome completo"]"#),
            ("data-id", r#"a["data-id"]"#),
            ("ana@loja.exemplo", r#"a["ana@loja.exemplo"]"#),
            ("d'água", r#"a["d'água"]"#),
            ("[0]", r#"a["[0]"]"#),
            (r#"diz "oi""#, r#"a["diz \"oi\""]"#),
            (r"C:\fotos", r#"a["C:\\fotos"]"#),
        ] {
            assert_eq!(path_of(&[Step::Key("a"), Step::Key(key)]), written);
        }
    }

    #[test]
    fn what_the_terminal_would_obey_or_hide_is_escaped() {
        for (key, written) in [
            ("\u{1b}[2Ksenha", r#"["\u{1b}[2Ksenha"]"#),
            ("a\r\nb\t", r#"["a\u{d}\u{a}b\u{9}"]"#),
            ("\0", r#"["\u{0}"]"#),
            ("\u{9b}31m", r#"["\u{9b}31m"]"#),
            ("\u{7f}", r#"["\u{7f}"]"#),
            ("senha\u{202e}gpj", r#"["senha\u{202e}gpj"]"#),
            ("se\u{200b}nha", r#"["se\u{200b}nha"]"#),
            ("a\u{2028}b", r#"["a\u{2028}b"]"#),
            ("e\u{301}", r#"["e\u{301}"]"#),
            ("senha\u{345}", r#"["senha\u{345}"]"#),
            ("senha\u{3164}", r#"["senha\u{3164}"]"#),
            ("a\u{1160}b", r#"["a\u{1160}b"]"#),
            ("senha\u{2800}", r#"["senha\u{2800}"]"#),
            ("senha\u{13441}", r#"["senha\u{13441}"]"#),
            ("a\u{a0}b", r#"["a\u{a0}b"]"#),
        ] {
            assert_eq!(path_of(&[Step::Key(key)]), written);
        }
    }

    #[test]
    fn two_places_never_have_the_same_path() {
        let steps = [
            "",
            "a",
            "b",
            "a.b",
            ".",
            "0",
            "[0]",
            "a[0]",
            "\"",
            "\\",
            "\\\"",
            "\"][\"",
            "a\"].b[\"",
            "]",
            " ",
            "\n",
            "\\n",
            "\\u{a}",
            "u{a}",
            "é",
            "e\u{301}",
        ]
        .map(Step::Key)
        .into_iter()
        .chain([0, 1, 10].map(Step::Item))
        .collect::<Vec<_>>();
        let mut paths = HashSet::new();
        for first in &steps {
            assert!(paths.insert(path_of(&[*first])));
            for second in &steps {
                assert!(paths.insert(path_of(&[*first, *second])));
                for third in &steps {
                    let path = path_of(&[*first, *second, *third]);
                    assert!(paths.insert(path.clone()), "{path}");
                }
            }
        }
    }

    #[test]
    fn a_payload_nested_beyond_the_limit_is_a_failure_and_not_half_of_a_result() {
        assert_eq!(paths_in(&lists_inside_lists(127)).len(), 127);
        for levels in [128, 5000] {
            let content = Value::Array(vec![json!("antes"), lists_inside_lists(levels - 1)]);
            let picked = pick_from_places(&content, |place| Some(place.path()));
            assert_eq!(picked, Err(Unreadable::TooDeep), "{levels}");
        }
    }
}
