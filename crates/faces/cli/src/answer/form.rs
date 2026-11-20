// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which form an answer takes: the one line, or the rendering that a person asks for.

/// The variable that asks for a form, as `--human` does.
pub const OUTPUT: &str = "IMPORTA_OUTPUT";

/// The values of [`OUTPUT`] that are understood, as a refusal states them.
pub(crate) const EXPECTED: &str = "`json` or `human`";

/// The form of an answer: what a reader is given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// The output as its one line of JSON: what every program reads.
    Json,
    /// The rendering for a person, made from the output alone.
    Human,
}

/// Returns the form that `setting`, the value of [`OUTPUT`], asks for: none when it is unset or empty.
///
/// # Errors
///
/// The value as it was set, when it is neither `json` nor `human`.
pub(crate) fn asked(setting: Option<&str>) -> Result<Option<Form>, &str> {
    match setting {
        None | Some("") => Ok(None),
        Some("json") => Ok(Some(Form::Json)),
        Some("human") => Ok(Some(Form::Human)),
        Some(value) => Err(value),
    }
}
