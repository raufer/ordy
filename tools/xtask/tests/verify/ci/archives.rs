// SPDX-License-Identifier: MIT OR Apache-2.0
//! The table that CI installs the pinned tools from, as this crate's manifest
//! holds it, and the workflow that installs from it.

use xtask::ci::archives::{judge, pinned};
use xtask::finding::Exit;

use super::WORKFLOW;
use crate::fake::{Answer, Fake, MANIFEST as FAKE_MANIFEST, manifest, run};

/// This crate's manifest, as committed, and its path from the root.
const MANIFEST: (&str, &str) = (
    "tools/xtask/Cargo.toml",
    include_str!("../../../Cargo.toml"),
);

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
        .1
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'))
        .collect();

    for (tool, _) in pinned() {
        assert!(!words.contains(&tool), "the workflow names `{tool}`");
    }
}

/// `doctor` names a tool that CI installs and that has no row, beside the
/// failure of its program.
///
/// Scenario: `doctor` runs on a machine as CI's is when a pinned tool has
/// no row: the manifest pins `uv` on line 6 and holds no row for it, so
/// that the workflow installed no `uv`, and `uv --version` cannot start.
///
/// Expected behavior:
/// - the row of `uv` stands once in the clean machine's manifest, before
///   the row of `cargo-deny`;
/// - `doctor` exits with findings;
/// - its one finding is exactly the line below: `PIN-001` at the pin's
///   line, which says that CI installs `uv` from an archive and that the
///   table holds no row for it;
/// - standard error is exactly the failure of `uv`, whose program was not
///   found.
#[test]
fn doctor_names_a_tool_that_ci_installs_and_that_has_no_row_beside_its_program_s_failure() {
    let whole = manifest("0.13.6");
    let (before, row) = whole
        .split_once("\n[package.metadata.archives.uv]\n")
        .expect("the clean machine's manifest holds the row of `uv`");
    let (_, after) = row
        .split_once("\n[package.metadata.archives.cargo-deny]\n")
        .expect("the row of `cargo-deny` follows it");
    let without = format!("{before}\n[package.metadata.archives.cargo-deny]\n{after}");
    let fake = Fake::clean()
        .with_file(FAKE_MANIFEST, &without)
        .answering("uv --version", Answer::Missing);

    let run = run("doctor", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            "[PIN-001] tools/xtask/Cargo.toml:6: CI installs `uv` from its release's archive, and `[package.metadata.archives]` holds no row for it. — fix: Add `[package.metadata.archives.uv]` with `version`, `address`, `sha256`, `kind` and `programs`, from the release that the pin names."
        ]
    );
    assert_eq!(
        run.err,
        [
            "tool `uv` failed: The program `uv` was not found on `PATH`. — fix: Install `uv` 0.13.6, and put it on `PATH`."
        ]
    );
}

/// `doctor` judges no row of a manifest that it reads as empty.
///
/// Scenario: `doctor` runs on the clean machine, whose pins cargo read,
/// and whose manifest reads as an empty text.
///
/// Expected behavior:
/// - it exits clean and prints no finding: no tool is named as one without
///   its row.
#[test]
fn doctor_judges_no_row_of_a_manifest_that_it_reads_as_empty() {
    let fake = Fake::clean().with_file(FAKE_MANIFEST, "");

    let run = run("doctor", &fake);

    assert_eq!((run.exit, run.out), (Exit::Clean, Vec::new()));
}
