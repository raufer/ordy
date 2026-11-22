// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader of JSON: one value, or every value of a stream, and the one clause for a text that is not JSON.

use serde_json::Value;

/// Returns why a text is not JSON, as the clause that every reader gives.
fn unread(error: &serde_json::Error) -> String {
    format!("it is not JSON ({error})")
}

/// Returns the one JSON value that `text` holds.
///
/// # Errors
///
/// Returns why, as the clause `it is not JSON (…)`, when `text` is not one
/// JSON value.
pub fn read(text: &str) -> Result<Value, String> {
    serde_json::from_str(text).map_err(|error| unread(&error))
}

/// Returns every JSON value of `text`, one after another, with or without
/// white space between them.
///
/// # Errors
///
/// Returns why, as the clause `it is not JSON (…)`, when a part of `text` is
/// not JSON.
pub fn values(text: &str) -> Result<Vec<Value>, String> {
    serde_json::Deserializer::from_str(text)
        .into_iter::<Value>()
        .collect::<Result<Vec<Value>, _>>()
        .map_err(|error| unread(&error))
}

#[cfg(test)]
mod tests {
    use super::{read, values};
    use serde_json::json;

    /// A text that holds one JSON value is read as that value, and any other text is refused with the one clause.
    ///
    /// Scenario: `read` is given an object with one key, then the empty text, then `not json`, then two values one after the other.
    ///
    /// Expected behavior:
    /// - the object is read as it is written;
    /// - the empty text is refused as `it is not JSON (EOF while parsing a value at line 1 column 0)`;
    /// - `not json` is refused as `it is not JSON (expected ident at line 1 column 2)`;
    /// - two values are refused as `it is not JSON (trailing characters at line 1 column 4)`.
    #[test]
    fn one_value_is_read_and_any_other_text_is_refused_with_the_one_clause() {
        assert_eq!(read(r#"{"a":1}"#), Ok(json!({ "a": 1 })));
        assert_eq!(
            read(""),
            Err("it is not JSON (EOF while parsing a value at line 1 column 0)".to_owned())
        );
        assert_eq!(
            read("not json"),
            Err("it is not JSON (expected ident at line 1 column 2)".to_owned())
        );
        assert_eq!(
            read("[] []"),
            Err("it is not JSON (trailing characters at line 1 column 4)".to_owned())
        );
    }

    /// Every value of a stream is read in its order, and a part that is not JSON is refused with the one clause.
    ///
    /// Scenario: `values` is given two lists with no space between them and an object after a line feed, then a list followed by a word.
    ///
    /// Expected behavior:
    /// - the three values are read in their order;
    /// - the list and the word are refused as `it is not JSON (expected value at line 1 column 4)`.
    #[test]
    fn every_value_of_a_stream_is_read_and_a_part_that_is_not_json_is_refused() {
        assert_eq!(
            values("[1][2]\n{\"a\":3}"),
            Ok(vec![json!([1]), json!([2]), json!({ "a": 3 })])
        );
        assert_eq!(
            values("[] x"),
            Err("it is not JSON (expected value at line 1 column 4)".to_owned())
        );
    }
}
