// SPDX-License-Identifier: MIT OR Apache-2.0
//! How the words of the leaf `check` become its arguments: the folder that they name, the reading that `--compat` chooses, the revisions that `--base` and `--at` name, the file that `--config` names, and `--exit-zero`.

use ::run::Asked;
use formats::Refusal;
use serde_json::{Map, Value};

use crate::line::echo;

/// The option by which a line names the file of contracts.
pub(crate) const CONFIG: &str = "--config";

/// The switch by which a line chooses the compatible reading.
pub(crate) const COMPAT: &str = "--compat";

/// The option that names the revision whose merge bases with the head are the base.
pub(crate) const BASE: &str = "--base";

/// The option that names the revision whose files are the head.
pub(crate) const AT: &str = "--at";

/// The switch by which a result exits `0` whatever it holds.
pub(crate) const EXIT_ZERO: &str = "--exit-zero";

/// The why of an option that the reading chosen does not take.
const READING: &str = "reading";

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

/// Returns the value that `options` give `option`, whole, or none.
pub(crate) fn valued<'o>(options: &'o [(String, String)], option: &str) -> Option<&'o str> {
    options
        .iter()
        .find(|(name, _)| name == option)
        .map(|(_, value)| value.as_str())
}

/// Returns the change that `words` and `options` ask of: the folder that the words name, whole, or the current folder where they name none; at the revision that `--at` names, whole, where it is given.
pub(crate) fn asked(words: &[String], options: &[(String, String)]) -> Asked {
    let asked = folder(words).map_or_else(Asked::here, Asked::at);
    match valued(options, AT) {
        Some(revision) => asked.at_revision(revision),
        None => asked,
    }
}

/// Returns whether `words` name no folder, so that the check is of the current one.
pub(crate) const fn here(words: &[String]) -> bool {
    words.is_empty()
}

/// Returns whether `options` choose the compatible reading with `--compat`.
pub(crate) fn compatible(options: &[(String, String)]) -> bool {
    options.iter().any(|(name, _)| name == COMPAT)
}

/// Returns the file that `options` name with `--config`, whole, or none.
pub(crate) fn file(options: &[(String, String)]) -> Option<&str> {
    valued(options, CONFIG)
}

/// Returns the revision that `options` name with `--base`, whole, or none.
pub(crate) fn base(options: &[(String, String)]) -> Option<&str> {
    valued(options, BASE)
}

/// Returns the refusal of the first of `options`, in their order, that the reading chosen does not take: `--base` or `--at` with `--compat`, and `--config` without it, each `invalid_option_use` with the why `reading`; none where each is taken.
pub(crate) fn misread(options: &[(String, String)]) -> Option<Refusal> {
    let compat = compatible(options);
    options
        .iter()
        .map(|(name, _)| name.as_str())
        .find(|name| {
            if compat {
                *name == BASE || *name == AT
            } else {
                *name == CONFIG
            }
        })
        .map(|name| Refusal::invalid_option_use(name, READING))
}
