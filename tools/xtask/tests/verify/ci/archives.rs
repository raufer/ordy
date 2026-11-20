// SPDX-License-Identifier: MIT OR Apache-2.0
//! The table that CI installs the pinned tools from, as this crate's manifest
//! holds it, and the workflow that installs from it.

use xtask::ci::archives::{judge, pinned};

/// This crate's manifest, as committed, and its path from the root.
const MANIFEST: (&str, &str) = (
    "tools/xtask/Cargo.toml",
    include_str!("../../../Cargo.toml"),
);

/// The workflow, as committed.
const WORKFLOW: &str = include_str!("../../../../../.github/workflows/ci.yml");

/// Every pinned tool that CI installs has its row at its pin, and no other
/// tool has one.
///
/// Scenario: the table of archives in this crate's manifest, as committed,
/// is judged against the pins beside it, for every tool that `doctor` holds.
///
/// Expected behavior:
/// - nothing is found: each tool that CI installs from an archive has a row
///   whose version is its pin, and each row is one the workflow can install.
#[test]
fn every_pinned_tool_that_ci_installs_has_its_row_at_its_pin() {
    let found: Vec<String> = judge(MANIFEST.0, MANIFEST.1, &pinned())
        .iter()
        .map(ToString::to_string)
        .collect();

    assert_eq!(found, Vec::<String>::new());
}

/// The workflow names no pinned tool: a tool that CI installs is a row of
/// the table, and no edit of the workflow.
///
/// Scenario: the workflow's text, as committed, comments among it, is cut
/// into words at every character that is not a letter, a digit, `-` or `_`.
///
/// Expected behavior:
/// - no word is the name of a tool that `doctor` holds to a pin.
#[test]
fn the_workflow_names_no_pinned_tool() {
    let words: Vec<&str> = WORKFLOW
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'))
        .collect();

    for (tool, _) in pinned() {
        assert!(!words.contains(&tool), "the workflow names `{tool}`");
    }
}
