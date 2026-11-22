// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stages' own findings: what a stage, or a command of the tool,
//! reports under its own word between `[` and `]` for a fault that no lint
//! of the table holds, such as a map that cannot be read (`[map]`). Each
//! names the hub that states it, so that `cargo xtask explain` leads from
//! the word to its hub as it leads from a lint id to the lint's row.
//!
//! Each word is the constant of the part that reports it, so that the table
//! and the part never differ. The tool's tests hold that the hub of each
//! states its word (`tests/verify/table/census.rs`). A word that a part
//! reports and this table lacks is held by nothing: a review reads it.

use crate::changelog::release::program;
use crate::changelog::surfaces;
use crate::ci::{drift, shape};
use crate::known::list;
use crate::map::table;
use crate::stages::dependencies::deny;
use crate::stages::source::entry;
use crate::{r#gen, land, rewrite, semantic};

/// Holds one own finding: the word that it is reported under, and its hub.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OwnFinding {
    /// The word between `[` and `]`.
    pub word: &'static str,
    /// The hub that states it, from the repository's top.
    pub hub: &'static str,
}

/// An own finding of `word`, stated in `hub`.
const fn own(word: &'static str, hub: &'static str) -> OwnFinding {
    OwnFinding { word, hub }
}

/// Every own finding of the tool, in the order of the words.
pub const OWN_FINDINGS: &[OwnFinding] = &[
    own(shape::LINT, "tools/xtask/src/ci/AGENTS.md"),
    own(deny::OWN, "tools/xtask/src/map/AGENTS.md"),
    own(drift::OWN, "tools/xtask/src/ci/drift/AGENTS.md"),
    own(r#gen::OWN, "tools/xtask/AGENTS.md"),
    own(list::OWN, "tools/xtask/src/known/AGENTS.md"),
    own(land::OWN, "tools/xtask/src/land/AGENTS.md"),
    own(table::OWN, "tools/xtask/src/map/AGENTS.md"),
    own(program::LINT, "tools/xtask/src/changelog/AGENTS.md"),
    own(rewrite::OWN, "tools/xtask/src/stages/AGENTS.md"),
    own(semantic::OWN, "tools/xtask/src/semantic/AGENTS.md"),
    own(entry::OWN, "tools/xtask/src/stages/source/AGENTS.md"),
    own(surfaces::OWN, "tools/xtask/src/changelog/AGENTS.md"),
];

/// Returns the own finding reported under `word`, when the table holds it.
#[must_use]
pub fn named(word: &str) -> Option<&'static OwnFinding> {
    OWN_FINDINGS.iter().find(|own| own.word == word)
}
