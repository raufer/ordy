// SPDX-License-Identifier: MIT OR Apache-2.0
//! The recorded case of what a guide names as holding a rule, replayed on
//! the fake machine: the run must print what the real one printed.

use xtask::finding::Exit;

use super::case::replayed;
use crate::fake::heads;

/// GUIDE-001: a name after `held by` that no function and no lint of the workspace has is a finding, and so is an opening that no function's name has.
///
/// Scenario: a stand-in workspace of the program, its face and the published language, where the crate `cli` holds one test, `a_line_is_read_whole`, and line 5 of its hub names after `held by` that test, the workspace's lint `unwrap_used`, the test `a_line_is_read_in_part`, which no file defines, and two openings of names, `a_line_is_` and `a_page_is_`.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - two findings at line 5, and none for the test that the crate holds, for the lint, or for the opening that the test's name has;
/// - the first names the test that no file defines, where a function is sought and where a lint is, and the second the opening that no function's name has.
#[test]
fn guide_001_a_name_after_held_by_that_nothing_defines_is_a_finding() {
    let (run, printed) = replayed(include_str!("../cases/guides/held-by.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        [
            "[GUIDE-001] crates/faces/cli/AGENTS.md:5",
            "[GUIDE-001] crates/faces/cli/AGENTS.md:5",
        ]
    );
    let said: Vec<&str> = run
        .out
        .iter()
        .filter_map(|line| line.strip_prefix("[GUIDE-001] crates/faces/cli/AGENTS.md:5: "))
        .filter_map(|rest| rest.split(" — fix: ").next())
        .collect();
    assert_eq!(
        said,
        [
            "`a_line_is_read_in_part` is named after `held by`, and nothing of that name is there: no Rust or Python file of the repository, outside `upstream/`, defines a function `a_line_is_read_in_part`, and `[workspace.lints]` of the root `Cargo.toml` names no such lint.",
            "`a_page_is_` is given after `held by` as the opening of names, and no function's name opens with it in a Rust or Python file of the repository, outside `upstream/`.",
        ]
    );
}
