// SPDX-License-Identifier: MIT OR Apache-2.0
//! How the words of `profile` become its arguments, and the graph that it asks of.

use ::run::Asked;
use serde_json::{Map, Value};

use crate::line::echo;

/// Returns the folder that `words` name, the words joined by one space, or nothing when there is no word.
fn folder(words: &[String]) -> Option<String> {
    (!words.is_empty()).then(|| words.join(" "))
}

/// Returns the arguments that `words` give: `folder`, carried as an output carries a caller's text, or nothing when there is no word.
pub(crate) fn resolve(words: &[String]) -> Map<String, Value> {
    let mut args = Map::new();
    if let Some(folder) = folder(words) {
        args.insert("folder".to_owned(), Value::from(echo(&folder)));
    }
    args
}

/// Returns the graph that `words` ask of: the one of the folder that they name, whole, or of the current folder when there is no word.
pub(crate) fn asked(words: &[String]) -> Asked {
    folder(words).map_or_else(Asked::here, Asked::at)
}
