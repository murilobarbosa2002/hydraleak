use std::iter;

use serde_json::Value;

use crate::extraction::{HIDDEN_NAME, Unreadable};
use crate::json_in_text::{TextInside, TextOpener};
use crate::visible_text::is_visible;

pub(crate) const MOST_STEPS_IN_A_PATH: usize = 127;

#[derive(Clone, Copy)]
enum Step<'a> {
    Key { name: &'a str, position: usize },
    Item(usize),
}

pub struct Place<'a, 's> {
    steps: &'s [Step<'a>],
    pub value: &'a Value,
    pub inside: &'s TextInside,
}

impl<'a> Place<'a, '_> {
    #[must_use]
    pub fn key(&self) -> Option<&'a str> {
        match self.steps.last()? {
            Step::Key { name, .. } => Some(name),
            Step::Item(_) => None,
        }
    }

    pub(crate) fn values(&self) -> impl Iterator<Item = &Value> {
        iter::once(self.value).chain(self.inside.json())
    }

    #[must_use]
    pub fn path(&self) -> String {
        self.path_showing(|_, name| name)
    }

    pub(crate) fn path_showing(&self, part_to_show: impl Fn(usize, &'a str) -> &'a str) -> String {
        self.steps
            .iter()
            .enumerate()
            .map(|(depth, step)| match step {
                Step::Key { name, position } => {
                    let shown = part_to_show(depth, name);
                    if shown.len() < name.len() {
                        format!("[\"{}{HIDDEN_NAME}{position}\"]", escape(shown))
                    } else if !is_plain_name(name) {
                        format!("[\"{}\"]", escape(name))
                    } else if depth == 0 {
                        (*name).to_owned()
                    } else {
                        format!(".{name}")
                    }
                }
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
                    .all(|(step, name)| matches!(step, Step::Key { name: key, .. } if key == name))
        })
    }

    pub(crate) fn depth(&self) -> usize {
        self.steps.len()
    }

    pub(crate) fn bytes_of_names(&self) -> usize {
        self.steps
            .iter()
            .map(|step| match step {
                Step::Key { name, .. } => name.len(),
                Step::Item(_) => 0,
            })
            .sum()
    }
}

pub fn pick_from_places<Found: IntoIterator>(
    content: &Value,
    texts: &mut TextOpener,
    mut pick: impl FnMut(&Place) -> Found,
) -> Result<Vec<Found::Item>, Unreadable> {
    let mut picked = Vec::new();
    let see = |place: &Place| picked.extend(pick(place));
    Walk { texts, see }.visit_inside(content, &mut Vec::new())?;
    Ok(picked)
}

struct Walk<'t, See> {
    texts: &'t mut TextOpener,
    see: See,
}

impl<See: FnMut(&Place)> Walk<'_, See> {
    fn visit_inside<'a>(
        &mut self,
        value: &'a Value,
        steps: &mut Vec<Step<'a>>,
    ) -> Result<(), Unreadable> {
        match value {
            Value::Object(fields) => {
                fields
                    .iter()
                    .enumerate()
                    .try_for_each(|(position, (name, value))| {
                        self.visit(Step::Key { name, position }, value, steps)
                    })
            }
            Value::Array(items) => items
                .iter()
                .enumerate()
                .try_for_each(|(item, value)| self.visit(Step::Item(item), value, steps)),
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => Ok(()),
        }
    }

    fn visit<'a>(
        &mut self,
        step: Step<'a>,
        value: &'a Value,
        steps: &mut Vec<Step<'a>>,
    ) -> Result<(), Unreadable> {
        if steps.len() == MOST_STEPS_IN_A_PATH {
            return Err(Unreadable::TooDeep);
        }
        steps.push(step);
        let inside = self.texts.open(value, steps.len());
        (self.see)(&Place {
            steps,
            value,
            inside: &inside,
        });
        match &inside {
            TextInside::Json(content) => self.visit_inside(content, &mut steps.clone())?,
            TextInside::NoJson | TextInside::NotRead(_) => self.visit_inside(value, steps)?,
        }
        steps.pop();
        Ok(())
    }
}

fn is_plain_name(key: &str) -> bool {
    !key.is_empty()
        && !key.starts_with(char::is_numeric)
        && key
            .chars()
            .all(|letter| (letter.is_alphanumeric() || letter == '_') && is_visible(letter))
}

fn escape(name: &str) -> String {
    let marks = [
        name.starts_with(HIDDEN_NAME).then_some(0),
        find_a_position_at_the_end(name),
    ];
    name.char_indices()
        .map(|(at, letter)| match letter {
            '"' | '\\' => format!("\\{letter}"),
            _ if is_visible(letter) && !marks.contains(&Some(at)) => letter.to_string(),
            _ => letter.escape_unicode().to_string(),
        })
        .collect()
}

fn find_a_position_at_the_end(name: &str) -> Option<usize> {
    let (before, position) = name.rsplit_once(HIDDEN_NAME)?;
    let is_a_position =
        !position.is_empty() && position.bytes().all(|digit| digit.is_ascii_digit());
    is_a_position.then_some(before.len())
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use serde_json::json;

    use super::*;

    fn paths_in(content: &Value) -> Vec<String> {
        pick_from_places(content, &mut TextOpener::default(), |place| {
            Some(place.path())
        })
        .unwrap()
    }

    fn key(name: &str) -> Step<'_> {
        Step::Key { name, position: 7 }
    }

    fn path_of(steps: &[Step]) -> String {
        Place {
            steps,
            value: &Value::Null,
            inside: &TextInside::NoJson,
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
        let seen = pick_from_places(&content, &mut TextOpener::default(), |place| {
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
        let picked = pick_from_places(&content, &mut TextOpener::default(), |place| {
            let times = usize::try_from(place.value.as_u64().unwrap()).unwrap();
            vec![place.path(); times]
        });
        assert_eq!(picked.unwrap(), ["a", "a", "c"]);
    }

    #[test]
    fn a_key_that_is_not_a_plain_name_goes_in_brackets_and_quotes() {
        for (name, written) in [
            ("email", "a.email"),
            ("remember_token", "a.remember_token"),
            ("endereço", "a.endereço"),
            ("_2fa", "a._2fa"),
            ("2fa", r#"a["2fa"]"#),
            ("0", r#"a["0"]"#),
            ("", r#"a[""]"#),
            ("pedidos.index", r#"a["pedidos.index"]"#),
            ("nome completo", r#"a["nome completo"]"#),
            ("…", r#"a["\u{2026}"]"#),
            ("…3", r#"a["\u{2026}3"]"#),
            ("ver mais…", r#"a["ver mais…"]"#),
            ("data-id", r#"a["data-id"]"#),
            ("ana@loja.exemplo", r#"a["ana@loja.exemplo"]"#),
            ("d'água", r#"a["d'água"]"#),
            ("[0]", r#"a["[0]"]"#),
            (r#"diz "oi""#, r#"a["diz \"oi\""]"#),
            (r"C:\fotos", r#"a["C:\\fotos"]"#),
        ] {
            assert_eq!(path_of(&[key("a"), key(name)]), written);
        }
    }

    #[test]
    fn what_the_terminal_would_obey_or_hide_is_escaped() {
        for (name, written) in [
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
            ("a…0", r#"["a\u{2026}0"]"#),
            ("a…0b", r#"["a…0b"]"#),
            ("a…", r#"["a…"]"#),
        ] {
            assert_eq!(path_of(&[key(name)]), written);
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
        .map(key)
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
    fn a_hidden_name_is_written_as_its_position_and_never_as_another_place() {
        let shown = [
            "…",
            "…0",
            "…1",
            "…10",
            "\\u{2026}0",
            "u{2026}0",
            "a…",
            "a…0",
            "a…1",
            "a…10",
            "a\\u{2026}0",
            "a…0…1",
            "a……1",
            "a…0b",
            "0",
            "a",
        ];
        let hidden = |name, bytes_to_show| {
            [0, 1, 10].map(|position| (Step::Key { name, position }, bytes_to_show))
        };
        let steps: Vec<_> = shown
            .map(|name| (key(name), name.len()))
            .into_iter()
            .chain(hidden("ana@loja.exemplo", 0))
            .chain(hidden("a?nome=ana", "a".len()))
            .chain(hidden("a…0?nome=ana", "a…0".len()))
            .chain(hidden("a…?nome=ana", "a…".len()))
            .chain([0, 1, 10].map(|item| (Step::Item(item), 0)))
            .collect();
        let path_of = |chosen: &[(Step, usize)]| {
            let steps: Vec<_> = chosen.iter().map(|(step, _)| *step).collect();
            let place = Place {
                steps: &steps,
                value: &Value::Null,
                inside: &TextInside::NoJson,
            };
            place.path_showing(|depth, name| &name[..chosen[depth].1])
        };
        let mut paths = HashSet::new();
        for first in &steps {
            assert!(paths.insert(path_of(&[*first])));
            for second in &steps {
                assert!(paths.insert(path_of(&[*first, *second])));
                for third in &steps {
                    let path = path_of(&[*first, *second, *third]);
                    assert!(!path.contains("ana"), "{path}");
                    assert!(paths.insert(path.clone()), "{path}");
                }
            }
        }
        assert!(paths.contains(r#"a["…10"][1]"#));
        assert!(paths.contains(r#"a["a…10"]["a\u{2026}10"]"#));
    }

    #[test]
    fn a_payload_nested_beyond_the_limit_is_a_failure_and_not_half_of_a_result() {
        assert_eq!(paths_in(&lists_inside_lists(127)).len(), 127);
        for levels in [128, 5000] {
            let content = Value::Array(vec![json!("antes"), lists_inside_lists(levels - 1)]);
            let picked = pick_from_places(&content, &mut TextOpener::default(), |place| {
                Some(place.path())
            });
            assert_eq!(picked, Err(Unreadable::TooDeep), "{levels}");
        }
    }

    #[test]
    fn a_json_inside_a_text_goes_on_with_the_path_of_the_text() {
        let twice = json!({"c": json!([{"d": 1}]).to_string()}).to_string();
        let content = json!({"a": [twice], "e": "[1"});
        assert_eq!(
            paths_in(&content),
            ["a", "a[0]", "a[0].c", "a[0].c[0]", "a[0].c[0].d", "e"]
        );
    }

    #[test]
    fn a_json_too_deep_inside_a_text_does_not_hide_the_rest() {
        let deep = lists_inside_lists(126).to_string();
        let content = json!({"a": {"b": deep}, "c": 1});
        assert_eq!(paths_in(&content), ["a", "a.b", "c"]);
    }
}
