// SPDX-License-Identifier: MIT OR Apache-2.0
//! How the words of the leaf `check` become its arguments: the folder that they name, the reading that `--compat` chooses, and the file that `--config` names.

use ::run::Asked;
use serde_json::{Map, Value};

use crate::line::echo;

/// The option by which a line names the file of contracts.
pub(crate) const CONFIG: &str = "--config";

/// The switch by which a line chooses the compatible reading.
pub(crate) const COMPAT: &str = "--compat";

/// Returns the folder that `words` name, all of them joined by a space, or none where they are none.
fn folder(words: &[String]) -> Option<String> {
    (!words.is_empty()).then(|| words.join(" "))
}

/// Returns the arguments that `words` give: the folder, carried as an output carries a caller's text, where they name one.
pub(crate) fn resolve(words: &[String]) -> Map<String, Value> {
    let mut args = Map::new();
    if let Some(folder) = folder(words) {
        args.insert("folder".to_owned(), Value::from(echo(&folder)));
    }
    args
}

/// Returns the folder that `words` ask of, whole: the current folder where they name none.
pub(crate) fn asked(words: &[String]) -> Asked {
    folder(words).map_or_else(Asked::here, Asked::at)
}

/// Returns whether `options` choose the compatible reading with `--compat`.
pub(crate) fn compatible(options: &[(String, String)]) -> bool {
    options.iter().any(|(name, _)| name == COMPAT)
}

/// Returns the file that `options` name with `--config`, whole, or none.
pub(crate) fn file(options: &[(String, String)]) -> Option<&str> {
    options
        .iter()
        .find(|(name, _)| name == CONFIG)
        .map(|(_, value)| value.as_str())
}
