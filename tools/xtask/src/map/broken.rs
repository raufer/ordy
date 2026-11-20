// SPDX-License-Identifier: MIT OR Apache-2.0
//! One broken lint of the map, before it has a line: its id, what happened
//! and what to do; what one lint says of a dependency; and the words that the
//! lints share in their messages.

use crate::map::workspace::Section;

/// Holds one broken lint: its id, what happened and what to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Broken {
    /// The lint's id.
    pub lint: &'static str,
    /// What happened.
    pub message: String,
    /// What to do.
    pub fix: String,
}

/// How a section's dependency reads in a message.
#[must_use]
pub const fn verb(section: Section) -> &'static str {
    match section {
        Section::Normal => "depends on",
        Section::Tests => "depends in its tests on",
        Section::Build => "depends in its build script on",
    }
}

/// Names what one lint says of a dependency.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// The lint does not speak of it.
    Silent,
    /// The lint allows it, and no later lint is asked.
    Holds,
    /// The lint refuses it.
    Breaks(Broken),
}

/// Returns the fix for an example or a bench that Cargo gives a dependency
/// allowed in tests alone: `target` names it as a reader does, `b` is the
/// crate depended on.
#[must_use]
pub fn moved(target: &str, b: &str) -> String {
    format!("Move the {target} to a crate whose tests do not depend on `{b}`, or remove it.")
}
