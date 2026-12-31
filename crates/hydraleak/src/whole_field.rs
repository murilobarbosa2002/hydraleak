use std::fmt;

use serde::de::{DeserializeSeed, Deserializer, Error, IgnoredAny, MapAccess, SeqAccess, Visitor};

pub fn has_a_whole_field(broken_json: &str) -> bool {
    let mut whole_fields = 0;
    let mut json = serde_json::Deserializer::from_str(broken_json);
    Walk(&mut whole_fields).deserialize(&mut json).ok();
    whole_fields > 0
}

pub fn ends_in_the_middle(broken_json: &str) -> bool {
    let mut json = serde_json::Deserializer::from_str(broken_json);
    let of_the_values = Walk(&mut 0).deserialize(&mut json);
    let of_the_signs = serde_json::from_str::<IgnoredAny>(broken_json);
    [of_the_values.err(), of_the_signs.err()]
        .into_iter()
        .flatten()
        .any(|error| error.is_eof())
}

struct Walk<'w>(&'w mut usize);

impl<'de> DeserializeSeed<'de> for Walk<'_> {
    type Value = ();

    fn deserialize<D: Deserializer<'de>>(self, json: D) -> Result<(), D::Error> {
        json.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for Walk<'_> {
    type Value = ();

    fn expecting(&self, into: &mut fmt::Formatter) -> fmt::Result {
        into.write_str("um valor")
    }

    fn visit_map<M: MapAccess<'de>>(self, mut fields: M) -> Result<(), M::Error> {
        while fields.next_key::<IgnoredAny>()?.is_some() {
            fields.next_value_seed(Walk(self.0))?;
            *self.0 += 1;
        }
        Ok(())
    }

    fn visit_seq<S: SeqAccess<'de>>(self, mut items: S) -> Result<(), S::Error> {
        while items.next_element_seed(Walk(self.0))?.is_some() {}
        Ok(())
    }

    fn visit_str<E: Error>(self, _: &str) -> Result<(), E> {
        Ok(())
    }

    fn visit_bool<E: Error>(self, _: bool) -> Result<(), E> {
        Ok(())
    }

    fn visit_i64<E: Error>(self, _: i64) -> Result<(), E> {
        Ok(())
    }

    fn visit_u64<E: Error>(self, _: u64) -> Result<(), E> {
        Ok(())
    }

    fn visit_f64<E: Error>(self, _: f64) -> Result<(), E> {
        Ok(())
    }

    fn visit_unit<E: Error>(self) -> Result<(), E> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_field_counts_once_its_value_is_whole_at_any_level() {
        for text in [
            r#"{"a":1 x"#,
            r#"{"a":1}} x"#,
            r#"{"a":null,"#,
            r#"{"a":-1.5,}"#,
            r#"{"a":true x"#,
            r#"[1,"b",{"a":"c" x"#,
            r#"{"a":[],x"#,
            r#"{"a":[{"b":{"c":1 x"#,
        ] {
            assert!(has_a_whole_field(text), "{text}");
        }
        for text in [
            "",
            "[]",
            "{} x",
            "[1,2} x",
            r#"["a"] x"#,
            "{a:1}",
            r#"{"a" 1}"#,
            r#"{"a":"\x"}"#,
            r#"{"a":{"b":[x"#,
            "[2026-12-30 10:00] a:1",
            r"{\rtf1 oi}",
        ] {
            assert!(!has_a_whole_field(text), "{text}");
        }
    }

    #[test]
    fn a_hostile_text_is_walked_in_time() {
        let nested = r#"{"a":"#.repeat(1024 * 1024);
        assert!(!has_a_whole_field(&nested));
        let wide = format!("[{}x", "[],".repeat(1024 * 1024));
        assert!(!has_a_whole_field(&wide));
    }

    #[test]
    fn a_json_that_ends_inside_a_value_or_a_number_ends_in_the_middle() {
        for (json, is_cut) in [
            (r#"{"a":"b"#, true),
            (r#"{"a":12."#, true),
            ("[1,-", true),
            (r#"{"a":"\ud83d","b":"#, true),
            (r#"{"a":1}"#, false),
            (r#"{"a":x"#, false),
        ] {
            assert_eq!(ends_in_the_middle(json), is_cut, "{json}");
        }
    }
}
