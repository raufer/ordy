// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each way a test goes from the runner's list, recorded from real runs, with
//! and without its trailer, and one control. Each case under `cases/listed/`
//! was recorded on a scratch copy of the tree: a branch with one commit, the
//! runner's list of the crate that the commit changes, at the base and in
//! the change, and `cargo xtask listed` over the two. It holds what the run
//! printed, what git and `cargo metadata` answered it, and the two lists, cut
//! to what the tool reads of them; the fake machine answers with them, and
//! the run here must print what the real one printed.
//!
//! Three of the cases leave every test's source in its file, where a reading
//! of the files could take each test for one that still runs: a root of an
//! integration test binary that is no `main.rs` any more, a `mod` line under
//! `cfg(test)` in an example, which no build compiles with that set, and a
//! filter in the runner's configuration.

use xtask::finding::Exit;

use crate::fake::heads;
use crate::known::{NONE, recorded, replayed};

/// The findings' place for a test of the crate `importa-formats`.
const FORMATS: &str = "[TEST-016] crates/formats/Cargo.toml:1";

/// The eight tests of `crates/formats/src/output/tests/line.rs`, as the
/// runner names them in the binary `importa-formats`, by name.
const OF_THE_LINE: [&str; 8] = [
    "importa-formats output::tests::line::a_line_escapes_every_character_that_the_page_names_and_no_character_beside_them",
    "importa-formats output::tests::line::a_line_holds_no_control_character_raw_nor_a_quotation_mark_unescaped",
    "importa-formats output::tests::line::a_refusal_made_before_a_leaf_read_its_words_carries_no_args",
    "importa-formats output::tests::line::a_refusal_s_line_holds_error_and_fix_and_no_result",
    "importa-formats output::tests::line::a_result_exits_with_success_and_a_refusal_with_the_class_of_its_code",
    "importa-formats output::tests::line::a_result_s_line_holds_the_fields_of_the_page_in_order",
    "importa-formats output::tests::line::every_line_meets_the_committed_schema_which_admits_an_added_field",
    "importa-formats output::tests::line::no_object_of_a_line_is_closed_in_the_schema",
];

/// The note of a run in which `went` of the `ran` tests that the base runs
/// went, each with its trailer.
fn admitted(went: usize, ran: usize) -> String {
    format!(
        "note: `listed` found {went} of the {ran} test(s) that the runner runs at the base not run in the change, each named by a `Test-Change` trailer with its reason."
    )
}

/// The tests that the findings of a recorded case name, each as its binary
/// and its name, in the order of the findings.
fn named(case: &str) -> Vec<String> {
    recorded(case)
        .run()
        .out
        .iter()
        .map(|line| {
            let (_, after) = line.split_once("the test `").unwrap_or_default();
            let (name, after) = after.split_once("` of `").unwrap_or_default();
            let (binary, _) = after.split_once('`').unwrap_or_default();
            format!("{binary} {name}")
        })
        .collect()
}

/// A test deleted without a trailer is `TEST-016`.
///
/// Scenario: a branch deletes one test function of the crate
/// `importa-formats`, and its commit carries no trailer.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - one `TEST-016` finding at the crate's manifest;
/// - it names the test as the runner does: its binary and its full name.
#[test]
fn a_test_deleted_without_a_trailer_is_test_016() {
    let case = include_str!("../../cases/listed/removed.txt");

    let (run, printed) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(heads(&run.out), [FORMATS]);
    assert_eq!(named(case), [OF_THE_LINE[3]]);
}

/// A trailer that names a deleted test admits it.
///
/// Scenario: the same branch, whose commit carries a `Test-Change` trailer
/// in the form that the reader of source asks for: the test's file, `::`,
/// its name in the file, and a reason.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits clean;
/// - no finding;
/// - the note says that one of the 28 tests that the base runs went, named
///   by a trailer.
#[test]
fn a_trailer_that_names_a_deleted_test_admits_it() {
    let case = include_str!("../../cases/listed/removed-named.txt");

    let (run, printed) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(heads(&run.out), NONE);
    assert_eq!(run.err, [admitted(1, 28)]);
}

/// A trailer by a path that names no file of the base admits nothing.
///
/// Scenario: the branch that deletes one test, whose commit carries a
/// `Test-Change` trailer that names the test with a reason, by a path in
/// the crate's folder that the base's tree does not hold.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - one `TEST-016` finding at the crate's manifest, for that test;
/// - the finding says that the trailer's path is no file that the base
///   holds under the crate's folder.
#[test]
fn a_trailer_by_a_path_that_names_no_file_of_the_base_admits_nothing() {
    let case = include_str!("../../cases/listed/removed-no-file.txt");

    let (run, printed) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(heads(&run.out), [FORMATS]);
    assert_eq!(named(case), [OF_THE_LINE[3]]);
    assert!(run.out[0].contains(
        "gives the path `crates/formats/src/output/tests/gone.rs`, which is no file that the base holds under `crates/formats/`."
    ));
}

/// One trailer for two tests of one ending admits neither.
///
/// Scenario: at a base where the crate `importa-formats` holds two tests
/// of one function's name, under `line` and under `read`, a branch deletes
/// both, and its commit carries one `Test-Change` trailer that gives the
/// name they share.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - two `TEST-016` findings at the crate's manifest, one for each test;
/// - each says that 2 tests that the base runs in the crate end as the
///   trailer says.
#[test]
fn one_trailer_for_two_tests_of_one_ending_admits_neither() {
    let case = include_str!("../../cases/listed/same-ending-one-trailer.txt");

    let (run, printed) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(heads(&run.out), [FORMATS; 2]);
    assert_eq!(
        named(case),
        [
            OF_THE_LINE[3],
            "importa-formats output::tests::read::a_refusal_s_line_holds_error_and_fix_and_no_result"
        ]
    );
    for finding in run.out {
        assert!(
            finding.contains(
                "the `Test-Change` trailer for `a_refusal_s_line_holds_error_and_fix_and_no_result` names none: 2 tests that the base runs in this crate end so."
            ),
            "{finding}"
        );
    }
}

/// Two trailers that tell two tests of one ending apart admit both.
///
/// Scenario: the same branch, whose commit carries two `Test-Change`
/// trailers: each gives a test's name from its last `mod` on, by the file
/// that held it.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits clean;
/// - no finding;
/// - the note says that two of the 29 tests that the base runs went, each
///   named by a trailer.
#[test]
fn two_trailers_that_tell_two_tests_of_one_ending_apart_admit_both() {
    let case = include_str!("../../cases/listed/same-ending-two-trailers.txt");

    let (run, printed) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(heads(&run.out), NONE);
    assert_eq!(run.err, [admitted(2, 29)]);
}

/// A test renamed without a trailer is `TEST-016` for the name that went.
///
/// Scenario: a branch renames one test function of the crate
/// `importa-formats`, and its commit carries no trailer.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - one `TEST-016` finding at the crate's manifest;
/// - it names the test by the name that the base holds, and the new name
///   is no finding.
#[test]
fn a_test_renamed_without_a_trailer_is_test_016_for_the_name_that_went() {
    let case = include_str!("../../cases/listed/renamed.txt");

    let (run, printed) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(heads(&run.out), [FORMATS]);
    assert_eq!(named(case), [OF_THE_LINE[3]]);
}

/// A trailer that names a renamed test by its old name admits it.
///
/// Scenario: the same branch, whose commit carries a `Test-Change` trailer
/// with the test's file and the name that the base holds.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits clean;
/// - no finding.
#[test]
fn a_trailer_that_names_a_renamed_test_by_its_old_name_admits_it() {
    let (run, printed) = replayed(include_str!("../../cases/listed/renamed-named.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(heads(&run.out), NONE);
}

/// A `mod` line dropped without a trailer is `TEST-016` for each test of
/// its file.
///
/// Scenario: a branch removes the line `mod line;` that declares a file of
/// eight tests of the crate `importa-formats`, and leaves the file; its
/// commit carries no trailer.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - eight `TEST-016` findings at the crate's manifest;
/// - they name the eight tests of the file, by name.
#[test]
fn a_mod_line_dropped_without_a_trailer_is_test_016_for_each_test_of_its_file() {
    let case = include_str!("../../cases/listed/mod-dropped.txt");

    let (run, printed) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(heads(&run.out), [FORMATS; 8]);
    assert_eq!(named(case), OF_THE_LINE);
}

/// A trailer for each test of a file whose `mod` line is dropped admits
/// them.
///
/// Scenario: the same branch, whose commit carries eight `Test-Change`
/// trailers, one for each test of the file.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits clean;
/// - no finding;
/// - the note says that eight of the 28 tests that the base runs went,
///   each named by a trailer.
#[test]
fn a_trailer_for_each_test_of_a_file_whose_mod_line_is_dropped_admits_them() {
    let case = include_str!("../../cases/listed/mod-dropped-named.txt");

    let (run, printed) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(heads(&run.out), NONE);
    assert_eq!(run.err, [admitted(8, 28)]);
}

/// Tests declared from an example are `TEST-016`: the `mod` line stands,
/// and no build compiles it.
///
/// Scenario: a branch moves the line that declares a file of eight tests of
/// the crate `importa-formats` into an example of the crate, under
/// `cfg(test)`, which no build of an example sets; its commit carries no
/// trailer.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - eight `TEST-016` findings at the crate's manifest;
/// - they name the eight tests of the file, by name.
#[test]
fn tests_declared_from_an_example_are_test_016() {
    let case = include_str!("../../cases/listed/declared-from-example.txt");

    let (run, printed) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(heads(&run.out), [FORMATS; 8]);
    assert_eq!(named(case), OF_THE_LINE);
}

/// A trailer for each test declared from an example admits them.
///
/// Scenario: the same branch, whose commit carries eight `Test-Change`
/// trailers, one for each test of the file.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits clean;
/// - no finding.
#[test]
fn a_trailer_for_each_test_declared_from_an_example_admits_them() {
    let (run, printed) = replayed(include_str!(
        "../../cases/listed/declared-from-example-named.txt"
    ));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(heads(&run.out), NONE);
}

/// A test newly ignored without a trailer is `TEST-016`, with the runner's
/// reason.
///
/// Scenario: a branch puts `#[ignore]` on one test of the crate
/// `importa-formats`, and its commit carries no trailer.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - one `TEST-016` finding at the crate's manifest, for that test;
/// - the finding says that the runner lists the test and does not run it,
///   for its reason `ignored`.
#[test]
fn a_test_newly_ignored_without_a_trailer_is_test_016_with_the_runner_s_reason() {
    let case = include_str!("../../cases/listed/ignored.txt");

    let (run, printed) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(heads(&run.out), [FORMATS]);
    assert_eq!(named(case), [OF_THE_LINE[3]]);
    assert!(run.out[0].contains("in the change it lists it and does not run it (`ignored`)"));
}

/// A trailer that names a newly ignored test admits it.
///
/// Scenario: the same branch, whose commit carries a `Test-Change` trailer
/// that names the test, with a reason.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits clean;
/// - no finding.
#[test]
fn a_trailer_that_names_a_newly_ignored_test_admits_it() {
    let (run, printed) = replayed(include_str!("../../cases/listed/ignored-named.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(heads(&run.out), NONE);
}

/// A test that a filter of the runner's configuration keeps out of the run
/// is `TEST-016`, with the runner's reason.
///
/// Scenario: a branch adds a `default-filter` to the profile that `verify`
/// runs the tests under, which keeps one test of the crate
/// `importa-formats` out of every run; no Rust file changes, and the commit
/// carries no trailer.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - one `TEST-016` finding at the crate's manifest, for that test;
/// - the finding says that the runner lists the test and does not run it,
///   for its reason `default-filter`.
#[test]
fn a_test_that_a_filter_of_the_runner_keeps_out_is_test_016_with_the_runner_s_reason() {
    let case = include_str!("../../cases/listed/filtered.txt");

    let (run, printed) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(heads(&run.out), [FORMATS]);
    assert_eq!(named(case), [OF_THE_LINE[3]]);
    assert!(
        run.out[0].contains("in the change it lists it and does not run it (`default-filter`)")
    );
}

/// A trailer that names a test that a filter keeps out admits it.
///
/// Scenario: the same branch, whose commit carries a `Test-Change` trailer
/// that names the test, with a reason.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits clean;
/// - no finding.
#[test]
fn a_trailer_that_names_a_test_that_a_filter_keeps_out_admits_it() {
    let (run, printed) = replayed(include_str!("../../cases/listed/filtered-named.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(heads(&run.out), NONE);
}

/// A root of a test binary moved out of where Rust looks is `TEST-016` for
/// each test of the binary.
///
/// Scenario: a branch renames `tests/it/main.rs` of the crate `importa`, the
/// root of its one integration test binary, to `tests/it/all.rs`, which
/// cargo takes for no binary; every `mod` line stands as it was, and the
/// commit carries no trailer.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - five `TEST-016` findings at the crate's manifest;
/// - they name the five tests of the binary `importa::it`, by name.
#[test]
fn a_root_moved_out_of_where_rust_looks_is_test_016_for_each_test_of_its_binary() {
    let case = include_str!("../../cases/listed/root-moved.txt");

    let (run, printed) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        ["[TEST-016] crates/hosts/importa/Cargo.toml:1"; 5]
    );
    assert_eq!(
        named(case),
        [
            "importa::it process::a_standard_output_closed_or_not_writable_when_the_program_started_is_not_detected",
            "importa::it process::the_program_exits_1_with_one_note_when_it_cannot_write_its_output",
            "importa::it process::the_program_prints_its_one_line_and_exits_with_the_line_s_class",
            "importa::it process::the_variable_asks_for_the_rendering_and_a_value_not_understood_is_refused",
            "importa::it process::with_human_a_result_is_rendered_on_standard_output_and_a_refusal_on_standard_error",
        ]
    );
}

/// A trailer for each test of a binary whose root is moved admits them.
///
/// Scenario: the same branch, whose commit carries five `Test-Change`
/// trailers, one for each test of the binary, by the file that holds it.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits clean;
/// - no finding;
/// - the note says that each of the five tests that the base runs went,
///   named by a trailer.
#[test]
fn a_trailer_for_each_test_of_a_binary_whose_root_is_moved_admits_them() {
    let case = include_str!("../../cases/listed/root-moved-named.txt");

    let (run, printed) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(heads(&run.out), NONE);
    assert_eq!(run.err, [admitted(5, 5)]);
}

/// A file of tests moved under the same `mod` path is no finding: each test
/// keeps the runner's name.
///
/// Scenario: the control. A branch moves a file of eight tests of the crate
/// `importa-formats`, `tests/line.rs`, to `tests/line/mod.rs`, so that each
/// test keeps its `mod` path; its commit carries no trailer.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits clean;
/// - no finding;
/// - the note says that each of the 28 tests that the base runs is still
///   run.
#[test]
fn a_file_of_tests_moved_under_the_same_mod_path_is_no_finding() {
    let case = include_str!("../../cases/listed/moved-same-path.txt");

    let (run, printed) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(heads(&run.out), NONE);
    assert_eq!(
        run.err,
        [
            "note: `listed` found each of the 28 test(s) that the runner runs at the base still run in the change."
        ]
    );
}
