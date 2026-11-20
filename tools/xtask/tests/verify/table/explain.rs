// SPDX-License-Identifier: MIT OR Apache-2.0
//! `cargo xtask explain`, end to end: a lint's row on standard output with
//! exit 0, and a refusal on standard error with exit 2.

use xtask::finding::Exit;

use crate::fake::{Answer, Fake, run};

/// `explain` prints a lint's row on standard output and exits clean.
///
/// Scenario: `explain GUIDE-005` runs on the clean machine.
///
/// Expected behavior:
/// - standard output holds the row's four lines: what the lint holds, the hub that states it, what its findings are reported as, and how they are mended;
/// - standard error holds nothing, and the exit is clean.
#[test]
fn explain_prints_a_lint_s_row_and_exits_clean() {
    let run = run("explain GUIDE-005", &Fake::clean());

    assert_eq!(
        run.out,
        [
            "GUIDE-005: A guide's prose holds no calendar date, no `TODO`, `FIXME` or `XXX`, and no \"coming soon\", \"not yet implemented\" or \"will be added\".",
            "Stated in: tools/xtask/src/stages/guides/standing/AGENTS.md",
            "Reported as: its own id, `[GUIDE-005]`.",
            "Mended by: Say what holds now: when a thing happened belongs to its commit's message, and what is owed to an issue.",
        ]
    );
    assert_eq!(run.err, Vec::<String>::new());
    assert_eq!(run.exit, Exit::Clean);
}

/// An id that the table does not hold exits 2, with the nearest ids on standard error.
///
/// Scenario: `explain WORD-001` runs on the clean machine; the table holds `WORD-002` and `WORD-003`, and no `WORD-001`.
///
/// Expected behavior:
/// - standard output holds nothing;
/// - standard error holds one line, the refusal of `xtask`, which names the word and the three nearest ids: `WORD-002` and `WORD-003`, one edit away, and `OUT-001`, three away;
/// - the exit says that a tool failed.
#[test]
fn an_id_that_the_table_does_not_hold_exits_two_with_the_nearest_ids() {
    let run = run("explain WORD-001", &Fake::clean());

    assert_eq!(run.out, Vec::<String>::new());
    assert_eq!(
        run.err,
        [
            "tool `xtask` failed: `WORD-001` is no lint id of the tool's table. — fix: Ask for an id of the table, as a finding prints it between `[` and `]`. The nearest are `WORD-002`, `WORD-003` and `OUT-001`."
        ]
    );
    assert_eq!(run.exit, Exit::ToolFailed);
}

/// `explain` reads nothing of the repository: it answers where cargo cannot describe the workspace.
///
/// Scenario: `explain MAP-006` runs on a machine with no cargo.
///
/// Expected behavior:
/// - the row's first line is printed, and the exit is clean;
/// - cargo was not asked to describe the workspace.
#[test]
fn explain_answers_where_cargo_cannot_describe_the_workspace() {
    let fake = Fake::clean().answering("cargo metadata", Answer::Missing);

    let run = run("explain MAP-006", &fake);

    assert_eq!(
        run.out.first().map(String::as_str),
        Some("MAP-006: A supplier's crate enters the workspace through its one wrapper.")
    );
    assert_eq!(run.exit, Exit::Clean);
    assert!(!fake.ran("cargo metadata"));
}
