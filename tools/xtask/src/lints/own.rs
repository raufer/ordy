// SPDX-License-Identifier: MIT OR Apache-2.0
//! The own findings: what a stage, a command or the tests of the tool
//! report under their own word between `[` and `]` for a fault that no lint
//! of the table holds, such as a map that cannot be read (`[map]`). Each
//! names what reports it and the hub that states it, so that `cargo xtask
//! explain` leads from the word to its hub as it leads from a lint id to the
//! lint's row.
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

/// Holds one own finding: the word that it is reported under, what
/// reports it, and its hub.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OwnFinding {
    /// The word between `[` and `]`.
    pub word: &'static str,
    /// What reports it: a stage, a command or the tool's tests, as
    /// `explain` names it.
    pub by: &'static str,
    /// The hub that states it, from the repository's top.
    pub hub: &'static str,
}

/// An own finding of `word`, reported by `by` and stated in `hub`.
const fn own(word: &'static str, by: &'static str, hub: &'static str) -> OwnFinding {
    OwnFinding { word, by, hub }
}

/// Every own finding of the tool, in the order of the words.
pub const OWN_FINDINGS: &[OwnFinding] = &[
    own(
        shape::LINT,
        "the tool's tests, of the workflow's shape",
        "tools/xtask/src/ci/AGENTS.md",
    ),
    own(
        deny::OWN,
        "the stage `deny`",
        "tools/xtask/src/map/AGENTS.md",
    ),
    own(
        drift::OWN,
        "the command `drift`",
        "tools/xtask/src/ci/drift/AGENTS.md",
    ),
    own(r#gen::OWN, "the command `gen`", "tools/xtask/AGENTS.md"),
    own(
        list::OWN,
        "the stage `known`",
        "tools/xtask/src/known/AGENTS.md",
    ),
    own(
        land::OWN,
        "the command `land`",
        "tools/xtask/src/land/AGENTS.md",
    ),
    own(
        table::OWN,
        "the stage `map`",
        "tools/xtask/src/map/AGENTS.md",
    ),
    own(
        program::LINT,
        "the command `release`",
        "tools/xtask/src/changelog/AGENTS.md",
    ),
    own(
        rewrite::OWN,
        "the stages that run tests",
        "tools/xtask/src/stages/AGENTS.md",
    ),
    own(
        r#gen::stage::OWN,
        "the stage `schemas`",
        "tools/xtask/AGENTS.md",
    ),
    own(
        semantic::OWN,
        "the command `semantic` and the stage `semantic-files`",
        "tools/xtask/src/semantic/AGENTS.md",
    ),
    own(
        entry::OWN,
        "the stage `source`",
        "tools/xtask/src/stages/source/AGENTS.md",
    ),
    own(
        surfaces::OWN,
        "the stage `changelog`",
        "tools/xtask/src/changelog/AGENTS.md",
    ),
];

/// Returns the own finding reported under `word`, when the table holds it.
#[must_use]
pub fn named(word: &str) -> Option<&'static OwnFinding> {
    OWN_FINDINGS.iter().find(|own| own.word == word)
}
