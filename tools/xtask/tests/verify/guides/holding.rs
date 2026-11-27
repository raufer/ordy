// SPDX-License-Identifier: MIT OR Apache-2.0
//! The recorded case of what a guide names as holding a rule, replayed on
//! the fake machine: the run must print what the real one printed.

use xtask::finding::Exit;

use super::case::replayed;
use crate::fake::heads;

/// GUIDE-001: a name given as holding a rule that no code holds is a finding, and so is an opening that no name has; a holder that is there, or that its line gives another home, is none.
///
/// Scenario: a stand-in workspace of the program, its face and the published language, where the crate `cli` holds one test, `a_line_is_read_whole`. Line 5 of its hub gives, after `held by`, that test, the workspace's lint `unwrap_used`, a key before `of` and a TOML file, and the test `a_line_is_read_in_part`, which no file holds; line 6 gives a lint id, a key after "which reads the key", and two openings after `open with`, `a_line_is_` and `a_page_is_`.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - one finding at line 5 and one at line 6, and none for the test that the crate holds, the lint, the two keys or the opening that the test's name has;
/// - the first names the test that no code holds, where a name is sought and where a lint is, and the second the opening that no identifier has.
#[test]
fn guide_001_a_name_given_as_holding_a_rule_that_no_code_holds_is_a_finding() {
    let (run, printed) = replayed(include_str!("../cases/guides/held-by.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        [
            "[GUIDE-001] crates/faces/cli/AGENTS.md:5",
            "[GUIDE-001] crates/faces/cli/AGENTS.md:6",
        ]
    );
    let said: Vec<&str> = run
        .out
        .iter()
        .filter_map(|line| line.split_once(": "))
        .filter_map(|(_, rest)| rest.split(" — fix: ").next())
        .collect();
    assert_eq!(
        said,
        [
            "`a_line_is_read_in_part` is given as what holds a rule, and nothing of that name is there: no line of code in a Rust or Python file of the repository, outside `upstream/`, holds `a_line_is_read_in_part`, and `[workspace.lints]` of the root `Cargo.toml` names no such lint.",
            "`a_page_is_` is given as the opening of the names that hold a rule, and no identifier in a line of code in a Rust or Python file of the repository, outside `upstream/`, opens with it.",
        ]
    );
}
