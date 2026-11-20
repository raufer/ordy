// SPDX-License-Identifier: MIT OR Apache-2.0
//! The edges of what `TEST-016` reads, as recorded cases: a file of `mod`
//! lines deleted, a root of tests renamed, a file that does not parse, the
//! words that the copies spell otherwise, a skip given its reason, and the
//! place that a fix leaves for a reason.

use crate::known::{NONE, recorded, replayed};

/// The files of the findings of a case, each once, in their order.
fn files(heads: &[String]) -> Vec<&str> {
    let mut files: Vec<&str> = heads
        .iter()
        .filter_map(|head| head.strip_prefix("[TEST-016] "))
        .filter_map(|place| place.rsplit_once(':'))
        .map(|(file, _)| file)
        .collect();
    files.dedup();
    files
}

/// A file of `mod` lines deleted with the line that declares it takes the
/// tests of every file it declared.
///
/// Scenario: on the tree's own layout, a branch deletes
/// `crates/formats/src/output/tests/mod.rs`, which declares four files of
/// tests, and removes `mod tests;` from `output/mod.rs`; it touches none of
/// the four files, which hold 28 tests.
///
/// Expected behavior:
/// - one `TEST-016` finding for each of the 28 tests, at its own file;
/// - each names the deleted file and the `mod` line that it held.
#[test]
fn a_file_of_mod_lines_deleted_takes_the_tests_of_every_file_it_declared() {
    let case = include_str!("../cases/known/mod-file-deleted.txt");

    let heads = replayed(case);

    assert_eq!(heads.len(), 28);
    assert_eq!(
        files(&heads),
        [
            "crates/formats/src/output/tests/line.rs",
            "crates/formats/src/output/tests/read.rs",
            "crates/formats/src/output/tests/registry.rs",
            "crates/formats/src/output/tests/schema.rs",
        ]
    );
    assert!(
        recorded(case)
            .run()
            .out
            .iter()
            .all(|line| line.contains(
                "The change deletes `crates/formats/src/output/tests/mod.rs`, which declares `mod "
            ) && line.contains("of this file may not be compiled"))
    );
}

/// A `mod.rs` renamed to the file of its folder's name keeps the files it
/// declares.
///
/// Scenario: on the tree's own layout, a branch renames
/// `crates/formats/src/output/tests/mod.rs` to `output/tests.rs`, and
/// touches neither the file that declares it nor the four files that it
/// declares.
///
/// Expected behavior:
/// - no finding: the added file takes the place of the deleted one, and
///   declares the same four files.
#[test]
fn a_mod_rs_renamed_to_the_file_of_its_folder_s_name_keeps_the_files_it_declares() {
    assert_eq!(
        replayed(include_str!("../cases/known/mod-file-renamed.txt")),
        NONE
    );
}

/// A root of tests renamed out of its place takes the tests of every file
/// it declared.
///
/// Scenario: on the tree's own layout, a branch renames
/// `crates/faces/cli/tests/it/main.rs` to `renamed.rs` beside it, which is
/// no target by its place; the files that it declares, untouched, hold 19
/// tests.
///
/// Expected behavior:
/// - one `TEST-016` finding for each of the 19 tests, at its own file;
/// - each names the root that the change deletes.
#[test]
fn a_root_of_tests_renamed_takes_the_tests_of_every_file_it_declared() {
    let case = include_str!("../cases/known/root-renamed.txt");

    let heads = replayed(case);

    assert_eq!(heads.len(), 19);
    assert_eq!(
        files(&heads),
        [
            "crates/faces/cli/tests/it/census.rs",
            "crates/faces/cli/tests/it/goldens.rs",
            "crates/faces/cli/tests/it/planted.rs",
        ]
    );
    assert!(recorded(case).run().out.iter().all(|line| {
        line.contains(
            "The change deletes `crates/faces/cli/tests/it/main.rs`, which declares `mod ",
        )
    }));
}

/// A file that does not parse is compared as far as it is read, and is no
/// failed tool.
///
/// Scenario: a branch leaves a bracket open between two tests of a planted
/// file, and removes a third test.
///
/// Expected behavior:
/// - the removed test is one `TEST-016` finding, and no tool fails;
/// - the two tests that stand are no finding.
#[test]
fn a_file_that_does_not_parse_is_compared_as_far_as_it_is_read() {
    assert_eq!(
        replayed(include_str!("../cases/known/reader-unparsed.txt")),
        ["[TEST-016] planted/three.rs:1"]
    );
}

/// A path and a skip that hold ast-grep's own word are read as the file
/// spells them.
///
/// Scenario: a branch removes `mod quiet;`, declared under
/// `#[path = "ast-grep-ignore.rs"]`, and changes the feature that a test
/// stands under from `ast-grep-ign0re` to `ast-grep-ignore`.
///
/// Expected behavior:
/// - the test of `ast-grep-ignore.rs` is one finding: its file is found
///   under its own name;
/// - the test under the feature is one finding, which names the skip as the
///   file spells it.
#[test]
fn a_path_and_a_skip_that_hold_ast_grep_s_own_word_are_read_as_the_file_spells_them() {
    let case = include_str!("../cases/known/reader-respelt.txt");

    assert_eq!(
        replayed(case),
        [
            "[TEST-016] planted/ast-grep-ignore.rs:5",
            "[TEST-016] planted/root.rs:7"
        ]
    );
    assert!(recorded(case).run().out.iter().any(|line| line.contains(
        r#"The change puts the test `under_a_feature` under `#[cfg(feature = "ast-grep-ignore")]`, so it may not run"#
    )));
}

/// A skip given its reason is the skip that it was.
///
/// Scenario: a branch changes the `#[ignore]` of a planted test to
/// `#[ignore = "slow on a laptop"]`.
///
/// Expected behavior:
/// - no finding: the test was skipped already.
#[test]
fn a_skip_given_its_reason_is_the_skip_that_it_was() {
    assert_eq!(
        replayed(include_str!("../cases/known/test-ignore-reasoned.txt")),
        NONE
    );
}

/// The place that a fix leaves for the reason is no reason.
///
/// Scenario: a branch deletes one test; its commit carries the `Test-Change`
/// trailer that the finding's fix prints, with `<reason>` left as it is.
///
/// Expected behavior:
/// - the `TEST-016` finding stays, and says that the trailer gives no reason.
#[test]
fn the_place_that_a_fix_leaves_for_the_reason_is_no_reason() {
    let case = include_str!("../cases/known/test-removed-placeholder.txt");

    assert_eq!(replayed(case), ["[TEST-016] tools/xtask/src/finding.rs:1"]);
    assert!(recorded(case).run().out.iter().all(|line| line.contains(
        "which the base holds, and the `Test-Change` trailer that names it gives no reason. — fix:"
    )));
}
