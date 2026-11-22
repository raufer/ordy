// SPDX-License-Identifier: MIT OR Apache-2.0
//! `UPSTREAM-001`, each of its judgments with a case that must fail, and two
//! controls that pass. Each case under `cases/upstream/` was recorded on a
//! scratch git repository whose `upstream/` is a small stand-in: a change to
//! its working tree, run through `verify --fast` against `main`. A case holds
//! what the run printed, what git and ast-grep answered it, and the files it
//! read; the fake machine answers with them, and the run here must print
//! what the real one printed. `cases/upstream/scan.txt` holds what ast-grep
//! printed for two samples, which the reader is held to in
//! `upstream/reader.rs`.
//!
//! What no recorded run reaches is on the fake machine alone: in
//! `upstream/stage.rs`, what ast-grep is asked and given, a tool that fails
//! and a file that does not read; in `upstream/base.rs`, a repository with
//! no base, a base with no ledger, and `verify --all`.

mod base;
mod reader;
mod recorded;
mod stage;
mod watching;

use xtask::finding::Exit;

pub(crate) use self::recorded::{Recorded, recorded};
use self::recorded::{SCANS, replayed};
use crate::fake::heads;

const NONE: [&str; 0] = [];

/// A change that the lint admits prints nothing, and each kind of test
/// function is counted rightly.
///
/// Scenario: the stand-in's copy of `grimp` holds a test at the top with a
/// function inside it, a parametrised test, two tests in a class, one of
/// them parametrised, and a test in a class that only another class
/// inherits, under words that tell ast-grep to disregard it; the ledger
/// holds one row for each of the five and none for the function inside the
/// test, and one row is covered by a test of the tool. The change moves one
/// row from `not yet covered` to `does not apply`.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: clean;
/// - the stage starts ast-grep on its own copies, with its own configuration;
/// - no finding: a row too many or too few would be a finding.
#[test]
fn a_change_that_the_lint_admits_prints_nothing() {
    let (run, printed, exited, fake) = replayed(include_str!("cases/upstream/control.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.exit.code(), exited);
    assert!(fake.ran(SCANS));
    assert_eq!(heads(&run.out), NONE);
}

/// A pin that moves may bring a test, whose row is added not yet covered.
///
/// Scenario: the pin of `grimp` moves to another release, its `tag` and its
/// `commit`; the copy gains one test function, and the ledger gains its row,
/// not yet covered.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: clean;
/// - the stage starts ast-grep on its own copies, with its own configuration;
/// - no finding.
#[test]
fn a_pin_that_moves_may_bring_a_test_whose_row_is_added() {
    let (run, printed, exited, fake) = replayed(include_str!("cases/upstream/pin-moved.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.exit.code(), exited);
    assert!(fake.ran(SCANS));
    assert_eq!(heads(&run.out), NONE);
}

/// An upstream test function with no row is a finding at the test.
///
/// Scenario: the pin of `grimp` moves, the copy gains the test function
/// `test_finds_the_longest_chain` at line 38 of its file, and the ledger is
/// as it was.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the stage starts ast-grep on its own copies, with its own configuration;
/// - one `UPSTREAM-001` finding, at line 38 of the copy's file.
#[test]
fn an_upstream_test_function_with_no_row_is_a_finding_at_the_test() {
    let (run, printed, exited, fake) =
        replayed(include_str!("cases/upstream/test-without-row.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert!(fake.ran(SCANS));
    assert_eq!(
        heads(&run.out),
        ["[UPSTREAM-001] upstream/grimp/tests/test_graph.py:38"]
    );
}

/// A row for a test that the copy does not hold is a finding at the row.
///
/// Scenario: the ledger gains, at its lines 10 and 11, a row for a function
/// inside a test, and a row that names an inherited test after the class
/// that inherits it.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the stage starts ast-grep on its own copies, with its own configuration;
/// - one `UPSTREAM-001` finding at each of the two rows: neither is a test
///   function that the copy holds.
#[test]
fn a_row_for_a_test_that_the_copy_does_not_hold_is_a_finding_at_the_row() {
    let (run, printed, exited, fake) =
        replayed(include_str!("cases/upstream/row-without-test.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert!(fake.ran(SCANS));
    assert_eq!(
        heads(&run.out),
        [
            "[UPSTREAM-001] upstream/ledger.toml:10",
            "[UPSTREAM-001] upstream/ledger.toml:11",
        ]
    );
}

/// A row marked covered that names no test of the repository is a finding
/// at the row.
///
/// Scenario: three rows are marked covered: one, at line 6, by a test that
/// its file does not hold; one, at line 8, by a file that the repository
/// does not hold; one, at line 12, by a file of a copy.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the stage starts ast-grep on its own copies, with its own configuration;
/// - one `UPSTREAM-001` finding at each of the three rows;
/// - the row that the stand-in covers by a test of the tool, at line 5, is
///   none.
#[test]
fn a_row_marked_covered_that_names_no_test_is_a_finding_at_the_row() {
    let (run, printed, exited, fake) =
        replayed(include_str!("cases/upstream/covered-names-no-test.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert!(fake.ran(SCANS));
    assert_eq!(
        heads(&run.out),
        [
            "[UPSTREAM-001] upstream/ledger.toml:6",
            "[UPSTREAM-001] upstream/ledger.toml:8",
            "[UPSTREAM-001] upstream/ledger.toml:12",
        ]
    );
}

/// A row gone back to `not yet covered` is a finding at the row.
///
/// Scenario: the row at line 5, covered at `main`, and the row at line 7,
/// which did not apply at `main`, are both written `not yet covered`.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the stage starts ast-grep on its own copies, with its own configuration;
/// - one `UPSTREAM-001` finding at each of the two rows.
#[test]
fn a_row_gone_back_to_not_yet_covered_is_a_finding_at_the_row() {
    let (run, printed, exited, fake) = replayed(include_str!("cases/upstream/row-went-back.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert!(fake.ran(SCANS));
    assert_eq!(
        heads(&run.out),
        [
            "[UPSTREAM-001] upstream/ledger.toml:5",
            "[UPSTREAM-001] upstream/ledger.toml:7",
        ]
    );
}

/// A row removed while its copy holds its test is a finding at the test.
///
/// Scenario: the row of `test_finds_descendants`, a parametrised test at
/// line 12 of its file, leaves the ledger.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the stage starts ast-grep on its own copies, with its own configuration;
/// - one `UPSTREAM-001` finding, at line 12 of the copy's file, which says
///   that the change removes the row.
#[test]
fn a_row_removed_while_its_copy_holds_its_test_is_a_finding_at_the_test() {
    let case = include_str!("cases/upstream/row-removed.txt");

    let (run, printed, exited, fake) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert!(fake.ran(SCANS));
    assert_eq!(
        heads(&run.out),
        ["[UPSTREAM-001] upstream/grimp/tests/test_graph.py:12"]
    );
    assert!(recorded(case).printed[0].contains(
        "The change removes the row of the upstream test function `test_finds_descendants`"
    ));
}

/// A file of a copy changed without its pin is a finding at the file.
///
/// Scenario: a file of data of `grimp` is edited and the test file of
/// `import-linter` is removed; the change touches no pin.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the stage starts ast-grep on its own copies, with its own configuration;
/// - one `UPSTREAM-001` finding at each of the two files;
/// - one at each of the two rows of `import-linter`, at lines 12 and 13,
///   which name tests that the copy no longer holds.
#[test]
fn a_file_of_a_copy_changed_without_its_pin_is_a_finding_at_the_file() {
    let (run, printed, exited, fake) = replayed(include_str!("cases/upstream/copy-changed.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert!(fake.ran(SCANS));
    assert_eq!(
        heads(&run.out),
        [
            "[UPSTREAM-001] upstream/grimp/tests/assets/graph.json:1",
            "[UPSTREAM-001] upstream/import-linter/tests/unit/test_contracts.py:1",
            "[UPSTREAM-001] upstream/ledger.toml:12",
            "[UPSTREAM-001] upstream/ledger.toml:13",
        ]
    );
}

/// A malformed pin is a finding at its faulty line, and a copy with no pin
/// one at the pin's place.
///
/// Scenario: the pin of `grimp` states an abbreviated commit at line 5 and,
/// at line 6, a key that a pin does not hold; the pin of `import-linter` is
/// removed.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the stage starts ast-grep on its own copies, with its own configuration;
/// - one `UPSTREAM-001` finding at each of the two lines of the first pin;
/// - one at the first line of the pin that is gone.
#[test]
fn a_malformed_pin_is_a_finding_at_its_faulty_line() {
    let (run, printed, exited, fake) = replayed(include_str!("cases/upstream/pin-malformed.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert!(fake.ran(SCANS));
    assert_eq!(
        heads(&run.out),
        [
            "[UPSTREAM-001] upstream/grimp/PIN.toml:5",
            "[UPSTREAM-001] upstream/grimp/PIN.toml:6",
            "[UPSTREAM-001] upstream/import-linter/PIN.toml:1",
        ]
    );
}

/// A copy that holds a file its pin leaves out is a finding at the pin's
/// entry.
///
/// Scenario: the pin of `grimp` moves, and the copy gains the file that the
/// pin's one entry of `omitted`, at line 7, leaves out.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the stage starts ast-grep on its own copies, with its own configuration;
/// - one `UPSTREAM-001` finding, at line 7 of the pin.
#[test]
fn a_copy_that_holds_a_file_its_pin_leaves_out_is_a_finding_at_the_entry() {
    let (run, printed, exited, fake) = replayed(include_str!("cases/upstream/omitted-held.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert!(fake.ran(SCANS));
    assert_eq!(
        heads(&run.out),
        ["[UPSTREAM-001] upstream/grimp/PIN.toml:7"]
    );
}

/// A row added as `not yet covered` without its pin is a finding at the row.
///
/// Scenario: the base holds no row for one test of `grimp`; the change adds
/// it at line 5, not yet covered, and the pin of `grimp` stays.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the stage starts ast-grep on its own copies, with its own configuration;
/// - one `UPSTREAM-001` finding, at line 5 of the ledger.
#[test]
fn a_row_added_as_not_yet_covered_without_its_pin_is_a_finding_at_the_row() {
    let (run, printed, exited, fake) = replayed(include_str!("cases/upstream/row-added.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert!(fake.ran(SCANS));
    assert_eq!(heads(&run.out), ["[UPSTREAM-001] upstream/ledger.toml:5"]);
}

/// A pin that is touched and not moved unlocks nothing of its copy.
///
/// Scenario: the pin of `grimp` gains one comment line, its `commit` as it
/// was, and an assertion of one upstream test is weakened in the copy.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the stage starts ast-grep on its own copies, with its own configuration;
/// - one `UPSTREAM-001` finding, at the edited file, which says that the
///   change does not move the pin to another commit.
#[test]
fn a_pin_that_is_touched_and_not_moved_unlocks_nothing_of_its_copy() {
    let case = include_str!("cases/upstream/pin-touched.txt");

    let (run, printed, exited, fake) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert!(fake.ran(SCANS));
    assert_eq!(
        heads(&run.out),
        ["[UPSTREAM-001] upstream/grimp/tests/test_graph.py:1"]
    );
    assert!(
        recorded(case).printed[0].contains(
            "does not move the copy's pin, `upstream/grimp/PIN.toml`, to another commit."
        )
    );
}

/// A pin that is touched and not moved lets no row arrive not yet covered.
///
/// Scenario: the base holds no row for one test of `grimp`; the change adds
/// it at line 5, not yet covered, and the pin of `grimp` gains one comment
/// line, its `commit` as it was.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the stage starts ast-grep on its own copies, with its own configuration;
/// - one `UPSTREAM-001` finding, at line 5 of the ledger.
#[test]
fn a_pin_that_is_touched_and_not_moved_lets_no_row_arrive_not_yet_covered() {
    let (run, printed, exited, fake) =
        replayed(include_str!("cases/upstream/pin-touched-row-added.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert!(fake.ran(SCANS));
    assert_eq!(heads(&run.out), ["[UPSTREAM-001] upstream/ledger.toml:5"]);
}

/// An entry that `omitted` gains lets its one file leave the copy.
///
/// Scenario: the pin of `grimp`, its `commit` as it was, gains an entry of
/// `omitted` for one file of data, and that file is deleted from the copy.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: clean;
/// - the stage starts ast-grep on its own copies, with its own configuration;
/// - no finding.
#[test]
fn an_entry_that_omitted_gains_lets_its_one_file_leave_the_copy() {
    let (run, printed, exited, fake) = replayed(include_str!("cases/upstream/omitted-added.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.exit.code(), exited);
    assert!(fake.ran(SCANS));
    assert_eq!(heads(&run.out), NONE);
}

/// An entry that `omitted` gains lets no other file leave.
///
/// Scenario: the same change, which also deletes `tests/__init__.py`, a
/// file that no entry names.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the stage starts ast-grep on its own copies, with its own configuration;
/// - one `UPSTREAM-001` finding, at the other file;
/// - none at the file that the entry names.
#[test]
fn an_entry_that_omitted_gains_lets_no_other_file_leave() {
    let (run, printed, exited, fake) =
        replayed(include_str!("cases/upstream/omitted-added-and-more.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert!(fake.ran(SCANS));
    assert_eq!(
        heads(&run.out),
        ["[UPSTREAM-001] upstream/grimp/tests/__init__.py:1"]
    );
}

/// An entry that `omitted` loses lets its one file come to the copy.
///
/// Scenario: the pin of `grimp`, its `commit` as it was, loses its one entry
/// of `omitted`, and the file that the entry named is added to the copy.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: clean;
/// - the stage starts ast-grep on its own copies, with its own configuration;
/// - no finding.
#[test]
fn an_entry_that_omitted_loses_lets_its_one_file_come_to_the_copy() {
    let (run, printed, exited, fake) = replayed(include_str!("cases/upstream/omitted-removed.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.exit.code(), exited);
    assert!(fake.ran(SCANS));
    assert_eq!(heads(&run.out), NONE);
}

/// A pin changed in what its `commit` does not admit is a finding at the
/// key.
///
/// Scenario: the pin of `grimp` names another `repository`, at line 3, and
/// another `tag`, at line 4, its `commit` as it was; the pin of
/// `import-linter` moves its `commit`, at line 5, and leaves its `tag`.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the stage starts ast-grep on its own copies, with its own configuration;
/// - one `UPSTREAM-001` finding at each of the three lines;
/// - the first names `repository`, the second `tag`, and the third says
///   that the `commit` moved under a `tag` that stands.
#[test]
fn a_pin_changed_in_what_its_commit_does_not_admit_is_a_finding_at_the_key() {
    let case = include_str!("cases/upstream/pin-keys-changed.txt");

    let (run, printed, exited, fake) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert!(fake.ran(SCANS));
    assert_eq!(
        heads(&run.out),
        [
            "[UPSTREAM-001] upstream/grimp/PIN.toml:3",
            "[UPSTREAM-001] upstream/grimp/PIN.toml:4",
            "[UPSTREAM-001] upstream/import-linter/PIN.toml:5",
        ]
    );
    let printed = recorded(case).printed;
    assert!(printed[0].contains("changes the pin's `repository` from"));
    assert!(printed[1].contains("changes the pin's `tag` from `v1.0` to `v1.1`"));
    assert!(printed[2].contains("moves the pin's `commit` and leaves its `tag` at `v2.0`"));
}
