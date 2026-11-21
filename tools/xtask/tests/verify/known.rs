// SPDX-License-Identifier: MIT OR Apache-2.0
//! The known findings and `KNOWN-001`, each with a case that must fail and a
//! control that passes; `TEST-016`'s are in `weakened.rs`. Each case under
//! `cases/known/` was recorded on a scratch git repository: a branch with its
//! commits, with and without each trailer, run through `verify`. It holds
//! what the run printed, what git, ast-grep and `cargo metadata` answered it,
//! and the files it read; the fake machine answers with them, and the run
//! here must print what the real one printed.
//!
//! No stage of `verify` has findings that the list may hold, so the list and
//! its wrapper are proved on the stage of `known/stand_in.rs`: a case whose
//! first line names the stand-in's stages ran with that stage wrapped among
//! the others, and is replayed the same way.
//!
//! What no recorded run reaches is in `known/stage.rs`, on the fake machine
//! alone: a tool that fails, a repository with no commit, what git and
//! ast-grep are asked.
//! `known/all.rs` holds the stage under `verify --all`, and `known/reader.rs`
//! the reading of both sides of a change.

mod all;
mod copies;
mod declared;
mod kept;
mod names;
mod nested;
mod reader;
mod recorded;
mod sizes;
mod stage;
mod stand_in;
mod widened;

use xtask::finding::Exit;

use self::recorded::stand_in_run;
pub(crate) use self::recorded::{Recorded, recorded, replayed};
use crate::fake::heads;

pub(crate) const NONE: [&str; 0] = [];

/// An entry that the base lacks is `KNOWN-001` without a trailer.
///
/// Scenario: a branch adds two rows to `known.toml`, one of each form, for
/// two findings that the stand-in reports; no commit carries a trailer.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - one `KNOWN-001` finding at each row;
/// - neither listed finding is reported;
/// - the stand-in's note says that it ran over the whole workspace, since
///   the list changed.
#[test]
fn an_entry_the_base_lacks_is_known_001_without_a_trailer_and_its_finding_is_not_reported() {
    let case = include_str!("cases/known/known-new.txt");

    let (run, printed, exited) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(
        heads(&run.out),
        ["[KNOWN-001] known.toml:10", "[KNOWN-001] known.toml:13"]
    );
    assert!(run.err.contains(&"note: `stand-in` ran in 0.00 s, with 0 finding(s) and 0 failed tool(s). `known.toml` changed, so it ran over the whole workspace.".to_owned()));
}

/// A trailer that names each added entry admits it.
///
/// Scenario: the same branch, whose commit carries a `Known-Finding` trailer
/// for each of the two rows.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: clean;
/// - no finding.
#[test]
fn a_trailer_that_names_each_added_entry_admits_it() {
    let (run, printed, exited) = replayed(include_str!("cases/known/known-new-named.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), NONE);
}

/// A trailer that names an entry and gives no reason admits nothing.
///
/// Scenario: the same branch, whose commit carries a `Known-Finding` trailer
/// for each of the two rows, each with the entry's name and nothing after it.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - one `KNOWN-001` finding at each row, which says that the trailer gives
///   no reason.
#[test]
fn a_trailer_that_names_an_entry_and_gives_no_reason_admits_nothing() {
    let case = include_str!("cases/known/known-new-no-reason.txt");

    let (run, printed, exited) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(
        heads(&run.out),
        ["[KNOWN-001] known.toml:10", "[KNOWN-001] known.toml:13"]
    );
    assert!(run.out.iter().all(|line| line.contains(
        "to `known.toml`, and the `Known-Finding` trailer that names it gives no reason. — fix:"
    )));
}

/// The trailer that a fix prints admits its entry, though the key holds two
/// spaces in a row.
///
/// Scenario: a branch adds two rows; the key of one holds two spaces in a
/// row, as the line of its finding does; the commit's trailers are the ones
/// that the findings' fixes print, to the letter, where the second space is
/// its escape, each with a reason.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: clean;
/// - no finding: git's own parser hands the name back whole.
#[test]
fn the_trailer_that_a_fix_prints_admits_its_entry_though_the_key_holds_two_spaces() {
    let (run, printed, exited) = replayed(include_str!("cases/known/known-new-spaced.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), NONE);
}

/// One trailer names one entry, though another's key differs by a run of
/// spaces alone.
///
/// Scenario: a branch adds three rows, two of whose keys are the same but
/// for a second space in one; the commit carries a trailer for the row with
/// one space, and none for the row with two.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - one `KNOWN-001` finding, at the row with two spaces;
/// - its fix prints the trailer of that row, the second space as its escape.
#[test]
fn one_trailer_names_one_entry_though_another_s_key_differs_by_a_run_of_spaces() {
    let case = include_str!("cases/known/known-spaced-pair.txt");

    let (run, printed, exited) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), ["[KNOWN-001] known.toml:14"]);
    assert!(run.out.iter().all(|line| line.contains(
        r#"add the trailer `Known-Finding: TEST-017 "planted/tests.rs: fn \u0020a_test_that_asserts_nothing() {}" <reason>` to a commit"#
    )));
}

/// The place that a fix leaves for the reason is no reason.
///
/// Scenario: a branch adds two rows; the commit's trailers are the ones that
/// the findings' fixes print, with `<reason>` left as it is.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - one `KNOWN-001` finding at each row, which says that the trailer gives
///   no reason.
#[test]
fn the_place_that_a_fix_leaves_for_the_reason_is_no_reason() {
    let case = include_str!("cases/known/known-new-placeholder.txt");

    let (run, printed, exited) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(
        heads(&run.out),
        ["[KNOWN-001] known.toml:10", "[KNOWN-001] known.toml:13"]
    );
    assert!(run.out.iter().all(|line| line.contains(
        "to `known.toml`, and the `Known-Finding` trailer that names it gives no reason. — fix:"
    )));
}

/// A trailer that names another entry does not admit this one.
///
/// Scenario: the same branch, whose commit carries a trailer for the first
/// row alone.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - one `KNOWN-001` finding, at the second row.
#[test]
fn a_trailer_that_names_another_entry_does_not_admit_this_one() {
    let (run, printed, exited) = replayed(include_str!("cases/known/known-other-named.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), ["[KNOWN-001] known.toml:13"]);
}

/// A finding that the list does not hold is reported.
///
/// Scenario: the base holds the two planted findings and no row; the branch
/// edits one planted file.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - both findings of the stand-in are reported.
#[test]
fn an_unlisted_finding_is_reported() {
    let (run, printed, exited) = replayed(include_str!("cases/known/known-unlisted.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(
        heads(&run.out),
        [
            "[STRUCT-001] planted/big.rs:21",
            "[TEST-017] planted/tests.rs:8",
        ]
    );
}

/// A listed finding is not reported after an edit elsewhere moves its line.
///
/// Scenario: the base lists both planted findings; the branch adds a line
/// above the planted test, so that its finding moves down by one.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: clean;
/// - no finding: the key holds the line's text, and no line number.
#[test]
fn a_listed_finding_is_not_reported_after_an_edit_elsewhere_moves_its_line() {
    let (run, printed, exited) = replayed(include_str!("cases/known/known-listed.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), NONE);
}

/// An entry whose finding is gone is a finding of the list.
///
/// Scenario: the base lists both planted findings; the branch gives the
/// planted test an assertion, so that its finding is gone, and keeps its row.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - one `[known]` finding, at the row of the test.
#[test]
fn an_entry_whose_finding_is_gone_is_a_finding_of_the_list() {
    let (run, printed, exited) = replayed(include_str!("cases/known/known-stale.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), ["[known] known.toml:13"]);
}

/// The same change passes once the stale entry is removed.
///
/// Scenario: the branch gives the planted test an assertion and drops its
/// row from the list.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: clean;
/// - no finding.
#[test]
fn the_same_change_passes_once_the_stale_entry_is_removed() {
    let (run, printed, exited) = replayed(include_str!("cases/known/known-stale-removed.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), NONE);
}

/// A raised size is `KNOWN-001` without a trailer.
///
/// Scenario: the base lists the planted file at 22 lines; the branch grows
/// the file to 24 lines and raises its row's size to 24, with no trailer.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - one `KNOWN-001` finding, at the row of the file.
#[test]
fn a_raised_size_is_known_001_without_a_trailer() {
    let (run, printed, exited) = replayed(include_str!("cases/known/known-size-raised.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), ["[KNOWN-001] known.toml:10"]);
}

/// A trailer that names the entry admits its raised size.
///
/// Scenario: the same branch, whose commit carries a trailer for the row.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: clean;
/// - no finding.
#[test]
fn a_trailer_that_names_the_entry_admits_its_raised_size() {
    let (run, printed, exited) = replayed(include_str!("cases/known/known-size-raised-named.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), NONE);
}

/// A file grown past the size that its entry admits is reported.
///
/// Scenario: the base lists the planted file at 22 lines; the branch grows
/// the file to 24 lines and leaves its row.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the stand-in's finding of the file is reported.
#[test]
fn a_file_grown_past_the_size_its_entry_admits_is_reported() {
    let (run, printed, exited) = replayed(include_str!("cases/known/known-size-grown.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), ["[STRUCT-001] planted/big.rs:21"]);
}

/// A size above what the file holds must come down.
///
/// Scenario: the base lists the planted file at 22 lines; the branch shrinks
/// the file to 21 lines and leaves its row.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - one `[known]` finding, at the row of the file.
#[test]
fn a_size_above_what_the_file_holds_must_come_down() {
    let (run, printed, exited) = replayed(include_str!("cases/known/known-size-slack.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), ["[known] known.toml:10"]);
}

/// A change to the list's header alone is no finding.
///
/// Scenario: a branch rewords the comment at the top of `known.toml`, run
/// through the stages of `verify` as they stand.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: clean;
/// - no finding.
#[test]
fn a_change_to_the_header_of_the_list_alone_is_no_finding() {
    let (run, printed, exited) = replayed(include_str!("cases/known/header-only.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), NONE);
}

/// A row added for a lint that no stage produces is one fault, at its table.
///
/// Scenario: the same branch also adds one row, under a lint whose findings
/// no stage of `verify` produces, with no trailer.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - one `[known]` finding at the table, since no run could find its entries
///   stale;
/// - no `KNOWN-001` beside it: the rows of such a table are not read.
#[test]
fn a_row_added_for_a_lint_that_no_stage_produces_is_one_fault_at_its_table() {
    let (run, printed, exited) = replayed(include_str!("cases/known/row-unproduced.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), ["[known] known.toml:9"]);
}

/// No trailer admits a row of a lint that no stage produces.
///
/// Scenario: the same branch, whose commit carries a `Known-Finding` trailer
/// that names the row.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the `[known]` finding at the table stays.
#[test]
fn no_trailer_admits_a_row_of_a_lint_that_no_stage_produces() {
    let (run, printed, exited) = replayed(include_str!("cases/known/row-unproduced-named.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), ["[known] known.toml:9"]);
}

/// Two findings whose lines read the same are both reported, with the
/// entry's fault.
///
/// Scenario: the base lists the planted test; the branch adds a second test
/// whose line reads the same, in a `mod` below the first.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - one `[known]` finding at the row, which names no one of the two;
/// - both findings of the stand-in are reported.
#[test]
fn two_findings_whose_lines_read_the_same_are_both_reported_with_the_entry_s_fault() {
    let (run, printed, exited) = replayed(include_str!("cases/known/known-ambiguous.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(
        heads(&run.out),
        [
            "[known] known.toml:13",
            "[TEST-017] planted/tests.rs:7",
            "[TEST-017] planted/tests.rs:11",
        ]
    );
}

/// A row dropped from the list shows its finding again.
///
/// Scenario: the base lists both planted findings; the branch drops the row
/// of the test from `known.toml`, and touches no other file.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the stand-in runs, though the change touches nothing of its own, and
///   over everything;
/// - the finding of the test is reported.
#[test]
fn a_row_dropped_from_the_list_shows_its_finding_again() {
    let (run, printed, exited) = replayed(include_str!("cases/known/known-row-dropped.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), ["[TEST-017] planted/tests.rs:7"]);
}

/// A trailer in a commit cut from a shallow history admits nothing.
///
/// Scenario: a branch of two commits, the first of which adds two rows with
/// a trailer for each, cloned at a depth of one, so that git holds the
/// second commit alone.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - git prints no trailer, and each row is a `KNOWN-001` finding.
#[test]
fn a_trailer_in_a_commit_cut_from_a_shallow_history_admits_nothing() {
    let (run, printed, exited) = replayed(include_str!("cases/known/shallow-cut.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(
        heads(&run.out),
        ["[KNOWN-001] known.toml:10", "[KNOWN-001] known.toml:13"]
    );
}

/// The same branch, deepened, reads the trailers and admits its entries.
///
/// Scenario: the same clone after `git fetch --deepen 1`, so that git holds
/// both commits of the branch.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: clean;
/// - no finding.
#[test]
fn the_same_branch_deepened_reads_the_trailers_and_admits_its_entries() {
    let (run, printed, exited) = replayed(include_str!("cases/known/shallow-deepened.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), NONE);
}
