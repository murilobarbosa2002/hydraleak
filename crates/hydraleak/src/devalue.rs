use std::collections::{BTreeSet, VecDeque};
use std::ops::RangeInclusive;

use serde::de::IgnoredAny;
use serde_json::{Map, Value};

use crate::extraction::Unreadable;
use crate::json_reader::LARGEST_PAYLOADS_OF_A_FRAMEWORK;
use crate::places::MOST_STEPS_IN_A_PATH;

const MOST_BYTES_UNFOLDED_IN_A_PAGE: usize = LARGEST_PAYLOADS_OF_A_FRAMEWORK;
const BYTES_OF_A_CITATION: usize = 2;
const MOST_TYPES_AROUND_A_VALUE: usize = 100;
const VALUES_WITHOUT_A_POSITION: RangeInclusive<i64> = -6..=-1;
const MARK_OF_A_SPARSE_LIST: i64 = -7;
const MARK_OF_A_SET: &str = "Set";
const MARK_OF_A_MAP: &str = "Map";
const MARK_OF_AN_OBJECT_WITHOUT_PROTOTYPE: &str = "null";
const STARTS_OF_JSON: [&str; 2] = ["{\"", "[{\""];
const NAME_OF_THE_PAIRS_WITHOUT_ONE: &str = "entries";

type PathInside = &'static [&'static str];

pub struct TextWithJson {
    pub start: Start<'static>,
    pub path: PathInside,
}

#[derive(PartialEq, Eq)]
pub enum Start<'a> {
    Root,
    Type(&'a str),
    Field(&'a str),
}

pub fn is_a_list_of_positions(text: &str) -> bool {
    let Ok(items) = serde_json::from_str::<Vec<Value>>(text) else {
        return is_a_whole_list(text);
    };
    let mut is_cited = vec![false; items.len()];
    let mut cites_something = false;
    let mut cite = |cited: &Value| {
        cites_something = true;
        match read_position(cited) {
            Ok(Some(position)) => is_cited
                .get_mut(position)
                .map(|is_cited| *is_cited = true)
                .is_some(),
            Ok(None) => true,
            Err(_) => false,
        }
    };
    let has_only_positions = items.iter().all(|item| match read_item(item) {
        Some(Item::Simple(_)) => true,
        Some(Item::Typed(_, cited)) => cite(cited),
        Some(Item::Container(container)) => match container {
            Container::Object(fields) => fields.values().all(&mut cite),
            Container::List(cited) | Container::Pairs(Names::Cited, cited) => {
                cited.iter().all(&mut cite)
            }
            Container::SparseList(pairs) | Container::Pairs(Names::Written, pairs) => {
                values_of(pairs).all(&mut cite)
            }
            Container::PairsWithoutAName(cited) => cited.into_iter().all(&mut cite),
        },
        None => false,
    });
    has_only_positions && cites_something && is_cited.into_iter().skip(1).all(|is_cited| is_cited)
}

fn is_a_whole_list(text: &str) -> bool {
    serde_json::from_str::<Vec<IgnoredAny>>(text).is_ok()
}

pub struct Unfolded {
    pub content: Value,
    pub cut: Option<Unreadable>,
}

pub struct Unfolder {
    bytes_left: usize,
    texts_with_json: &'static [TextWithJson],
}

impl Unfolder {
    #[must_use]
    pub fn new(texts_with_json: &'static [TextWithJson]) -> Self {
        Self {
            bytes_left: MOST_BYTES_UNFOLDED_IN_A_PAGE,
            texts_with_json,
        }
    }

    pub fn unfold(&mut self, list: Value) -> Result<Unfolded, Unreadable> {
        let items = list
            .as_array()
            .filter(|items| !items.is_empty())
            .ok_or(Unreadable::UnexpectedShape)?;
        let path_to_json = self.path_to_json(&Start::Root);
        let mut walk = Walk {
            unfolder: self,
            items,
            is_placed: vec![false; items.len()],
            waiting: VecDeque::new(),
            parts_to_come: 0,
            cut: None,
        };
        let root = walk.place(&Value::from(0), 0, path_to_json);
        let mut parts = Vec::new();
        while let Some(next) = walk.waiting.pop_front() {
            parts.push(walk.expand(next));
        }
        let cut = walk.cut;
        drop(list);
        Ok(Unfolded {
            content: assemble(root, parts),
            cut,
        })
    }

    fn spend(&mut self, bytes: usize) -> Result<(), Unreadable> {
        self.bytes_left = self
            .bytes_left
            .checked_sub(bytes)
            .ok_or(Unreadable::TooLarge)?;
        Ok(())
    }

    fn copy(&mut self, value: &Value) -> Result<Value, Unreadable> {
        self.spend(value.as_str().map_or(0, str::len))?;
        Ok(value.clone())
    }

    fn path_to_json(&self, start: &Start) -> Option<PathInside> {
        self.texts_with_json
            .iter()
            .find(|text| text.start == *start)
            .map(|text| text.path)
    }
}

enum Item<'a> {
    Simple(&'a Value),
    Typed(&'a str, &'a Value),
    Container(Container<'a>),
}

enum Container<'a> {
    Object(&'a Map<String, Value>),
    List(&'a [Value]),
    SparseList(&'a [Value]),
    Pairs(Names, &'a [Value]),
    PairsWithoutAName(Vec<&'a Value>),
}

#[derive(Clone, Copy)]
enum Names {
    Written,
    Cited,
}

fn read_item(item: &Value) -> Option<Item<'_>> {
    let parts = match item {
        Value::Array(parts) => parts,
        Value::Object(fields) => return Some(Item::Container(Container::Object(fields))),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {
            return Some(Item::Simple(item));
        }
    };
    let container = match parts.split_first() {
        Some((Value::String(kind), rest)) => match kind.as_str() {
            MARK_OF_A_SET => Container::List(rest),
            MARK_OF_A_MAP => Container::Pairs(Names::Cited, rest),
            MARK_OF_AN_OBJECT_WITHOUT_PROTOTYPE => Container::Pairs(Names::Written, rest),
            _ => {
                let inside = rest.first()?;
                return match inside {
                    Value::Number(_) => Some(Item::Typed(kind, inside)),
                    Value::Null | Value::Bool(_) | Value::String(_) => Some(Item::Simple(inside)),
                    Value::Array(_) | Value::Object(_) => None,
                };
            }
        },
        Some((mark, rest)) if *mark == MARK_OF_A_SPARSE_LIST => {
            Container::SparseList(rest.get(1..)?)
        }
        _ => Container::List(parts),
    };
    Some(Item::Container(container))
}

fn read_position(cited: &Value) -> Result<Option<usize>, Unreadable> {
    let number = cited.as_i64().ok_or(Unreadable::UnexpectedShape)?;
    if VALUES_WITHOUT_A_POSITION.contains(&number) {
        return Ok(None);
    }
    usize::try_from(number)
        .map(Some)
        .map_err(|_| Unreadable::UnexpectedShape)
}

fn values_of(pairs: &[Value]) -> impl Iterator<Item = &Value> {
    pairs.iter().skip(1).step_by(2)
}

enum Reached<'a> {
    Simple(&'a Value, Option<usize>),
    Container(Container<'a>, usize, Option<PathInside>),
}

enum Child {
    Ready(Value),
    ToCome(usize),
}

enum Part {
    Object(Vec<(String, Child)>),
    List(Vec<Child>),
}

struct Waiting<'a> {
    container: Container<'a>,
    depth: usize,
    path_to_json: Option<PathInside>,
}

struct Walk<'a, 'u> {
    unfolder: &'u mut Unfolder,
    items: &'a [Value],
    is_placed: Vec<bool>,
    waiting: VecDeque<Waiting<'a>>,
    parts_to_come: usize,
    cut: Option<Unreadable>,
}

impl<'a> Walk<'a, '_> {
    fn reach(&mut self, cited: &Value) -> Result<Reached<'a>, Unreadable> {
        let mut path_to_json = None;
        let mut position = self.read_paid_position(cited)?;
        for _ in 0..=MOST_TYPES_AROUND_A_VALUE {
            let Some(at) = position else {
                return Ok(Reached::Simple(&Value::Null, None));
            };
            let item = self.items.get(at).and_then(read_item);
            match item.ok_or(Unreadable::UnexpectedShape)? {
                Item::Simple(value) => return Ok(Reached::Simple(value, position)),
                Item::Typed(kind, inside) => {
                    path_to_json = self
                        .unfolder
                        .path_to_json(&Start::Type(kind))
                        .or(path_to_json);
                    position = self.read_paid_position(inside)?;
                }
                Item::Container(container) => {
                    return Ok(Reached::Container(container, at, path_to_json));
                }
            }
        }
        Err(Unreadable::TooDeep)
    }

    fn read_paid_position(&mut self, cited: &Value) -> Result<Option<usize>, Unreadable> {
        self.unfolder.spend(BYTES_OF_A_CITATION)?;
        read_position(cited)
    }

    fn fail(&mut self, reason: Unreadable) -> Value {
        self.cut.get_or_insert(reason);
        Value::Null
    }

    fn place(&mut self, cited: &Value, depth: usize, path_to_json: Option<PathInside>) -> Child {
        self.try_to_place(cited, depth, path_to_json)
            .unwrap_or_else(|reason| Child::Ready(self.fail(reason)))
    }

    fn try_to_place(
        &mut self,
        cited: &Value,
        depth: usize,
        path_from_above: Option<PathInside>,
    ) -> Result<Child, Unreadable> {
        match self.reach(cited)? {
            Reached::Simple(Value::String(text), Some(position))
                if matches!(path_from_above, Some([]))
                    && STARTS_OF_JSON.iter().any(|start| text.starts_with(start))
                    && !self.is_placed[position] =>
            {
                self.is_placed[position] = true;
                Ok(Child::Ready(self.open(text, depth)))
            }
            Reached::Simple(value, _) => self.unfolder.copy(value).map(Child::Ready),
            Reached::Container(..) if depth == MOST_STEPS_IN_A_PATH => Err(Unreadable::TooDeep),
            Reached::Container(container, position, _) if self.is_placed[position] => {
                Ok(Child::Ready(self.repeat(&container)))
            }
            Reached::Container(container, position, path) => {
                self.is_placed[position] = true;
                Ok(self.wait_for(container, depth, path.or(path_from_above)))
            }
        }
    }

    fn wait_for(
        &mut self,
        container: Container<'a>,
        depth: usize,
        path_to_json: Option<PathInside>,
    ) -> Child {
        self.waiting.push_back(Waiting {
            container,
            depth,
            path_to_json,
        });
        self.parts_to_come += 1;
        Child::ToCome(self.parts_to_come - 1)
    }

    fn open(&mut self, text: &str, depth: usize) -> Value {
        let reason = match serde_json::from_str(text) {
            Ok(value) if depth + count_levels(&value) <= MOST_STEPS_IN_A_PATH => return value,
            Ok(_) => Unreadable::TooDeep,
            Err(_) => Unreadable::InvalidJson,
        };
        self.fail(reason);
        Value::from(text)
    }

    fn repeat(&mut self, container: &Container<'a>) -> Value {
        match container {
            Container::List(cited) => self.copy_simple_values(cited.iter()),
            Container::SparseList(pairs) => self.copy_simple_values(values_of(pairs)),
            Container::Object(_) | Container::Pairs(..) | Container::PairsWithoutAName(_) => {
                Value::Null
            }
        }
    }

    fn copy_simple_values(&mut self, cited: impl Iterator<Item = &'a Value>) -> Value {
        cited
            .map(|cited| {
                self.reach(cited)
                    .and_then(|reached| match reached {
                        Reached::Simple(value, _) => self.unfolder.copy(value),
                        Reached::Container(..) => Ok(Value::Null),
                    })
                    .unwrap_or_else(|reason| self.fail(reason))
            })
            .collect()
    }

    fn expand(&mut self, waiting: Waiting<'a>) -> Part {
        let depth = waiting.depth + 1;
        let path = waiting.path_to_json;
        match waiting.container {
            Container::Object(fields) => {
                let fields = fields.iter().map(|(name, cited)| (name.clone(), cited));
                Part::Object(self.place_fields(fields, depth, path))
            }
            Container::List(cited) => self.expand_list(cited.iter(), depth, path),
            Container::SparseList(pairs) => self.expand_list(values_of(pairs), depth, path),
            Container::Pairs(names, parts) => self.expand_pairs(names, parts, depth, path),
            Container::PairsWithoutAName(cited) => self.expand_list(cited.into_iter(), depth, path),
        }
    }

    fn place_fields(
        &mut self,
        fields: impl Iterator<Item = (String, &'a Value)>,
        depth: usize,
        path_to_json: Option<PathInside>,
    ) -> Vec<(String, Child)> {
        fields
            .map(|(name, cited)| {
                let path = match path_to_json {
                    Some([first, rest @ ..]) if *first == name => Some(rest),
                    _ => self.unfolder.path_to_json(&Start::Field(&name)),
                };
                let child = self.place(cited, depth, path);
                (name, child)
            })
            .collect()
    }

    fn expand_list(
        &mut self,
        cited: impl Iterator<Item = &'a Value>,
        depth: usize,
        path_to_json: Option<PathInside>,
    ) -> Part {
        Part::List(
            cited
                .map(|cited| self.place(cited, depth, path_to_json))
                .collect(),
        )
    }

    fn expand_pairs(
        &mut self,
        names: Names,
        parts: &'a [Value],
        depth: usize,
        path_to_json: Option<PathInside>,
    ) -> Part {
        let mut taken = match names {
            Names::Written => BTreeSet::new(),
            Names::Cited => BTreeSet::from([NAME_OF_THE_PAIRS_WITHOUT_ONE.to_owned()]),
        };
        let mut fields = Vec::new();
        let mut without_a_name = Vec::new();
        for pair in parts.chunks(2) {
            match (pair, self.read_name(names, &pair[0])) {
                ([_, cited], Some(name)) if taken.insert(name.clone()) => {
                    fields.push((name, cited));
                }
                _ => without_a_name.extend(pair),
            }
        }
        let mut fields = self.place_fields(fields.into_iter(), depth, path_to_json);
        if !without_a_name.is_empty() {
            if matches!(names, Names::Written)
                && !taken.insert(NAME_OF_THE_PAIRS_WITHOUT_ONE.to_owned())
            {
                self.fail(Unreadable::UnexpectedShape);
            }
            let pairs = if depth == MOST_STEPS_IN_A_PATH {
                Child::Ready(self.fail(Unreadable::TooDeep))
            } else {
                self.wait_for(Container::PairsWithoutAName(without_a_name), depth, None)
            };
            fields.push((NAME_OF_THE_PAIRS_WITHOUT_ONE.to_owned(), pairs));
        }
        Part::Object(fields)
    }

    fn read_name(&mut self, names: Names, key: &Value) -> Option<String> {
        match names {
            Names::Written => key.as_str().map(str::to_owned),
            Names::Cited => match self.reach(key) {
                Ok(Reached::Simple(Value::String(name), _)) => {
                    self.unfolder.spend(name.len()).ok()?;
                    Some(name.clone())
                }
                Ok(Reached::Simple(key, _)) => Some(key.to_string()),
                Ok(Reached::Container(..)) | Err(_) => None,
            },
        }
    }
}

fn count_levels(value: &Value) -> usize {
    match value {
        Value::Array(items) => 1 + items.iter().map(count_levels).max().unwrap_or(0),
        Value::Object(fields) => 1 + fields.values().map(count_levels).max().unwrap_or(0),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => 0,
    }
}

fn assemble(root: Child, parts: Vec<Part>) -> Value {
    let mut built = vec![Value::Null; parts.len()];
    let finish = |child, built: &mut Vec<Value>| match child {
        Child::Ready(value) => value,
        Child::ToCome(index) => built[index].take(),
    };
    for (index, part) in parts.into_iter().enumerate().rev() {
        built[index] = match part {
            Part::Object(fields) => fields
                .into_iter()
                .map(|(name, child)| (name, finish(child, &mut built)))
                .collect(),
            Part::List(items) => items
                .into_iter()
                .map(|child| finish(child, &mut built))
                .collect(),
        };
    }
    finish(root, &mut built)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::places::pick_from_places;

    const TEXTS_WITH_JSON: &[TextWithJson] = &[
        TextWithJson {
            start: Start::Type("Island"),
            path: &["params", "props"],
        },
        TextWithJson {
            start: Start::Field("__nuxt_island"),
            path: &["params", "props"],
        },
        TextWithJson {
            start: Start::Root,
            path: &["error", "data"],
        },
    ];

    fn unfold(list: &Value) -> Unfolded {
        Unfolder::new(TEXTS_WITH_JSON).unfold(list.clone()).unwrap()
    }

    fn assert_unfolds(cases: impl IntoIterator<Item = (Value, Value)>) {
        for (written, read) in cases {
            let unfolded = unfold(&written);
            assert_eq!(unfolded.content, read, "{written}");
            assert_eq!(unfolded.cut, None, "{written}");
        }
    }

    fn assert_cuts(cases: impl IntoIterator<Item = (Value, Value, Unreadable)>) {
        for (written, read, reason) in cases {
            let unfolded = unfold(&written);
            assert_eq!(unfolded.content, read, "{written}");
            assert_eq!(unfolded.cut, Some(reason), "{written}");
        }
    }

    fn paths_in(content: &Value) -> Vec<String> {
        pick_from_places(content, |place| Some(place.path())).unwrap()
    }

    fn lists_in_a_row(size: usize) -> Value {
        let mut list: Vec<_> = (1..size).map(|next| json!([next])).collect();
        list.push(json!([]));
        Value::Array(list)
    }

    #[test]
    fn each_form_the_library_writes_comes_out_as_the_value_it_holds() {
        assert_unfolds([
            (
                json!([{"id": 1, "name": 2, "active": 3, "phone": 4}, 7, "Ana", true, null]),
                json!({"id": 7, "name": "Ana", "active": true, "phone": null}),
            ),
            (json!([[1, 2], "a", 5]), json!(["a", 5])),
            (json!([[]]), json!([])),
            (json!(["só texto"]), json!("só texto")),
            (
                json!([{"a": -1, "b": -3, "c": -4, "d": -5, "e": -6}]),
                json!({"a": null, "b": null, "c": null, "d": null, "e": null}),
            ),
            (
                json!([[-2, 1, -1, -2, 2], "a", "b"]),
                json!([null, "a", null, null, "b"]),
            ),
            (
                json!([{"at": 1, "never": 2}, ["Date", "2026-01-02T03:04:05.000Z"], ["Date", ""]]),
                json!({"at": "2026-01-02T03:04:05.000Z", "never": ""}),
            ),
            (
                json!([{"slug": 1, "cpf": 2, "total": 3}, ["RegExp", "^[a-z]+$", "i"], ["BigInt", "52998224725"], ["Object", 4], 42]),
                json!({"slug": "^[a-z]+$", "cpf": "52998224725", "total": 42}),
            ),
            (
                json!([{"all": 1, "part": 3}, ["Uint8Array", 2], ["ArrayBuffer", "AQIDBA=="], ["Uint8Array", 2, 1, 2]]),
                json!({"all": "AQIDBA==", "part": "AQIDBA=="}),
            ),
            (
                json!([{"next": 1, "birth": 2}, ["URL", "https://loja.exemplo/?a=1"], ["Temporal.PlainDate", "1990-01-02"]]),
                json!({"next": "https://loja.exemplo/?a=1", "birth": "1990-01-02"}),
            ),
            (
                json!([{"roles": 1, "none": 4}, ["Set", 2, 3], "admin", "editor", ["Set"]]),
                json!({"roles": ["admin", "editor"], "none": []}),
            ),
            (
                json!([["null", "cpf", 1, "name", 2], "529.982.247-25", "Ana"]),
                json!({"cpf": "529.982.247-25", "name": "Ana"}),
            ),
            (json!([["null"]]), json!({})),
            (
                json!([["null", "entries", 1], "a1"]),
                json!({"entries": "a1"}),
            ),
        ]);
    }

    #[test]
    fn the_keys_of_a_map_become_names_when_they_can() {
        assert_unfolds([
            (
                json!([["Map", 1, 2, 3, 4], "api_token", "a1", 7, "b2"]),
                json!({"api_token": "a1", "7": "b2"}),
            ),
            (
                json!([["Map", 1, 2, -1, 3], true, "a1", "b2"]),
                json!({"true": "a1", "null": "b2"}),
            ),
            (json!([["Map"]]), json!({})),
        ]);
    }

    #[test]
    fn a_key_that_is_not_a_name_does_not_take_the_name_of_the_others() {
        assert_unfolds([
            (
                json!([["Map", 1, 3, 4, 5], {"store": 2}, 9, "x", "password", "a1"]),
                json!({"password": "a1", "entries": [{"store": 9}, "x"]}),
            ),
            (
                json!([
                    ["Map", 1, 2, 3, 4, 5, 6],
                    1,
                    "x",
                    "1",
                    "y",
                    "password",
                    "a1"
                ]),
                json!({"1": "x", "password": "a1", "entries": ["1", "y"]}),
            ),
            (
                json!([["Map", 1, 2], "entries", "a1"]),
                json!({"entries": ["entries", "a1"]}),
            ),
        ]);
    }

    #[test]
    fn the_types_around_a_value_are_not_part_of_the_path() {
        assert_unfolds([
            (
                json!([["ShallowReactive", 1], {"data": 2}, ["ShallowReactive", 3], {"account": 4}, ["Ref", 5], {"password": 6}, "a1"]),
                json!({"data": {"account": {"password": "a1"}}}),
            ),
            (
                json!([{"max": 1, "empty": 2}, ["Ref", -4], ["EmptyRef", 3], "null"]),
                json!({"max": null, "empty": "null"}),
            ),
        ]);
    }

    #[test]
    fn a_type_of_the_application_does_not_hide_what_it_holds() {
        assert_unfolds([
            (
                json!([{"place": 1}, ["Ponto", 2], [3, 4], 3, 4]),
                json!({"place": [3, 4]}),
            ),
            (json!([["Preco", "a1"]]), json!("a1")),
            (
                json!([["Date", 1], {"password": 2}, "a1"]),
                json!({"password": "a1"}),
            ),
            (
                json!([["Set", 1], {"password": 2}, "a1"]),
                json!([{"password": "a1"}]),
            ),
            (
                json!([["Map", 1], {"password": 2}, "a1"]),
                json!({"entries": [{"password": "a1"}]}),
            ),
            (
                json!([["null", 1], {"password": 2}, "a1"]),
                json!({"entries": [{"password": "a1"}]}),
            ),
        ]);
    }

    #[test]
    fn a_simple_value_comes_out_in_every_field_that_cites_it() {
        assert_unfolds([(
            json!([{"login": 1, "password": 1}, "a1"]),
            json!({"login": "a1", "password": "a1"}),
        )]);
    }

    #[test]
    fn an_object_comes_out_once_in_the_shortest_path() {
        assert_unfolds([
            (
                json!([{"a": 1, "z": 2}, {"deep": 2}, {"password": 3}, "a1"]),
                json!({"a": {"deep": null}, "z": {"password": "a1"}}),
            ),
            (
                json!([{"name": 1, "orders": 2}, "Ana", [3], {"id": 4, "customer": 0}, 1]),
                json!({"name": "Ana", "orders": [{"id": 1, "customer": null}]}),
            ),
            (
                json!([[1, 1], ["Map", 2, 3], "token", "a1"]),
                json!([{"token": "a1"}, null]),
            ),
        ]);
    }

    #[test]
    fn a_list_cited_again_brings_its_simple_values() {
        assert_unfolds([
            (
                json!([{"codes": 1, "tokens": 1}, [2, 3, 5], "a1", ["Ref", 4], "b2", {"id": 6}, 7]),
                json!({"codes": ["a1", "b2", {"id": 7}], "tokens": ["a1", "b2", null]}),
            ),
            (
                json!([{"codes": 1, "tokens": 1}, ["Set", 2], "a1"]),
                json!({"codes": ["a1"], "tokens": ["a1"]}),
            ),
            (
                json!([{"codes": 1, "tokens": 1}, [-7, 4, 3, 2], "a1"]),
                json!({"codes": ["a1"], "tokens": ["a1"]}),
            ),
        ]);
    }

    #[test]
    fn what_fails_inside_a_list_cited_again_does_not_hide_the_rest_of_it() {
        assert_cuts([(
            json!([{"codes": 1, "tokens": 1}, [2, 99, 2], "a1"]),
            json!({"codes": ["a1", null, "a1"], "tokens": ["a1", null, "a1"]}),
            Unreadable::UnexpectedShape,
        )]);
    }

    #[test]
    fn a_sparse_list_is_a_list_with_only_what_was_written() {
        assert_unfolds([
            (
                json!([{"recovery_codes": 1}, [-7, 8, 5, 2, 6, 3], "a1", "b2"]),
                json!({"recovery_codes": ["a1", "b2"]}),
            ),
            (
                json!([[-7, 4_294_967_295_u32, 5000, 1], {"token": 2}, "a1"]),
                json!([{"token": "a1"}]),
            ),
            (json!([[-7, 4_294_967_295_u32]]), json!([])),
        ]);
    }

    #[test]
    fn a_text_with_json_is_opened_only_where_the_framework_writes_one() {
        let user = r#"{"user":{"password":"a1"}}"#;
        let opened = json!({"user": {"password": "a1"}});
        assert_unfolds([
            (
                json!([["Island", 1], {"key": 2, "params": 3}, "Card", {"props": 4}, user]),
                json!({"key": "Card", "params": {"props": opened}}),
            ),
            (
                json!([["Island", 1], ["Reactive", 2], {"params": 3}, {"props": 4}, user]),
                json!({"params": {"props": opened}}),
            ),
            (
                json!([["ShallowReactive", 1], {"error": 2}, ["null", "message", 3, "data", 4], "x", user]),
                json!({"error": {"message": "x", "data": opened}}),
            ),
            (
                json!([{"error": 1}, {"data": 2}, [3, 4], user, "{}"]),
                json!({"error": {"data": [opened, "{}"]}}),
            ),
            (
                json!([{"error": 1, "data": 2}, {"message": 2, "data": 3}, user, {"data": 2}]),
                json!({"error": {"message": user, "data": {"data": user}}, "data": user}),
            ),
            (
                json!([{"data": 1}, {"__nuxt_island": 2, "html": 5}, {"key": 5, "params": 3}, {"props": 4}, user, "x"]),
                json!({"data": {"__nuxt_island": {"key": "x", "params": {"props": opened}}, "html": "x"}}),
            ),
            (
                json!([{"error": 1}, {"data": 2}, r#"[{"password":"a1"}]"#]),
                json!({"error": {"data": [{"password": "a1"}]}}),
            ),
            (
                json!([["Island", 1], {"params": 2}, user]),
                json!({"params": user}),
            ),
        ]);
    }

    #[test]
    fn a_text_with_json_is_opened_once() {
        let user = r#"{"password":"a1"}"#;
        assert_unfolds([(
            json!([[1, 3], ["Island", 2], {"params": 5}, ["Island", 4], {"params": 6}, {"props": 7}, {"props": 7}, user]),
            json!([{"params": {"props": {"password": "a1"}}}, {"params": {"props": user}}]),
        )]);
        assert_unfolds([(
            json!([{"error": 1}, {"data": 2}, [3, 3], user]),
            json!({"error": {"data": [{"password": "a1"}, user]}}),
        )]);
    }

    #[test]
    fn a_common_text_where_a_json_could_be_is_not_a_failure() {
        for text in [
            "Conta recusada",
            "[object Object]",
            "[GET] falhou",
            "{erro} interno",
            "",
        ] {
            assert_unfolds([(
                json!([{"error": 1}, {"data": 2}, text]),
                json!({"error": {"data": text}}),
            )]);
        }
    }

    #[test]
    fn a_text_with_broken_json_is_a_failure_and_stays_as_a_text() {
        let broken = r#"{"user":{"password":"a1""#;
        assert_cuts([(
            json!([{"error": 1}, {"data": 2, "message": 3}, broken, "Falhou"]),
            json!({"error": {"data": broken, "message": "Falhou"}}),
            Unreadable::InvalidJson,
        )]);
    }

    #[test]
    fn what_does_not_make_sense_is_a_failure_that_does_not_hide_the_rest() {
        let read = json!({"bad": null, "password": "a1"});
        for bad in [
            json!(99),
            json!(-7),
            json!(-99),
            json!(1.5),
            json!("1"),
            json!(null),
            json!([1]),
        ] {
            let list = json!([{"bad": bad, "password": 1}, "a1"]);
            assert_cuts([(list, read.clone(), Unreadable::UnexpectedShape)]);
        }
        assert_cuts([(
            json!([["null", "entries", 1, 2, 2], {"password": 3}, "x", "a1"]),
            json!({"entries": ["x", "x"]}),
            Unreadable::UnexpectedShape,
        )]);
        for bad in [json!(["Date"]), json!(["Ref", [1]]), json!([-7])] {
            let list = json!([{"bad": 2, "password": 1}, "a1", bad]);
            assert_cuts([(list, read.clone(), Unreadable::UnexpectedShape)]);
        }
    }

    #[test]
    fn only_a_list_with_something_in_it_is_a_payload() {
        for list in [
            json!([]),
            json!({"a": 1}),
            json!(-1),
            json!("a"),
            json!(null),
        ] {
            let reason = Unfolder::new(&[]).unfold(list.clone()).err();
            assert_eq!(reason, Some(Unreadable::UnexpectedShape), "{list}");
        }
    }

    #[test]
    fn a_value_can_have_a_hundred_types_around_it() {
        for (types, read, reason) in [
            (100, json!("a1"), None),
            (101, json!(null), Some(Unreadable::TooDeep)),
        ] {
            let mut list: Vec<_> = (1..=types).map(|next| json!(["Ref", next])).collect();
            list.push(json!("a1"));
            let unfolded = unfold(&Value::Array(list));
            assert_eq!((unfolded.content, unfolded.cut), (read, reason), "{types}");
        }
    }

    #[test]
    fn types_that_never_reach_a_value_are_a_failure() {
        let mut types: Vec<_> = (3..20_000).map(|next| json!(["Ref", next])).collect();
        types.push(json!(["Ref", 2]));
        let mut list = vec![json!({"bad": 2, "password": 1}), json!("a1")];
        list.append(&mut types);
        assert_cuts([
            (
                Value::Array(list),
                json!({"bad": null, "password": "a1"}),
                Unreadable::TooDeep,
            ),
            (
                json!([{"bad": 2, "password": 1}, "a1", ["Ref", 2]]),
                json!({"bad": null, "password": "a1"}),
                Unreadable::TooDeep,
            ),
        ]);
    }

    #[test]
    fn what_is_too_deep_is_cut_where_the_places_end() {
        let fits = unfold(&lists_in_a_row(127));
        assert_eq!((fits.cut, paths_in(&fits.content).len()), (None, 126));
        let cut = unfold(&lists_in_a_row(20_000));
        assert_eq!(
            (cut.cut, paths_in(&cut.content).len()),
            (Some(Unreadable::TooDeep), 127)
        );
    }

    #[test]
    fn what_is_cited_again_too_deep_does_not_pass_the_end_of_the_places() {
        for again in [json!([2]), json!([-7, 9, 8, 2])] {
            for (lists, reason) in [(125, None), (126, Some(Unreadable::TooDeep))] {
                let mut list = vec![json!({"deep": 3, "tokens": 1}), again.clone(), json!("a1")];
                list.extend((4..lists + 3).map(|next| json!([next])));
                list.push(json!([1]));
                let unfolded = unfold(&Value::Array(list));
                assert_eq!(unfolded.cut, reason, "{lists}");
                assert_eq!(paths_in(&unfolded.content).len(), 129, "{lists}");
            }
        }
        let mut list: Vec<_> = (1..127).map(|next| json!([next])).collect();
        list.extend([json!(["Map", 127]), json!([])]);
        let unfolded = unfold(&Value::Array(list));
        assert_eq!(unfolded.cut, Some(Unreadable::TooDeep));
        assert_eq!(paths_in(&unfolded.content).len(), 127);
    }

    #[test]
    fn json_inside_a_text_counts_for_the_depth() {
        for (levels, reason) in [(125, None), (126, Some(Unreadable::TooDeep))] {
            let lists = format!(
                r#"{{"a":{}{}}}"#,
                "[".repeat(levels - 1),
                "]".repeat(levels - 1)
            );
            let objects = format!("{}1{}", r#"{"a":"#.repeat(levels), "}".repeat(levels));
            for text in [lists, objects] {
                let unfolded = unfold(&json!([{"error": 1}, {"data": 2}, text]));
                assert_eq!(unfolded.cut, reason, "{levels}");
                assert!(!paths_in(&unfolded.content).is_empty(), "{levels}");
            }
        }
    }

    #[test]
    fn citations_that_double_at_each_level_do_not_grow() {
        let levels = 100;
        let mut list: Vec<_> = (1..levels).map(|next| json!([next, next])).collect();
        list.push(json!({"password": levels}));
        list.push(json!("a1"));
        let unfolded = unfold(&Value::Array(list));
        assert_eq!(unfolded.cut, None);
        let paths = paths_in(&unfolded.content);
        assert_eq!(paths.len(), 4 * (levels - 1) - 1);
        assert!(paths.contains(&format!("{}.password", "[0]".repeat(levels - 1))));
    }

    #[test]
    fn a_long_text_cited_too_many_times_is_cut_and_the_rest_comes_out() {
        let mut list = vec![json!({"notes": 1, "user": 2})];
        list.push(json!(vec![5; 100]));
        list.extend([json!({"password": 3, "id": 4}), json!("a1"), json!(7)]);
        list.push(json!("x".repeat(1024 * 1024)));
        let mut unfolded = unfold(&Value::Array(list));
        assert_eq!(unfolded.cut, Some(Unreadable::TooLarge));
        assert_eq!(
            unfolded.content["user"].take(),
            json!({"password": "a1", "id": 7})
        );
        let notes = unfolded.content["notes"].as_array().unwrap();
        assert_eq!(notes.iter().filter(|note| note.is_string()).count(), 9);
    }

    #[test]
    fn a_long_list_cited_many_times_ends() {
        let size = 200_000;
        for (item, reason) in [
            (json!(2), Unreadable::TooLarge),
            (json!(99_999_999), Unreadable::UnexpectedShape),
        ] {
            let list = json!([vec![1; size], vec![item; size], "a1"]);
            assert_eq!(unfold(&list).cut, Some(reason));
        }
    }

    #[test]
    fn a_long_key_cited_many_times_in_a_map_ends() {
        let mut map = vec![json!("Map")];
        map.extend([json!(1), json!(2)].into_iter().cycle().take(400_000));
        let list = json!([map, "k".repeat(4 * 1024 * 1024), "a1"]);
        assert_eq!(unfold(&list).cut, Some(Unreadable::TooLarge));
    }

    #[test]
    fn everything_that_is_copied_counts_for_the_limit() {
        let long = "x".repeat(1024 * 1024);
        let maps = (0..11).map(|_| json!(["Map", 1, -1]));
        let cited_as_a_key: Vec<_> = [json!((2..13).collect::<Vec<_>>()), json!(long)]
            .into_iter()
            .chain(maps)
            .collect();
        for (case, list) in [
            ("value", json!([vec![1; 11], long])),
            ("repeated list", json!([vec![1; 11], [2], long])),
            ("key", Value::Array(cited_as_a_key)),
        ] {
            assert_eq!(unfold(&list).cut, Some(Unreadable::TooLarge), "{case}");
        }
    }

    #[test]
    fn the_limit_is_one_for_all_the_lists_of_a_page() {
        let list = json!([[1, 1, 1, 1, 1, 1], "x".repeat(1024 * 1024)]);
        let mut unfolder = Unfolder::new(&[]);
        let cuts: Vec<_> = (0..2)
            .map(|_| unfolder.unfold(list.clone()).unwrap().cut)
            .collect();
        assert_eq!(cuts, [None, Some(Unreadable::TooLarge)]);
    }

    #[test]
    fn a_payload_without_repetition_never_passes_the_limit() {
        for list in [
            json!([[1, 2, 3], 1, 2, 3]),
            json!([{"a": 1, "b": 2}, "", {"c": 3}, ["Ref", 4], [5, 6], 1, null]),
            json!([
                ["Map", 1, 2, 3, 4],
                "a",
                1,
                "b",
                ["Set", 5],
                ["Date", "2026"]
            ]),
            json!([[-7, 9, 1, 1, 2, 2], "a", ["null", "a", 3], "é"]),
            json!([["Map", 1, 2, 3, 4], "k".repeat(100), "x", {"id": 5}, "a", 7]),
            json!([{"error": 1}, {"data": 2}, r#"{"a":[1,2,3]}"#]),
        ] {
            let mut just_enough = Unfolder {
                bytes_left: list.to_string().len(),
                texts_with_json: TEXTS_WITH_JSON,
            };
            let unfolded = just_enough.unfold(list.clone()).unwrap();
            assert!(!unfolded.content.is_null(), "{list}");
            assert_eq!(unfolded.cut, None, "{list}");
        }
    }

    #[test]
    fn a_list_in_which_the_positions_cite_every_value_is_known() {
        for list in [
            r#"[{"email":1,"password":2},"ana@loja.exemplo","inventada-1"]"#,
            r#"[{"em":1,"n":2},["Date","1970-01-01T00:00:00.000Z"],["BigInt","1"]]"#,
            r#"[{"s":1,"m":4},["Set",2,3],"a","b",["Map",5,6],"k",{"v":7},"x"]"#,
            r#"[{"nome":1,"eu":0},"a"]"#,
            r#"[{"l":1},[-2,-2,2],"x"]"#,
            r#"[{"l":1},[-7,91,90,2],"x"]"#,
            r#"[{"x":1,"y":1,"z":3},{"a":2},1,[1]]"#,
            r#"[{"a":-1,"b":-3,"c":-6,"d":-4,"e":1},null]"#,
            r#"[["null","a",1],"b"]"#,
            r#"[{"c":1},["Conta",2],{"cpf":3},"529.982.247-25"]"#,
            r#"[{"b":1},["Uint8Array",2],["ArrayBuffer","AQID"]]"#,
            r#"[[1,2,3],1,2,"a"]"#,
            r#"[{"password":-1}]"#,
            r#"[{"resumo":1},"Pedido da Ana \ud83d"]"#,
        ] {
            assert!(is_a_list_of_positions(list), "{list}");
        }
    }

    #[test]
    fn a_common_list_and_one_that_cites_nothing_have_no_positions() {
        for text in [
            r#"[{"email":"ana@loja.exemplo"}]"#,
            r#"["ana@loja.exemplo","bia@loja.exemplo"]"#,
            r#"["ana@loja.exemplo"]"#,
            r#"[{"id":7,"total":3}]"#,
            r#"[{"id":1},{"id":2}]"#,
            r#"[{"id":1},"a","b"]"#,
            r#"[{"id":1.5},"a"]"#,
            r#"[{"id":-8},"a"]"#,
            r#"[{"id":[1]},"a"]"#,
            r#"[[["a"]],"a"]"#,
            "[1,2,3]",
            "[{}]",
            "[[]]",
            "[null]",
            "[]",
            "-1",
            r#"{"email":1}"#,
            r#"[{"email":1},"a""#,
            r#"[{"email":1},"a \ud83d""#,
            r#"{"email":"a \ud83d"}"#,
        ] {
            assert!(!is_a_list_of_positions(text), "{text}");
        }
    }
}
