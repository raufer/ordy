// SPDX-License-Identifier: MIT OR Apache-2.0
//! The edges of what `TEST-016` reads, as recorded cases: a file of `mod`
//! lines deleted, a root of tests renamed, a library's root renamed by its
//! `[lib] path` with and without a `mod` line taken away, a `mod` line moved
//! into a `mod` with a body, the files of tests declared from an example, a
//! test moved where the compiler collects none, an assertion put under a
//! `cfg`, a file that does not parse, a test moved under `cfg_attr`, the
//! words that the copies spell otherwise, a skip given its reason, and the
//! place that a fix leaves for a reason.

use xtask::finding::Exit;

use crate::fake::{Run, exits, heads};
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

/// Runs a case of the library's root renamed; returns the run, what the
/// real run printed, and the exit that the case states. The case holds a
/// file of the Python member, which a crate reads, so it is replayed on the
/// member's stand-in hubs too (`cases/known/hubs-member.txt`); and the
/// branch's commit answers for the crate's hub with the trailer that it
/// carried (`Guides-Ack`), which the recorder leaves to the replay.
fn replayed_on_its_hubs(case: &str) -> (Run, Vec<String>, u8) {
    let mut recorded = recorded(case);
    recorded.fake = recorded
        .fake
        .holding(include_str!("../cases/known/hubs-member.txt"))
        .answering(
            "trailers:key=Guides-Ack",
            exits(
                0,
                "Guides-Ack: crates/formats/AGENTS.md, the crate's root keeps its text under the name that its manifest gives it\n",
            ),
        );

    let run = recorded.run();

    (run, recorded.printed, recorded.exit)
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
/// - the run prints and exits as the real run did: with findings;
/// - one `TEST-016` finding for each of the 28 tests, at its own file;
/// - each names the deleted file and the `mod` line that it held.
#[test]
fn a_file_of_mod_lines_deleted_takes_the_tests_of_every_file_it_declared() {
    let case = include_str!("../cases/known/mod-file-deleted.txt");

    let (run, printed, exited) = replayed(case);
    let found = heads(&run.out);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(found.len(), 28);
    assert_eq!(
        files(&found),
        [
            "crates/formats/src/output/tests/line.rs",
            "crates/formats/src/output/tests/read.rs",
            "crates/formats/src/output/tests/registry.rs",
            "crates/formats/src/output/tests/schema.rs",
        ]
    );
    assert!(run.out.iter().all(|line| line.contains(
        "The change deletes `crates/formats/src/output/tests/mod.rs`, which declares `mod "
    ) && line.contains("of this file may not be compiled")));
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
/// - the run prints and exits as the real run did: clean;
/// - no finding: the added file takes the place of the deleted one, and
///   declares the same four files.
#[test]
fn a_mod_rs_renamed_to_the_file_of_its_folder_s_name_keeps_the_files_it_declares() {
    let (run, printed, exited) = replayed(include_str!("../cases/known/mod-file-renamed.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), NONE);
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
/// - the run prints and exits as the real run did: with findings;
/// - one `TEST-016` finding for each of the 19 tests, at its own file;
/// - each names the root that the change deletes.
#[test]
fn a_root_of_tests_renamed_takes_the_tests_of_every_file_it_declared() {
    let case = include_str!("../cases/known/root-renamed.txt");

    let (run, printed, exited) = replayed(case);
    let found = heads(&run.out);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(found.len(), 19);
    assert_eq!(
        files(&found),
        [
            "crates/faces/cli/tests/it/census.rs",
            "crates/faces/cli/tests/it/goldens.rs",
            "crates/faces/cli/tests/it/planted.rs",
        ]
    );
    assert!(run.out.iter().all(|line| {
        line.contains(
            "The change deletes `crates/faces/cli/tests/it/main.rs`, which declares `mod ",
        )
    }));
}

/// A library's root renamed by its manifest's `[lib] path` keeps the tests
/// of every file it declares.
///
/// Scenario: on the tree's own layout, where the skills link another file
/// of the crate, a branch moves `crates/formats/src/lib.rs` to
/// `src/root.rs` and names it in the manifest's `[lib] path`, with a
/// `Guides-Ack` for the crate's hub; the files that the root declares,
/// untouched, hold the crate's tests. The case holds too what the branch
/// gave a reader that takes no target's source for a root, as `main`'s
/// does, whose run found 52 `TEST-016` findings, one for each of those
/// tests.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: clean;
/// - no finding: the root that cargo names declares the same files.
#[test]
fn a_library_s_root_renamed_by_its_lib_path_keeps_the_tests_of_every_file_it_declares() {
    let (run, printed, exited) =
        replayed_on_its_hubs(include_str!("../cases/known/root-libpath.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), NONE);
}

/// A `mod` line taken away beside a root renamed by its `[lib] path` takes
/// the tests of its file, and of no other.
///
/// Scenario: as the case of the renamed root, and the branch also removes
/// `mod schema;` from `crates/formats/src/output/tests/mod.rs`, which
/// declares the file of ten tests.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - one `TEST-016` finding for each of the ten tests, all at
///   `crates/formats/src/output/tests/schema.rs`;
/// - each names the line that the change removes and the file that held it.
#[test]
fn a_mod_line_taken_away_beside_a_root_renamed_by_its_lib_path_takes_the_tests_of_its_file() {
    let case = include_str!("../cases/known/root-libpath-mod-removed.txt");

    let (run, printed, exited) = replayed_on_its_hubs(case);
    let found = heads(&run.out);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(found.len(), 10);
    assert_eq!(files(&found), ["crates/formats/src/output/tests/schema.rs"]);
    assert!(run.out.iter().all(|line| line.contains(
        "The change removes `mod schema;` from `crates/formats/src/output/tests/mod.rs`"
    )));
}

/// A file that does not parse is compared as far as it is read, and is no
/// failed tool.
///
/// Scenario: a branch leaves a bracket open between two tests of a planted
/// file, and removes a third test.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the removed test is one `TEST-016` finding, and no tool fails;
/// - the two tests that stand are no finding.
#[test]
fn a_file_that_does_not_parse_is_compared_as_far_as_it_is_read() {
    let (run, printed, exited) = replayed(include_str!("../cases/known/reader-unparsed.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), ["[TEST-016] planted/three.rs:1"]);
}

/// A test moved under a `cfg_attr` is still a test, and one that stood
/// under one at the base is removed like any other.
///
/// Scenario: the base holds a planted file of three tests, the first under
/// `#[test]`, the second under `#[cfg_attr(test, test)]` and the third
/// under `#[cfg_attr(test, cfg_attr(unix, test))]`; a branch puts the first
/// under a `cfg_attr` inside a `cfg_attr` and removes the two others.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - two `TEST-016` findings, which name the two removed tests: each of the
///   base's tests under a `cfg_attr` was read as one;
/// - the test that moved under the nested `cfg_attr` is no finding.
#[test]
fn a_test_moved_under_cfg_attr_is_still_a_test_and_one_removed_from_under_it_is_found() {
    let case = include_str!("../cases/known/test-under-cfg-attr.txt");

    let (run, printed, exited) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(
        heads(&run.out),
        [
            "[TEST-016] planted/attrs.rs:1",
            "[TEST-016] planted/attrs.rs:1"
        ]
    );
    for removed in ["removed", "removed_from_a_nested_one"] {
        assert_eq!(
            run.out
                .iter()
                .filter(|line| line.contains(&format!(
                    "The change removes the test `{removed}`, which the base holds"
                )))
                .count(),
            1,
            "{removed}"
        );
    }
}

/// A path and a skip that hold ast-grep's own word are read as the file
/// spells them.
///
/// Scenario: a branch removes `mod quiet;`, declared under
/// `#[path = "ast-grep-ignore.rs"]`, and changes the feature that a test
/// stands under from `ast-grep-ign0re` to `ast-grep-ignore`.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the test of `ast-grep-ignore.rs` is one finding: its file is found
///   under its own name;
/// - the test under the feature is one finding, which names the skip as the
///   file spells it.
#[test]
fn a_path_and_a_skip_that_hold_ast_grep_s_own_word_are_read_as_the_file_spells_them() {
    let case = include_str!("../cases/known/reader-respelt.txt");

    let (run, printed, exited) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(
        heads(&run.out),
        [
            "[TEST-016] planted/ast-grep-ignore.rs:5",
            "[TEST-016] planted/root.rs:7"
        ]
    );
    assert!(run.out.iter().any(|line| line.contains(
        r#"The change puts the test `under_a_feature` under `#[cfg(feature = "ast-grep-ignore")]`, so it may not run"#
    )));
}

/// A skip given its reason is the skip that it was.
///
/// Scenario: a branch changes the `#[ignore]` of a planted test to
/// `#[ignore = "slow on a laptop"]`.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: clean;
/// - no finding: the test was skipped already.
#[test]
fn a_skip_given_its_reason_is_the_skip_that_it_was() {
    let (run, printed, exited) = replayed(include_str!("../cases/known/test-ignore-reasoned.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), NONE);
}

/// The place that a fix leaves for the reason is no reason.
///
/// Scenario: a branch deletes one test; its commit carries the `Test-Change`
/// trailer that the finding's fix prints, with `<reason>` left as it is.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the `TEST-016` finding stays, and says that the trailer gives no reason.
#[test]
fn the_place_that_a_fix_leaves_for_the_reason_is_no_reason() {
    let case = include_str!("../cases/known/test-removed-placeholder.txt");

    let (run, printed, exited) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), ["[TEST-016] tools/xtask/src/finding.rs:1"]);
    assert!(run.out.iter().all(|line| line.contains(
        "which the base holds, and the `Test-Change` trailer that names it gives no reason. — fix:"
    )));
}

/// A `mod` line moved into a `mod` with a body takes the tests of its file.
///
/// Scenario: on the tree's own layout, a branch writes the `mod tests;` of
/// `crates/faces/cli/src/tree/mod.rs` inside a `mod wrap` with a body, and
/// adds a `tree/wrap/tests.rs` that holds no test; it does not touch
/// `tree/tests.rs`, which holds five tests.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - one `TEST-016` finding for each of the five tests, at `tree/tests.rs`,
///   which says that the change removes the line from `tree/mod.rs`.
#[test]
fn a_mod_line_moved_into_a_mod_with_a_body_takes_the_tests_of_its_file() {
    let case = include_str!("../cases/known/mod-line-nested.txt");

    let (run, printed, exited) = replayed(case);
    let found = heads(&run.out);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(found.len(), 5);
    assert_eq!(files(&found), ["crates/faces/cli/src/tree/tests.rs"]);
    assert!(run.out.iter().all(|line| line.contains(
        "The change removes `mod tests;` from `crates/faces/cli/src/tree/mod.rs`, so the test `"
    )));
}

/// The four files of tests that the two cases of an example leave without a
/// line.
const ADOPTED: [&str; 4] = [
    "crates/formats/src/output/tests/line.rs",
    "crates/formats/src/output/tests/read.rs",
    "crates/formats/src/output/tests/registry.rs",
    "crates/formats/src/output/tests/schema.rs",
];

/// Files of tests declared from an example are left without a line: cargo
/// runs no test of an example.
///
/// Scenario: on the tree's own layout, a branch deletes
/// `crates/formats/src/output/tests/mod.rs`, removes `mod tests;` from
/// `output/mod.rs`, and declares the four files of tests, each under
/// `#[cfg(test)]` and a `#[path]`, from `crates/formats/examples/adopt.rs`,
/// which it adds; then the same, declared from the example that the base
/// holds, `examples/schemas.rs`.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - each time, one `TEST-016` finding for each of the 28 tests, at its own
///   file, which names the deleted file and the line that it held.
#[test]
fn files_of_tests_declared_from_an_example_are_left_without_a_line() {
    for case in [
        include_str!("../cases/known/example-adopts.txt"),
        include_str!("../cases/known/example-adopts-held.txt"),
    ] {
        let (run, printed, exited) = replayed(case);
        let found = heads(&run.out);

        assert_eq!(run.out, printed);
        assert_eq!(run.exit, Exit::Findings);
        assert_eq!(run.exit.code(), exited);
        assert_eq!(found.len(), 28);
        assert_eq!(files(&found), ADOPTED);
        assert!(run.out.iter().all(|line| line.contains(
            "The change deletes `crates/formats/src/output/tests/mod.rs`, which declares `mod "
        )));
    }
}

/// A test moved where the compiler collects none is removed, and an
/// assertion put under a `cfg` of its own is found.
///
/// Scenario: a branch moves one test of a planted file into a `const`
/// block under `#[cfg(any())]` and another into a function's body, and
/// writes `#[cfg(any())]` above the one assertion of a third.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the two moved tests are one `TEST-016` finding each, as removed;
/// - the third is one finding, which names the guard of its oracle.
#[test]
fn a_test_moved_where_the_compiler_collects_none_is_removed_and_a_guarded_assertion_is_found() {
    let case = include_str!("../cases/known/test-forms.txt");

    let (run, printed, exited) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(
        heads(&run.out),
        [
            "[TEST-016] planted/forms.rs:1",
            "[TEST-016] planted/forms.rs:1",
            "[TEST-016] planted/forms.rs:20",
        ]
    );
    for said in [
        "The change removes the test `wrapped_in_a_const`, which the base holds",
        "The change removes the test `moved_into_a_function`, which the base holds",
        "The change puts an oracle of the test `guarded` under `#[cfg(any())]`, so it may not run",
    ] {
        assert!(run.out.iter().any(|line| line.contains(said)), "{said}");
    }
}
