use std::collections::HashMap;
use std::hash::{BuildHasher, RandomState};
use std::io::{self, Write};

use hydraleak::extraction::HIDDEN_NAME;

use crate::source::PlaceInAFile;

const MOST_BYTES_KEPT: usize = 32 * 1024 * 1024;
const BYTES_AROUND_A_LINE: usize = 128;

#[derive(Default)]
pub struct JoinedLines {
    lines: Vec<JoinedLine>,
    positions: HashMap<u64, usize>,
    keys: RandomState,
    bytes: usize,
}

struct JoinedLine {
    text: String,
    places: usize,
    responses: usize,
    last_entry: usize,
}

pub struct FoundInAResponse<'f> {
    pub rule: &'f str,
    pub framework: &'f str,
    pub path: &'f str,
    pub response: &'f PlaceInAFile,
}

impl JoinedLines {
    pub fn add(&mut self, found: &FoundInAResponse, write: impl FnOnce() -> String) {
        let entry = found.response.entry;
        let mark = self.keys.hash_one((
            found.rule,
            found.framework,
            found.response.request(),
            without_positions(found.path),
        ));
        if let Some(position) = self.positions.get(&mark) {
            let line = &mut self.lines[*position];
            line.places += 1;
            line.responses += usize::from(line.last_entry != entry);
            line.last_entry = entry;
            return;
        }
        let text = write();
        self.bytes += text.len() + BYTES_AROUND_A_LINE;
        self.positions.insert(mark, self.lines.len());
        self.lines.push(JoinedLine {
            text,
            places: 1,
            responses: 1,
            last_entry: entry,
        });
    }

    pub fn are_too_many(&self) -> bool {
        self.bytes > MOST_BYTES_KEPT
    }

    pub fn write_to(&mut self, results: &mut impl Write) -> io::Result<()> {
        self.positions.clear();
        self.bytes = 0;
        for line in self.lines.drain(..) {
            let count = match (line.places, line.responses) {
                (1, _) => String::new(),
                (places, 1) => format!(" ({places} lugares)"),
                (places, responses) => format!(" ({places} lugares, em {responses} respostas)"),
            };
            writeln!(results, "{}{count}", line.text)?;
        }
        Ok(())
    }
}

fn without_positions(path: &str) -> String {
    let mut kept = String::with_capacity(path.len());
    let mut rest = path;
    while let Some(start) = rest.find('[') {
        let (before, step) = rest.split_at(start);
        kept.push_str(before);
        let end = find_the_end_of_a_step(step);
        let (step, after) = step.split_at(end);
        kept.push_str(if is_a_position(step) { "[]" } else { step });
        rest = after;
    }
    kept.push_str(rest);
    kept
}

fn find_the_end_of_a_step(step: &str) -> usize {
    if !step.starts_with("[\"") {
        return step.find(']').map_or(step.len(), |end| end + 1);
    }
    let mut is_escaped = false;
    for (position, letter) in step.char_indices().skip(2) {
        match letter {
            '"' if !is_escaped => return (position + 2).min(step.len()),
            '\\' => is_escaped = !is_escaped,
            _ => is_escaped = false,
        }
    }
    step.len()
}

fn is_a_position(step: &str) -> bool {
    let inside = step.trim_start_matches('[').trim_end_matches(']');
    let number = inside
        .strip_prefix('"')
        .and_then(|name| name.strip_suffix('"'))
        .map_or(Some(inside), |name| name.strip_prefix(HIDDEN_NAME));
    number.is_some_and(|number| {
        !number.is_empty() && number.bytes().all(|sign| sign.is_ascii_digit())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_position_in_a_list_and_of_a_hidden_name_are_left_out() {
        for (path, kept) in [
            ("data[0].document", "data[].document"),
            ("[12][3].a", "[][].a"),
            ("clientes[\"…3\"].password", "clientes[].password"),
            ("a.b", "a.b"),
            ("", ""),
            ("[\"0\"].a[1]", "[\"0\"].a[]"),
            ("[\"a[1]\"].b[2]", "[\"a[1]\"].b[]"),
            ("[\"a\\\"][1]\"].b", "[\"a\\\"][1]\"].b"),
            ("[\"a\\\\\"][1].b", "[\"a\\\\\"][].b"),
            ("[\"\\u{2026}3\"].b", "[\"\\u{2026}3\"].b"),
            ("[\"…\"].b", "[\"…\"].b"),
        ] {
            assert_eq!(without_positions(path), kept, "{path}");
        }
    }
    #[test]
    fn above_32_mebibytes_the_lines_are_too_many_until_they_are_written() {
        let mut joined = JoinedLines::default();
        let response = PlaceInAFile::default();
        let paths: Vec<_> = (0..40).map(|number| format!("a{number}.b")).collect();
        for (path, kept) in paths.iter().zip(1..) {
            let found = FoundInAResponse {
                rule: "password",
                framework: "JSON",
                path,
                response: &response,
            };
            joined.add(&found, || "a".repeat(1024 * 1024));
            assert_eq!(joined.are_too_many(), kept >= 32, "{kept}");
        }
        let mut results = Vec::new();
        joined.write_to(&mut results).unwrap();
        assert_eq!(results.len(), 40 * (1024 * 1024 + 1));
        assert!(!joined.are_too_many());
        joined.write_to(&mut results).unwrap();
        assert_eq!(results.len(), 40 * (1024 * 1024 + 1));
    }
}
