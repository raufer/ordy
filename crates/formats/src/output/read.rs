// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader of a line: it ignores a field that it does not know, and refuses a version that it does not know.

use std::fmt;

use serde_json::{Map, Value};

use crate::{Code, FORMAT_VERSION, NextAction, Outcome, Output, Refusal};

/// Why a line was not read as an output.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReadError {
    /// The line is not JSON, as the parser's own words say.
    NotJson(String),
    /// The line is JSON and not an object.
    NotAnObject,
    /// The line's `format_version` is not the one this reader reads; it holds what the line gave, as JSON, or `nothing`.
    UnknownVersion(String),
    /// A field is missing, or is not of the type that the format gives it.
    Field {
        /// The field, by its path in the line.
        field: &'static str,
        /// What the reader expected there, in plain words.
        expected: &'static str,
    },
}

impl fmt::Display for ReadError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotJson(said) => write!(
                formatter,
                "The line is not JSON: {said}. Give the reader one line that `importa` printed."
            ),
            Self::NotAnObject => write!(
                formatter,
                "The line is JSON and not an object. Give the reader one line that `importa` printed."
            ),
            Self::UnknownVersion(found) => write!(
                formatter,
                "The line states `format_version` {found}, and this reader reads version {FORMAT_VERSION}. Read the line with a reader of its own version."
            ),
            Self::Field { field, expected } => write!(
                formatter,
                "The line's `{field}` is not {expected}. Give the reader a line of version {FORMAT_VERSION}, as `importa` printed it."
            ),
        }
    }
}

impl std::error::Error for ReadError {}

/// Returns the refusal of the field at `field`, where the reader expected `expected`.
const fn refuse(field: &'static str, expected: &'static str) -> ReadError {
    ReadError::Field { field, expected }
}

/// Returns the text at `key` of `fields`, which is never empty.
fn text(fields: &Map<String, Value>, key: &str, field: &'static str) -> Result<String, ReadError> {
    match fields.get(key) {
        Some(Value::String(text)) if !text.is_empty() => Ok(text.clone()),
        Some(_) | None => Err(refuse(field, "a text that is not empty")),
    }
}

/// Returns the object at `key` of `fields`.
fn object(
    fields: &Map<String, Value>,
    key: &str,
    field: &'static str,
) -> Result<Map<String, Value>, ReadError> {
    match fields.get(key) {
        Some(Value::Object(object)) => Ok(object.clone()),
        Some(_) | None => Err(refuse(field, "an object")),
    }
}

/// Returns the next actions of `fields`, each from an object.
fn next_actions(fields: &Map<String, Value>) -> Result<Vec<NextAction>, ReadError> {
    let Some(Value::Array(items)) = fields.get("next_actions") else {
        return Err(refuse("next_actions", "a list"));
    };
    items
        .iter()
        .map(|item| {
            let Value::Object(next) = item else {
                return Err(refuse("next_actions", "a list of objects"));
            };
            Ok(NextAction::new(
                text(next, "command", "next_actions.command")?,
                text(next, "description", "next_actions.description")?,
            ))
        })
        .collect()
}

/// Returns the refusal that `fields` carry in `error` and `fix`.
fn refusal(fields: &Map<String, Value>) -> Result<Refusal, ReadError> {
    let error = object(fields, "error", "error")?;
    let code = text(&error, "code", "error.code")?;
    let code = Code::named(&code).ok_or(refuse("error.code", "one of the six codes"))?;
    Ok(Refusal::read(
        code,
        text(&error, "reason", "error.reason")?,
        text(&error, "message", "error.message")?,
        object(&error, "details", "error.details")?,
        text(fields, "fix", "fix")?,
    ))
}

impl Output {
    /// Reads `line`, one line that a command printed, with or without its line feed.
    ///
    /// The reader does a reader's two duties: it ignores every field that it
    /// does not know, and it refuses a line whose `format_version` is not
    /// [`FORMAT_VERSION`] before it reads anything else. A reason that this
    /// version does not know is kept by its name.
    ///
    /// # Errors
    ///
    /// A [`ReadError`] that says what the line is and what to give instead.
    pub fn read(line: &str) -> Result<Self, ReadError> {
        let value: Value =
            serde_json::from_str(line).map_err(|said| ReadError::NotJson(said.to_string()))?;
        let Value::Object(fields) = value else {
            return Err(ReadError::NotAnObject);
        };
        let version = fields.get("format_version");
        if version.and_then(Value::as_u64) != Some(u64::from(FORMAT_VERSION)) {
            let found = version.map_or_else(|| "nothing".to_owned(), Value::to_string);
            return Err(ReadError::UnknownVersion(found));
        }
        let command = text(&fields, "command", "command")?;
        let outcome = match fields.get("ok") {
            Some(Value::Bool(true)) => Outcome::Result {
                args: object(&fields, "args", "args")?,
                result: fields
                    .get("result")
                    .cloned()
                    .ok_or(refuse("result", "present when `ok` is `true`"))?,
            },
            Some(Value::Bool(false)) => Outcome::Refusal {
                args: match fields.get("args") {
                    None => None,
                    Some(_) => Some(object(&fields, "args", "args")?),
                },
                refusal: refusal(&fields)?,
            },
            Some(_) | None => return Err(refuse("ok", "`true` or `false`")),
        };
        Ok(Self::new(command, outcome, next_actions(&fields)?))
    }
}
