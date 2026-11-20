// SPDX-License-Identifier: MIT OR Apache-2.0
//! The recorded cases of `cases/changelog/`, each run again on the fake
//! machine and held to what its real run printed.

use super::replayed;

/// Six faulty files under `changes/` are six findings, one at each fault's
/// line.
///
/// Scenario: the change adds six files under `changes/`, each with one
/// fault: a name with upper-case letters; no `breaks`; a `text` of two
/// lines, at line 5; a key `behaviour`, at line 4; a surface that the table
/// does not hold, at line 4; and a kind that is none of the six, at line 2.
/// No file of a surface is touched.
///
/// Expected behavior:
/// - the lines are those that the real run printed, with the exit of
///   findings, and the stage ran;
/// - they are six `CHANGE-001` findings, one for each file, at those lines,
///   and at line 1 for the name and for the missing key.
#[test]
fn six_faulty_files_under_changes_are_six_findings_one_at_each_fault_s_line() {
    assert_eq!(
        replayed(include_str!("../cases/changelog/form.txt")),
        [
            "[CHANGE-001] changes/Upper-Case.toml:1",
            "[CHANGE-001] changes/missing-key.toml:1",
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
/// - the lines are those that the real run printed, with the exit of
///   findings, and the stage ran;
/// - they are two `CHANGE-002` findings, one at the deleted golden and one
///   at the schema.
#[test]
fn a_surface_s_file_altered_or_removed_with_no_file_that_answers_is_a_finding_at_the_file() {
    assert_eq!(
        replayed(include_str!("../cases/changelog/altered.txt")),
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
/// - the lines are those that the real run printed, with the exit of
///   findings, and the stage ran;
/// - they are two `CHANGE-002` findings: one at the name that the file
///   left, and one at the schema, for which nothing answers.
#[test]
fn a_waiting_file_renamed_answers_nothing_and_the_name_that_it_left_is_a_finding() {
    assert_eq!(
        replayed(include_str!("../cases/changelog/renamed.txt")),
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
/// - the run prints nothing and exits clean, as the real one did, and the
///   stage ran.
#[test]
fn a_change_that_brings_what_it_owes_and_adds_a_file_under_a_row_that_stands_prints_nothing() {
    assert_eq!(
        replayed(include_str!("../cases/changelog/control.txt")),
        [""; 0]
    );
}

/// A file of a surface's kind that no row names is a finding at the file.
///
/// Scenario: the change adds a second schema of the line beside the first,
/// and a golden of the JSON output in a folder under the goldens'. No row
/// of the table names either.
///
/// Expected behavior:
/// - the lines are those that the real run printed, with the exit of
///   findings, and the stage ran;
/// - they are two `[surfaces]` findings, one at each added file.
#[test]
fn a_file_of_a_surface_s_kind_that_no_row_names_is_a_finding_at_the_file() {
    assert_eq!(
        replayed(include_str!("../cases/changelog/unnamed.txt")),
        [
            "[surfaces] crates/faces/cli/tests/it/goldens/json/v2/tree.json:1",
            "[surfaces] crates/formats/schemas/output.v2.json:1",
        ]
    );
}

/// A row added with no file of the kind `added` is a finding at the row.
///
/// Scenario: the change adds a second schema of the line, and a row to the
/// table that names it, `output.v2`, at line 38. It brings no file under
/// `changes/`.
///
/// Expected behavior:
/// - the lines are those that the real run printed, with the exit of
///   findings, and the stage ran;
/// - they are one `CHANGE-002` finding, at the row's line in the table.
#[test]
fn a_row_added_with_no_file_of_the_kind_added_is_a_finding_at_the_row() {
    assert_eq!(
        replayed(include_str!("../cases/changelog/row-added.txt")),
        ["[CHANGE-002] tools/xtask/surfaces.toml:38"]
    );
}

/// A row removed with the file that waited for it is three findings.
///
/// Scenario: the change takes the row `output.v1` out of the table, deletes
/// the file that waited for that surface under `changes/`, and alters the
/// schema that the row named, which stays in the tree.
///
/// Expected behavior:
/// - the lines are those that the real run printed, with the exit of
///   findings, and the stage ran;
/// - they are a `CHANGE-002` finding at the deleted file, a `[surfaces]`
///   finding at the schema that lost its row, and a `CHANGE-002` finding at
///   the table's first line, for the surface that left it.
#[test]
fn a_row_removed_with_the_file_that_waited_for_it_is_three_findings() {
    assert_eq!(
        replayed(include_str!("../cases/changelog/row-removed.txt")),
        [
            "[CHANGE-002] changes/output-line.toml:1",
            "[surfaces] crates/formats/schemas/output.v1.json:1",
            "[CHANGE-002] tools/xtask/surfaces.toml:1",
        ]
    );
}

/// A row whose path is rewritten to name nothing is a finding at the path,
/// and the file that it named is one too.
///
/// Scenario: the change rewrites the path of the row `output.v1`, at line
/// 24 of the table, to a schema that the tree does not hold. The schema
/// that the row named stays in the tree, and no row names it.
///
/// Expected behavior:
/// - the lines are those that the real run printed, with the exit of
///   findings, and the stage ran;
/// - they are two `[surfaces]` findings: one at the schema that lost its
///   row, and one at the path's line in the table.
#[test]
fn a_row_whose_path_is_rewritten_to_name_nothing_is_a_finding_at_the_path() {
    assert_eq!(
        replayed(include_str!("../cases/changelog/narrowed.txt")),
        [
            "[surfaces] crates/formats/schemas/output.v1.json:1",
            "[surfaces] tools/xtask/surfaces.toml:24",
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
/// - the lines are those that the real run printed, with the exit of
///   findings, and the stage ran;
/// - they are two findings at the schema: a `CHANGE-002`, since the change
///   alters the file, and a `[surfaces]`, since it is a link.
#[test]
fn a_surface_s_file_that_git_s_index_holds_as_a_link_is_a_finding_at_the_file() {
    assert_eq!(
        replayed(include_str!("../cases/changelog/link.txt")),
        [
            "[CHANGE-002] crates/formats/schemas/output.v1.json:1",
            "[surfaces] crates/formats/schemas/output.v1.json:1",
        ]
    );
}
