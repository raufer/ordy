// SPDX-License-Identifier: MIT OR Apache-2.0
//! The recorded cases of `cases/changelog/`, each run again on the fake
//! machine and held to what its real run printed.

use xtask::finding::Exit;

use super::case::{ran, replayed};
use crate::fake::heads;

/// Seven faulty files under `changes/` are seven findings, one at each
/// fault's line.
///
/// Scenario: the change adds seven files under `changes/`, each with one
/// fault: a name with upper-case letters; no `breaks`; a surface named
/// twice, at line 4; a `text` of two lines, at line 5; a key `behaviour`, at
/// line 4; a surface that the table does not hold, at line 4; and a kind
/// that is none of the six, at line 2. No file of a surface is touched.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the stage's note says that it ran, with as many findings as the run
///   printed, and no failed tool;
/// - seven `CHANGE-001` findings, one for each file, at those
///   lines, and at line 1 for the name and for the missing key.
#[test]
fn seven_faulty_files_under_changes_are_seven_findings_one_at_each_fault_s_line() {
    let (run, printed, exited) = replayed(include_str!("../cases/changelog/form.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert!(ran(&run, printed.len()), "{:?}", run.err);
    assert_eq!(
        heads(&run.out),
        [
            "[CHANGE-001] changes/Upper-Case.toml:1",
            "[CHANGE-001] changes/missing-key.toml:1",
            "[CHANGE-001] changes/named-twice.toml:4",
            "[CHANGE-001] changes/two-lines.toml:5",
            "[CHANGE-001] changes/unknown-key.toml:4",
            "[CHANGE-001] changes/unknown-surface.toml:4",
            "[CHANGE-001] changes/wrong-kind.toml:2",
        ]
    );
}

/// A surface's file altered or removed, with no file that answers, is a
/// finding at the file, and a blank line in a waiting file answers nothing.
///
/// Scenario: the change alters the schema of the line and deletes one
/// golden of the JSON output. A file that names `output.v1` waits under
/// `changes/`, and the change adds a blank line to it, which alters nothing
/// of what it says; no file is added.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the stage's note says that it ran, with as many findings as the run
///   printed, and no failed tool;
/// - two `CHANGE-002` findings, one at the deleted golden and one
///   at the schema.
#[test]
fn a_surface_s_file_altered_or_removed_with_no_file_that_answers_is_a_finding_at_the_file() {
    let (run, printed, exited) = replayed(include_str!("../cases/changelog/altered.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert!(ran(&run, printed.len()), "{:?}", run.err);
    assert_eq!(
        heads(&run.out),
        [
            "[CHANGE-002] crates/faces/cli/tests/it/goldens/json/bare.json:1",
            "[CHANGE-002] crates/formats/schemas/output.v1.json:1",
        ]
    );
}

/// A waiting file renamed answers nothing, and the name that it left is a
/// finding.
///
/// Scenario: the change alters the schema of the line, and moves the file
/// that waits for `output.v1` under `changes/` to another name, with its
/// words as they were.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the stage's note says that it ran, with as many findings as the run
///   printed, and no failed tool;
/// - two `CHANGE-002` findings: one at the name that the file
///   left, and one at the schema, for which nothing answers.
#[test]
fn a_waiting_file_renamed_answers_nothing_and_the_name_that_it_left_is_a_finding() {
    let (run, printed, exited) = replayed(include_str!("../cases/changelog/renamed.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert!(ran(&run, printed.len()), "{:?}", run.err);
    assert_eq!(
        heads(&run.out),
        [
            "[CHANGE-002] changes/output-line.toml:1",
            "[CHANGE-002] crates/formats/schemas/output.v1.json:1",
        ]
    );
}

/// A change that brings what it owes, and adds a file under a row that
/// stands, prints nothing.
///
/// Scenario: the control. The change alters the registry's data and adds a
/// file that names `registry.v1`; it alters the schema of the line and
/// rewrites the text of the file that waits for `output.v1`; it adds a
/// golden of the JSON output under the path of the row that stands; and it
/// alters a golden of the rendering for a person, which states no surface.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: clean;
/// - the stage's note says that it ran, with as many findings as the run
///   printed, and no failed tool;
/// - no finding.
#[test]
fn a_change_that_brings_what_it_owes_and_adds_a_file_under_a_row_that_stands_prints_nothing() {
    let (run, printed, exited) = replayed(include_str!("../cases/changelog/control.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.exit.code(), exited);
    assert!(ran(&run, printed.len()), "{:?}", run.err);
    assert_eq!(heads(&run.out), [""; 0]);
}

/// A file with the ending of a surface's file, added beside it and named by
/// no row, is a finding at the file.
///
/// Scenario: the change adds a second schema of the line beside the first.
/// No row of the table names it.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the stage's note says that it ran, with as many findings as the run
///   printed, and no failed tool;
/// - one `[surfaces]` finding, at the added schema.
#[test]
fn a_file_with_a_surface_s_ending_added_beside_it_and_named_by_no_row_is_a_finding() {
    let (run, printed, exited) = replayed(include_str!("../cases/changelog/unnamed.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert!(ran(&run, printed.len()), "{:?}", run.err);
    assert_eq!(
        heads(&run.out),
        ["[surfaces] crates/formats/schemas/output.v2.json:1"]
    );
}

/// A folder that held no surface's file is outside the census: a golden
/// added under the goldens' folder, or in one beside it, prints nothing.
///
/// Scenario: the limit of the census. The change adds a golden of the JSON
/// output in a folder under the goldens', and another in a folder beside
/// the goldens'. Neither folder held a surface's file, and no row names
/// either.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: clean;
/// - the stage's note says that it ran, with as many findings as the run
///   printed, and no failed tool;
/// - no finding: such a folder is a review's to see.
#[test]
fn a_folder_that_held_no_surface_s_file_is_outside_the_census() {
    let (run, printed, exited) = replayed(include_str!("../cases/changelog/beside.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.exit.code(), exited);
    assert!(ran(&run, printed.len()), "{:?}", run.err);
    assert_eq!(heads(&run.out), [""; 0]);
}

/// A row added with no file of the kind `added` is a finding at the row.
///
/// Scenario: the change adds a second schema of the line, and a row to the
/// table that names it, `output.v2`, at line 39. It brings no file under
/// `changes/`.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the stage's note says that it ran, with as many findings as the run
///   printed, and no failed tool;
/// - one `CHANGE-002` finding, at the row's line in the table.
#[test]
fn a_row_added_with_no_file_of_the_kind_added_is_a_finding_at_the_row() {
    let (run, printed, exited) = replayed(include_str!("../cases/changelog/row-added.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert!(ran(&run, printed.len()), "{:?}", run.err);
    assert_eq!(
        heads(&run.out),
        ["[CHANGE-002] tools/xtask/surfaces.toml:39"]
    );
}

/// A row removed whose file stays in the tree is a finding at the file, and
/// the row's own waiting file of the kind `added` goes with it.
///
/// Scenario: the change takes the row `output.v1` out of the table, and
/// deletes the file of the kind `added` that waited for that surface alone
/// under `changes/`. It alters the schema that the row named, which stays
/// in the tree.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the stage's note says that it ran, with as many findings as the run
///   printed, and no failed tool;
/// - one `[surfaces]` finding, at the schema that lost its row:
///   the deleted file and the row removed are no finding, since nothing was
///   released under that name.
#[test]
fn a_row_removed_whose_file_stays_in_the_tree_is_a_finding_at_the_file() {
    let (run, printed, exited) = replayed(include_str!("../cases/changelog/row-removed.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert!(ran(&run, printed.len()), "{:?}", run.err);
    assert_eq!(
        heads(&run.out),
        ["[surfaces] crates/formats/schemas/output.v1.json:1"]
    );
}

/// A surface removed before any release, with its file and its waiting
/// file of the kind `added`, owes nothing.
///
/// Scenario: the control of a removal. At the base the table holds a row
/// `records.v1`, which no release held: its file of the kind `added` waits
/// under `changes/` and names it alone. The change takes the row out of the
/// table, deletes its schema, and deletes the waiting file. It brings no
/// file of the kind `removed`.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: clean;
/// - the stage's note says that it ran, with as many findings as the run
///   printed, and no failed tool;
/// - no finding.
#[test]
fn a_surface_removed_before_any_release_with_its_waiting_file_owes_nothing() {
    let (run, printed, exited) = replayed(include_str!("../cases/changelog/unreleased.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.exit.code(), exited);
    assert!(ran(&run, printed.len()), "{:?}", run.err);
    assert_eq!(heads(&run.out), [""; 0]);
}

/// A waiting file that also names a surface that stays is rewritten, and
/// the change then owes nothing.
///
/// Scenario: at the base, the file of the kind `added` that waits for
/// `records.v1` also names `output.v1`. The change takes the row
/// `records.v1` out of the table, deletes its schema, and rewrites the
/// waiting file to name `output.v1` alone, with another text.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: clean;
/// - the stage's note says that it ran, with as many findings as the run
///   printed, and no failed tool;
/// - no finding.
#[test]
fn a_waiting_file_that_also_names_a_surface_that_stays_is_rewritten() {
    let (run, printed, exited) = replayed(include_str!("../cases/changelog/shared-rewritten.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.exit.code(), exited);
    assert!(ran(&run, printed.len()), "{:?}", run.err);
    assert_eq!(heads(&run.out), [""; 0]);
}

/// A waiting file that also names a surface that stays is a finding when
/// the change removes it.
///
/// Scenario: at the base, the file of the kind `added` that waits for
/// `records.v1` also names `output.v1`. The change takes the row
/// `records.v1` out of the table, deletes its schema, and deletes the
/// waiting file.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the stage's note says that it ran, with as many findings as the run
///   printed, and no failed tool;
/// - one `CHANGE-002` finding, at the deleted file.
#[test]
fn a_waiting_file_that_also_names_a_surface_that_stays_is_a_finding_when_removed() {
    let (run, printed, exited) = replayed(include_str!("../cases/changelog/shared-removed.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert!(ran(&run, printed.len()), "{:?}", run.err);
    assert_eq!(heads(&run.out), ["[CHANGE-002] changes/records.toml:1"]);
}

/// A waiting file removed while its surface stays is a finding at the file.
///
/// Scenario: the plain case. The change deletes the file that waits for
/// `output.v1` under `changes/`, and touches nothing else: the row stays.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the stage's note says that it ran, with as many findings as the run
///   printed, and no failed tool;
/// - one `CHANGE-002` finding, at the deleted file.
#[test]
fn a_waiting_file_removed_while_its_surface_stays_is_a_finding_at_the_file() {
    let (run, printed, exited) = replayed(include_str!("../cases/changelog/waiting-removed.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert!(ran(&run, printed.len()), "{:?}", run.err);
    assert_eq!(heads(&run.out), ["[CHANGE-002] changes/output-line.toml:1"]);
}

/// A row whose path is rewritten to name nothing is a finding at the path,
/// the file that it named is one, and the row owes a file for its surface.
///
/// Scenario: the change rewrites the path of the row `output.v1`, which is
/// at line 22 of the table with its path at line 25, to a schema that the
/// tree does not hold. The schema that the row named stays in the tree, and
/// no row names it. The change brings no file under `changes/`.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the stage's note says that it ran, with as many findings as the run
///   printed, and no failed tool;
/// - three findings: a `[surfaces]` at the schema that lost its
///   row, a `CHANGE-002` at the row, whose `files` the change alters, and a
///   `[surfaces]` at the path's line in the table.
#[test]
fn a_row_whose_path_is_rewritten_to_name_nothing_is_a_finding_at_the_path() {
    let (run, printed, exited) = replayed(include_str!("../cases/changelog/narrowed.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert!(ran(&run, printed.len()), "{:?}", run.err);
    assert_eq!(
        heads(&run.out),
        [
            "[surfaces] crates/formats/schemas/output.v1.json:1",
            "[CHANGE-002] tools/xtask/surfaces.toml:22",
            "[surfaces] tools/xtask/surfaces.toml:25",
        ]
    );
}

/// A surface's file that git's index holds as a link is a finding at the
/// file.
///
/// Scenario: the change replaces the schema of the line by a link to the
/// schema beside it, staged in git's index, and brings no file.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the stage's note says that it ran, with as many findings as the run
///   printed, and no failed tool;
/// - two findings at the schema: a `CHANGE-002`, since the change
///   alters the file, and a `[surfaces]`, since it is a link.
#[test]
fn a_surface_s_file_that_git_s_index_holds_as_a_link_is_a_finding_at_the_file() {
    let (run, printed, exited) = replayed(include_str!("../cases/changelog/link.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert!(ran(&run, printed.len()), "{:?}", run.err);
    assert_eq!(
        heads(&run.out),
        [
            "[CHANGE-002] crates/formats/schemas/output.v1.json:1",
            "[surfaces] crates/formats/schemas/output.v1.json:1",
        ]
    );
}

/// A row that stands and gains a path owes a file that names its surface.
///
/// Scenario: the change adds a second schema of the line beside the first,
/// and appends its path to the `files` of the row `output.v1`, which is at
/// line 22 of the table. It brings no file under `changes/`.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the stage's note says that it ran, with as many findings as the run
///   printed, and no failed tool;
/// - one `CHANGE-002` finding, at the row's line in the table.
#[test]
fn a_row_that_stands_and_gains_a_path_owes_a_file_that_names_its_surface() {
    let (run, printed, exited) = replayed(include_str!("../cases/changelog/repointed.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert!(ran(&run, printed.len()), "{:?}", run.err);
    assert_eq!(
        heads(&run.out),
        ["[CHANGE-002] tools/xtask/surfaces.toml:22"]
    );
}

/// A waiting file respaced and recased, and a copy of it under another
/// name, answer nothing.
///
/// Scenario: the change alters the schema of the line. In the file that
/// waits for `output.v1` under `changes/` it doubles one space of the text
/// and puts its first letter in lower case; and it adds a second file,
/// which says, byte for byte, what the waiting file said.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the stage's note says that it ran, with as many findings as the run
///   printed, and no failed tool;
/// - one `CHANGE-002` finding, at the schema.
#[test]
fn a_waiting_file_respaced_and_recased_and_a_copy_of_it_answer_nothing() {
    let (run, printed, exited) = replayed(include_str!("../cases/changelog/same-words.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert!(ran(&run, printed.len()), "{:?}", run.err);
    assert_eq!(
        heads(&run.out),
        ["[CHANGE-002] crates/formats/schemas/output.v1.json:1"]
    );
}

/// A folder on the path of a surface's files that git's index holds as a
/// link is a finding at the folder.
///
/// Scenario: the change moves the folder of the goldens of the JSON output
/// to another name, and puts a link to it at the folder's own path, staged
/// in git's index. It brings a file that names `importa describe`, whose
/// files left their paths.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the stage's note says that it ran, with as many findings as the run
///   printed, and no failed tool;
/// - one `[surfaces]` finding, at the folder that is a link.
#[test]
fn a_folder_on_the_path_of_a_surface_s_files_that_is_a_link_is_a_finding_at_the_folder() {
    let (run, printed, exited) = replayed(include_str!("../cases/changelog/folder-link.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert!(ran(&run, printed.len()), "{:?}", run.err);
    assert_eq!(
        heads(&run.out),
        ["[surfaces] crates/faces/cli/tests/it/goldens/json:1"]
    );
}
