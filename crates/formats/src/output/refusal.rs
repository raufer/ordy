// SPDX-License-Identifier: MIT OR Apache-2.0
//! A refusal: what an output carries when the command is not answered with what was asked.

use serde_json::{Map, Value};

use crate::{Code, Reason};

/// What an output carries when it refuses: its `error`, with the code, the reason, the message and the details, and its `fix`.
///
/// A refusal is made by the constructor of its reason, such as
/// [`Refusal::unknown_option`], which takes the values that its details
/// carry, so that its message and its fix are the registry's own text and
/// its details hold the keys that the reason declares. One read from a line
/// holds what the line carried, and its reason may be one that this version
/// does not know.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    code: Code,
    reason: String,
    message: String,
    details: Map<String, Value>,
    fix: String,
}

impl Refusal {
    /// Returns the refusal for `reason`, whose details pair each key that the reason declares with the value of `values` at its place.
    fn of(reason: Reason, values: &[&str]) -> Self {
        Self {
            code: reason.code(),
            reason: reason.name().to_owned(),
            message: reason.message().to_owned(),
            details: reason
                .details()
                .iter()
                .zip(values)
                .map(|((key, _), value)| ((*key).to_owned(), Value::from(*value)))
                .collect(),
            fix: reason.fix().to_owned(),
        }
    }

    /// Returns the refusal as a line carried it, part by part.
    pub(crate) const fn read(
        code: Code,
        reason: String,
        message: String,
        details: Map<String, Value>,
        fix: String,
    ) -> Self {
        Self {
            code,
            reason,
            message,
            details,
            fix,
        }
    }

    /// Returns the code, which sets the exit class.
    #[must_use]
    pub const fn code(&self) -> Code {
        self.code
    }

    /// Returns the reason's name, as the line spells it.
    #[must_use]
    pub fn reason(&self) -> &str {
        &self.reason
    }

    /// Returns the reason as a member of the registry, or `None` when this version does not know it.
    #[must_use]
    pub fn known(&self) -> Option<Reason> {
        Reason::named(&self.reason)
    }

    /// Returns what happened, for a reader.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }

    /// Returns the facts of the refusal, by name: every value that varies.
    #[must_use]
    pub const fn details(&self) -> &Map<String, Value> {
        &self.details
    }

    /// Returns what to do, as an instruction.
    #[must_use]
    pub fn fix(&self) -> &str {
        &self.fix
    }

    /// Returns the refusal of a command line whose first words spell no path of the tree.
    #[must_use]
    pub fn unknown_command(command: &str) -> Self {
        Self::of(Reason::UnknownCommand, &[command])
    }

    /// Returns the refusal of an option that the command does not take.
    #[must_use]
    pub fn unknown_option(option: &str) -> Self {
        Self::of(Reason::UnknownOption, &[option])
    }

    /// Returns the refusal of a `describe` that is asked about a path that no leaf has.
    #[must_use]
    pub fn unknown_name(name: &str) -> Self {
        Self::of(Reason::UnknownName, &[name])
    }

    /// Returns the refusal of a setting whose value the program does not take.
    #[must_use]
    pub fn invalid_setting(setting: &str, value: &str, expected: &str) -> Self {
        Self::of(Reason::InvalidSetting, &[setting, value, expected])
    }

    /// Returns the refusal of a command that is asked about a path that names no folder.
    #[must_use]
    pub fn unknown_folder(folder: &str) -> Self {
        Self::of(Reason::UnknownFolder, &[folder])
    }
}
