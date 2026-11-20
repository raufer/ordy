// SPDX-License-Identifier: MIT OR Apache-2.0
//! The sizes through the list, as recorded cases on the tree's own layout:
//! a file past its lines that the list holds is not reported, and its entry
//! is stale once the file shrinks.

use super::{NONE, recorded, replayed};

/// A file past its lines is `STRUCT-001`, with no row for it.
///
/// Scenario: a branch plants in a crate a file of 522 lines, and adds no
/// row to the list.
///
/// Expected behavior:
/// - one `STRUCT-001` finding at the file's line 501, which states that the
///   file holds 522 lines.
#[test]
fn a_file_past_its_lines_is_struct_001_with_no_row_for_it() {
    let case = include_str!("../cases/known/sizes-unlisted.txt");

    assert_eq!(
        replayed(case),
        ["[STRUCT-001] crates/formats/src/long.rs:501"]
    );
    assert!(
        recorded(case)
            .run()
            .out
            .iter()
            .all(|line| line.contains("The file holds 522 lines, and a file holds at most 500."))
    );
}

/// A file past its lines that the list holds is not reported.
///
/// Scenario: the same branch, which also adds the row of the file under
/// `STRUCT-001`, with the size that the file holds, and whose commit
/// carries the `Known-Finding` trailer that names the row.
///
/// Expected behavior:
/// - no finding: the list holds the one of the sizes, and the trailer
///   admits the row.
#[test]
fn a_file_past_its_lines_that_the_list_holds_is_not_reported() {
    assert_eq!(
        replayed(include_str!("../cases/known/sizes-listed.txt")),
        NONE
    );
}

/// An entry of the sizes is stale once its file shrinks.
///
/// Scenario: the base holds the file of 522 lines and its row; a branch
/// shrinks the file to 102 lines and keeps the row.
///
/// Expected behavior:
/// - one `[known]` finding at the row, which says that the entry matches no
///   finding of `sizes`.
#[test]
fn an_entry_of_the_sizes_is_stale_once_its_file_shrinks() {
    let case = include_str!("../cases/known/sizes-stale.txt");

    assert_eq!(replayed(case), ["[known] known.toml:10"]);
    assert!(recorded(case).run().out.iter().all(|line| line.contains(
        "The entry `STRUCT-001 \"crates/formats/src/long.rs\"` matches no finding of `sizes`, so the finding it records is gone."
    )));
}
