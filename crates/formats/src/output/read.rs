// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader of a line: it ignores a field that it does not know, and refuses a version that it does not know and a line deeper than the format goes.

use std::fmt;

use serde_json::{Map, Value};

use crate::{Code, DEPTH, FORMAT_VERSION, NextAction, Outcome, Output, Refusal};

/// Why a line was not read as an output.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReadError {
    /// The line is not JSON, as the parser's own words say.
    NotJson(String),
    /// The line is JSON and not an object.
    NotAnObject,
    /// The line nests objects and lists deeper than [`DEPTH`] levels; its version was not read, and may be a later one.
    TooDeep,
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
            Self::TooDeep => write!(
                formatter,
                "The line nests objects and lists deeper than {DEPTH} levels, and no line of version {FORMAT_VERSION} does. Give the reader one line that `importa` printed; a line of a later version needs a reader of that version."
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

/// Returns how deep `line`, read as JSON text, nests objects and lists: the most braces and brackets that stand open at once outside a string.
fn levels(line: &str) -> usize {
    let (mut open, mut deepest) = (0_usize, 0_usize);
    let (mut in_text, mut escaped) = (false, false);
    for byte in line.bytes() {
        if in_text {
            match byte {
                _ if escaped => escaped = false,
                b'\\' => escaped = true,
                b'"' => in_text = false,
                _ => {}
            }
        } else {
            match byte {
                b'"' => in_text = true,
                b'{' | b'[' => {
                    open += 1;
                    deepest = deepest.max(open);
                }
                b'}' | b']' => open = open.saturating_sub(1),
                _ => {}
            }
        }
    }
    deepest
}

/// Returns whether `version`, the line's `format_version`, is the number [`FORMAT_VERSION`], however the line writes that number.
fn known(version: Option<&Value>) -> bool {
    let read = f64::from(FORMAT_VERSION).to_bits();
    version
        .and_then(Value::as_f64)
        .is_some_and(|given| given.to_bits() == read)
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
    /// [`FORMAT_VERSION`] before it reads any other field. The version is
    /// compared as a number, so `1.0` is version 1, and the text `"1"` is
    /// not. A line that nests deeper than [`DEPTH`] is refused first of all,
    /// whatever its version, since such a line may be too deep to read at
    /// all: a caller that picks a reader by the version must take
    /// [`ReadError::TooDeep`] as a line whose version is not known. A reason
    /// that this version does not know is kept by its name.
    ///
    /// # Errors
    ///
    /// A [`ReadError`] that says what the line is and what to give instead.
    pub fn read(line: &str) -> Result<Self, ReadError> {
        if levels(line) > DEPTH {
            return Err(ReadError::TooDeep);
        }
        let value: Value =
            serde_json::from_str(line).map_err(|said| ReadError::NotJson(said.to_string()))?;
        let Value::Object(fields) = value else {
            return Err(ReadError::NotAnObject);
        };
        let version = fields.get("format_version");
        if !known(version) {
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
