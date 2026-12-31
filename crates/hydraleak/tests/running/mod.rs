use std::fs;
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::process;
use std::time::{Duration, Instant};

use assert_cmd::cargo_bin_cmd;
use serde_json::Value;

const MOST_TIME: Duration = Duration::from_secs(60);

pub struct Answer {
    pub code: Option<i32>,
    pub results: String,
    pub messages: String,
}

pub struct Folder(PathBuf);

impl Deref for Folder {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.0
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

pub fn folder_of(test: &str) -> Folder {
    let of_this_run = format!("{test}-{}", process::id());
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(of_this_run);
    fs::create_dir_all(&folder).unwrap();
    Folder(folder)
}

pub fn folder_with(test: &str, pages: &[(&str, &[u8])]) -> Folder {
    let folder = folder_of(test);
    for (name, page) in pages {
        fs::write(folder.join(name), page).unwrap();
    }
    folder
}

pub fn run(folder: &Path, arguments: &[&str], input: &[u8]) -> Answer {
    let start = Instant::now();
    let output = cargo_bin_cmd!("hydraleak")
        .current_dir(folder)
        .args(arguments)
        .write_stdin(input)
        .timeout(MOST_TIME)
        .output()
        .unwrap();
    assert!(
        start.elapsed() < MOST_TIME,
        "o programa passou do limite de tempo do teste, de {MOST_TIME:?}"
    );
    Answer {
        code: output.status.code(),
        results: String::from_utf8(output.stdout).unwrap(),
        messages: String::from_utf8(output.stderr).unwrap(),
    }
}

pub fn read_json_lines(results: &str) -> Vec<Value> {
    results
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}
