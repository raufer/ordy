// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader of the explanations: one on each line, each a rule, a fingerprint or none, a commit or none, and a reason.

use std::collections::BTreeSet;

use serde_json::{Map, Value};

use super::fields::repeated;
use crate::Unread;
use crate::answers::lines;
use crate::records::{Roots, module};

/// What a person says of something that the engine says beyond the oracle.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Explanation {
    /// The id of the rule that it explains.
    pub rule: String,
    /// The fingerprint of the breach that it explains, or none, for the rule as a whole.
    pub fingerprint: Option<Vec<String>>,
    /// The commit that it explains, or none, for every commit.
    pub commit: Option<String>,
    /// Why the engine's answer differs there, as a sentence.
    pub reason: String,
}

/// The fields that an explanation holds, and no other.
const FIELDS: [&str; 4] = ["rule", "fingerprint", "commit", "reason"];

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

/// Returns the fingerprint that `fields` give, each name read as the module that it names under `roots`, or none where they give none.
fn fingerprint(
    fields: &Map<String, Value>,
    roots: &Roots,
    line: usize,
) -> Result<Option<Vec<String>>, Unread> {
    let names = match fields.get("fingerprint") {
        None => return Ok(None),
        Some(Value::Array(names)) => names,
        Some(_) => return Err(Unread::at(line, "`fingerprint` is not a list of texts.")),
    };
    let read = |name: &Value| {
        let name = name.as_str().filter(|name| !name.is_empty());
        let name = name.ok_or(Unread::at(line, "`fingerprint` is not a list of texts."))?;
        module(name, roots).map_err(|why| {
            Unread::at(
                line,
                format!("`fingerprint` names `{name}`, which is not read as a module: {why}."),
            )
        })
    };
    names.iter().map(read).collect::<Result<_, _>>().map(Some)
}

/// Returns the explanation that the line at `line`, `text`, holds, each name of its fingerprint read under `roots`.
fn explanation(text: &str, roots: &Roots, line: usize) -> Result<Explanation, Unread> {
    let fields = match serde_json::from_str(text) {
        Ok(Value::Object(fields)) => fields,
        Ok(_) => return Err(Unread::at(line, "The line is not a JSON object.")),
        Err(said) => return Err(Unread::at(line, format!("The line is not JSON: {said}."))),
    };
    if let Some(twice) = repeated(text) {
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
                "The line holds the field `{unknown}`, which no explanation has: an explanation widens what passes, so a field that the reader does not know is refused."
            ),
        ));
    }
    let fingerprint = fingerprint(&fields, roots, line)?;
    let commit = optional(&fields, "commit", line)?;
    let rule = match (optional(&fields, "rule", line)?, &commit) {
        (Some(rule), _) => rule,
        (None, Some(_)) => {
            return Err(Unread::at(
                line,
                "The line names a commit and no rule: a commit that the records do not answer is a difference, and no explanation covers it.",
            ));
        }
        (None, None) => {
            return Err(Unread::at(line, "`rule` is not a text that is not empty."));
        }
    };
    let reason = optional(&fields, "reason", line)?.ok_or(Unread::at(
        line,
        "`reason` is not a text that is not empty.",
    ))?;
    Ok(Explanation {
        rule,
        fingerprint,
        commit,
        reason,
    })
}

/// Reads `text`, a file of explanations, one JSON object on each line that holds something.
///
/// Each names a `rule` and a `reason`, and may name a `fingerprint`, for
/// one breach of the rule, and a `commit`, for one commit alone, and no
/// other field. Each name of a fingerprint is read as the module that it
/// names under `roots`, the codebase's roots, as the records' are
/// ([`module`]).
///
/// # Errors
///
/// An [`Unread`] at the first line that is not an explanation, that gives a
/// field twice, that holds a field that the reader does not know, that names
/// in its fingerprint what is not read as one module, that names a
/// commit and no rule, since a commit that the records do not answer is a
/// difference that no explanation covers, or that explains what a line
/// above already explains.
pub fn read(text: &str, roots: &Roots) -> Result<Vec<Explanation>, Unread> {
    let mut seen = BTreeSet::new();
    let mut explained = Vec::new();
    for (number, line) in lines(text) {
        let given = explanation(line, roots, number)?;
        let key = (
            given.rule.clone(),
            given.fingerprint.clone(),
            given.commit.clone(),
        );
        if !seen.insert(key) {
            return Err(Unread::at(
                number,
                "The line explains what a line above already explains.",
            ));
        }
        explained.push(given);
    }
    Ok(explained)
}
