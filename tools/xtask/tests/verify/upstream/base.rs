// SPDX-License-Identifier: MIT OR Apache-2.0
//! What no recorded run of `UPSTREAM-001` reaches in how a change is held to
//! its base, on the fake machine alone: a machine outside git, `verify
//! --all`, a base that names no commit or holds no ledger, and a git that
//! fails.

use xtask::finding::Exit;

use super::recorded;
use crate::fake::{Answer, exits, heads, run, tool_lines};

/// The commit that a recorded case was measured from, as the tool names it
/// to git.
fn from(case: &str) -> &str {
    case.split("=== $ git ls-tree -z --name-only ")
        .nth(1)
        .and_then(|rest| rest.split(' ').next())
        .unwrap_or_default()
}

/// Outside a git repository the ledger is held to the copies alone, and the
/// stage's note says so.
///
/// Scenario: the recorded case of two rows gone back to `not yet covered`,
/// and the recorded case of a test with no row, each on a machine that is
/// outside git, where no base is known.
///
/// Expected behavior:
/// - the first run is clean: a row that went back is known only against a
///   base, and the note of the stage says that no base is known;
/// - the second still prints its one finding, which needs no base.
#[test]
fn outside_git_the_ledger_is_held_to_the_copies_alone_and_the_note_says_so() {
    let outside = |case: &str| {
        let fake = recorded(case).fake.answering(
            "git rev-parse --show-toplevel",
            Answer::Exits(128, String::new(), crate::fake::NOT_A_REPOSITORY.to_owned()),
        );
        run("verify --fast", &fake)
    };

    let went_back = outside(include_str!("../cases/upstream/row-went-back.txt"));

    assert_eq!((went_back.exit, &went_back.out), (Exit::Clean, &Vec::new()));
    assert!(
        went_back.err.contains(
            &"note: `upstream` ran in 0.00 s, with 0 finding(s) and 0 failed tool(s). No base is known, so the ledger and the copies were held to each other, and not to what they were."
                .to_owned()
        ),
        "{:?}",
        went_back.err
    );

    let no_row = outside(include_str!("../cases/upstream/test-without-row.txt"));

    assert_eq!(
        heads(&no_row.out),
        ["[UPSTREAM-001] upstream/grimp/tests/test_graph.py:38"]
    );
}

/// Under `--all` the change is still held to its base.
///
/// Scenario: the recorded case of two rows gone back to `not yet covered`,
/// run as `verify --all --fast --base main`: every stage runs over the whole
/// workspace, and the changed set is unknown to those that choose by it.
///
/// Expected behavior:
/// - the run prints the two findings that the recorded run printed;
/// - the note of the stage adds nothing: a base is known.
#[test]
fn under_all_the_change_is_still_held_to_its_base() {
    let recorded = recorded(include_str!("../cases/upstream/row-went-back.txt"));

    let run = run("verify --all --fast --base main", &recorded.fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.out, recorded.printed);
    assert!(
        run.err.contains(
            &"note: `upstream` ran in 0.00 s, with 2 finding(s) and 0 failed tool(s).".to_owned()
        ),
        "{:?}",
        run.err
    );
}

/// A base that names no commit, or that holds no ledger, holds no row.
///
/// Scenario: the recorded case of two rows gone back to `not yet covered`.
/// First the commit that the change is measured from names no commit, as in
/// a repository without one; then it does, and holds no ledger.
///
/// Expected behavior:
/// - in the first, git is asked for nothing more, and the run prints the
///   same as with a base that holds no ledger;
/// - in both, the ledger at the base is not shown, and each of the seven
///   rows not yet covered, at lines 5 to 9, 12 and 13, is a row that the
///   change adds without its pin: no row went back, since the base held
///   none.
#[test]
fn a_base_that_names_no_commit_or_holds_no_ledger_holds_no_row() {
    let case = include_str!("../cases/upstream/row-went-back.txt");
    let added =
        [5, 6, 7, 8, 9, 12, 13].map(|line| format!("[UPSTREAM-001] upstream/ledger.toml:{line}"));

    let fake = recorded(case)
        .fake
        .answering(&format!("--quiet {}^{{commit}}", from(case)), exits(1, ""));
    let no_commit = run("verify --fast --base main", &fake);

    assert_eq!(heads(&no_commit.out), added);
    assert!(!fake.ran("git ls-tree") && !fake.ran("git show"));
    assert!(
        no_commit.out[0]
            .contains("adds the row `test_finds_the_shortest_chain` as `not yet covered`")
    );

    let fake = recorded(case).fake.answering("git ls-tree", exits(0, ""));
    let no_ledger = run("verify --fast --base main", &fake);

    assert_eq!(heads(&no_ledger.out), added);
    assert!(fake.ran("git ls-tree") && !fake.ran("git show"));
}

/// A base that git cannot read is git's failure.
///
/// Scenario: the recorded control, where `git ls-tree` then exits 128 with
/// a line on standard error; then `git ls-tree` answers and `git show`
/// fails so.
///
/// Expected behavior:
/// - each run exits with a failed tool and no finding;
/// - the one line names the git command that failed, what it printed, and
///   how to read its error.
#[test]
fn a_base_that_git_cannot_read_is_git_s_failure() {
    let case = include_str!("../cases/upstream/control.txt");
    let broken = || Answer::Exits(128, String::new(), "fatal: not a tree object\n".to_owned());
    for command in ["ls-tree", "show"] {
        let fake = recorded(case)
            .fake
            .answering(&format!("git {command}"), broken());

        let run = run("verify --fast --base main", &fake);

        assert_eq!(run.exit, Exit::ToolFailed, "{command}");
        assert_eq!(run.out, Vec::<String>::new());
        assert_eq!(
            tool_lines(&run.err),
            [format!(
                "tool `git` failed: `git {command}` failed while the ledger at the base was read. It printed: fatal: not a tree object. — fix: Run `git {command}` in the repository to read its error, and correct what stops it."
            )]
        );
    }
}
