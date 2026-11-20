// SPDX-License-Identifier: MIT OR Apache-2.0
//! One broken lint of the map, before it has a line: its id, what happened
//! and what to do; and how a dependency of each section reads in a message.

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
