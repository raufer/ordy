// SPDX-License-Identifier: MIT OR Apache-2.0
//! How the words of `describe` become its arguments.

use serde_json::{Map, Value};

use crate::line::echo;

/// Returns the arguments that `words` give: `name`, the words joined by one space and carried as an output carries a caller's text, or nothing when there is no word.
pub(crate) fn resolve(words: &[String]) -> Map<String, Value> {
    let mut args = Map::new();
    if !words.is_empty() {
        args.insert("name".to_owned(), Value::from(echo(&words.join(" "))));
    }
    args
}
