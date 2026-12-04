// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader of the explanations of decisions: one on each line, each a decision or none, a test or none, and a reason.

use std::collections::BTreeSet;

use serde_json::{Map, Value};

use super::read::Change;
use crate::Unread;
use crate::answers::lines;
use crate::explained::repeated;

/// What a person says of something that the records select beyond the oracle.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Explanation {
    /// The decision that it explains, by its change, or none, for every decision.
    pub change: Option<Change>,
    /// The path of the test that it explains, or none, for the decision as a whole.
    pub test: Option<String>,
    /// Why the records select more there, as a sentence.
    pub reason: String,
}

/// The fields that an explanation holds, and no other.
const FIELDS: [&str; 4] = ["base", "commit", "test", "reason"];

/// Returns the text at `key` of `fields` when it is there, which is never empty, or a refusal at `line`.
fn optional(fields: &Map<String, Value>, key: &str, line: usize) -> Result<Option<String>, Unread> {
    match fields.get(key) {
        None => Ok(None),
        Some(Value::String(text)) if !text.is_empty() => Ok(Some(text.clone())),
        Some(_) => Err(Unread::at(
            line,
            format!("`{key}` is not a text that is not empty."),
        )),
    }
}

/// Returns the explanation that the line at `line`, `written`, holds.
fn explanation(written: &str, line: usize) -> Result<Explanation, Unread> {
    let fields = match serde_json::from_str(written) {
        Ok(Value::Object(fields)) => fields,
        Ok(_) => return Err(Unread::at(line, "The line is not a JSON object.")),
        Err(said) => return Err(Unread::at(line, format!("The line is not JSON: {said}."))),
    };
    if let Some(twice) = repeated(written) {
        return Err(Unread::at(
            line,
            format!(
                "The line gives the field `{twice}` twice, and the reader takes neither value."
            ),
        ));
    }
    if let Some(unknown) = fields.keys().find(|key| !FIELDS.contains(&key.as_str())) {
        return Err(Unread::at(
            line,
            format!(
                "The line holds the field `{unknown}`, which no explanation of a decision has: an explanation widens what passes, so a field that the reader does not know is refused."
            ),
        ));
    }
    let change = match (
        optional(&fields, "base", line)?,
        optional(&fields, "commit", line)?,
    ) {
        (Some(base), Some(commit)) => Some(Change { base, commit }),
        (None, None) => None,
        (Some(_), None) | (None, Some(_)) => {
            return Err(Unread::at(
                line,
                "The line names a base without a commit, or a commit without a base: a decision is named by both.",
            ));
        }
    };
    let test = optional(&fields, "test", line)?;
    if let Some(path) = &test
        && path.split('/').any(|part| matches!(part, "" | "." | ".."))
    {
        return Err(Unread::at(
            line,
            format!("`test` is `{path}`, which names no file: a part of it is empty, `.` or `..`."),
        ));
    }
    if change.is_none() && test.is_none() {
        return Err(Unread::at(
            line,
            "The line names neither a decision nor a test, and so explains nothing.",
        ));
    }
    let reason = optional(&fields, "reason", line)?.ok_or(Unread::at(
        line,
        "`reason` is not a text that is not empty.",
    ))?;
    Ok(Explanation {
        change,
        test,
        reason,
    })
}

/// Reads `text`, a file of explanations of decisions, one JSON object on each line that holds something.
///
/// Each names a `reason`, and a decision by its `base` and its `commit`,
/// or a `test` by its path, or both, and no other field: a test at a
/// decision, a test at every decision, or a decision as a whole.
///
/// # Errors
///
/// An [`Unread`] at the first line that is not an explanation, that gives a
/// field twice, that holds a field that the reader does not know, that
/// names a base without a commit or a commit without a base, whose test
/// names no file, that names neither a decision nor a test, or that
/// explains what a line above already explains.
pub fn read(text: &str) -> Result<Vec<Explanation>, Unread> {
    let mut seen = BTreeSet::new();
    let mut explained = Vec::new();
    for (number, line) in lines(text) {
        let given = explanation(line, number)?;
        if !seen.insert((given.change.clone(), given.test.clone())) {
            return Err(Unread::at(
                number,
                "The line explains what a line above already explains.",
            ));
        }
        explained.push(given);
    }
    Ok(explained)
}
