use serde_json::Value;

use crate::extraction::Unreadable;

pub(crate) const LARGEST_PAYLOADS_OF_A_FRAMEWORK: usize = 10 * 1024 * 1024;

pub struct JsonReader {
    bytes_left: usize,
}

impl JsonReader {
    pub fn new() -> Self {
        Self {
            bytes_left: LARGEST_PAYLOADS_OF_A_FRAMEWORK,
        }
    }

    pub fn read(&mut self, text: &str) -> Result<Value, Unreadable> {
        self.bytes_left = self
            .bytes_left
            .checked_sub(text.len())
            .ok_or(Unreadable::TooLarge)?;
        serde_json::from_str(text).map_err(|error| {
            if error.is_eof() {
                Unreadable::CutShort
            } else {
                Unreadable::InvalidJson
            }
        })
    }
}
