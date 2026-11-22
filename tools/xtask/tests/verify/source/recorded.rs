// SPDX-License-Identifier: MIT OR Apache-2.0
//! The lints of the stage `source` through a whole run of `verify`: cases
//! recorded from real runs in a scratch repository, a planted file of a
//! crate and a planted test file of the Python member, each with a control
//! that passes. A case that plants in the member is replayed on the member's
//! stand-in hubs too (`cases/known/hubs-member.txt`).

use xtask::finding::Exit;

use crate::fake::{Run, heads};
use crate::known::{NONE, Recorded, recorded, replayed};

/// Reads a case that plants in the Python member: the case, on the hubs
/// that every case holds and the member's own.
fn in_the_member(case: &str) -> Recorded {
    let mut found = recorded(case);
    found.fake = found
        .fake
        .holding(include_str!("../cases/known/hubs-member.txt"));
    found
}

/// Runs a case that plants in the Python member; returns the run, what the
/// real run printed, and the exit that the case states.
fn replayed_in_the_member(case: &str) -> (Run, Vec<String>, u8) {
    let recorded = in_the_member(case);

    let run = recorded.run();

    (run, recorded.printed, recorded.exit)
}

/// A Rust test that asserts nothing and one with no doc are one finding
/// each, through a whole run.
///
/// Scenario: a branch plants in a crate a file of two tests: one that
/// carries its doc and asserts nothing, and one that asserts and carries no
/// doc.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - one `TEST-017` finding at the first test's line, and one `TEST-005`
///   finding at the second's;
/// - each says what its test lacks.
#[test]
fn a_rust_test_that_asserts_nothing_and_one_with_no_doc_are_one_finding_each() {
    let case = include_str!("../cases/known/source-rust.txt");

    let (run, printed, exited) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(
        heads(&run.out),
        [
            "[TEST-017] crates/formats/src/planted.rs:12",
            "[TEST-005] crates/formats/src/planted.rs:18",
        ]
    );
    for said in [
        "The test `asserts_nothing` asserts nothing: it holds no oracle.",
        "The test `has_no_doc` has no doc, so nothing states its scenario or what it expects.",
    ] {
        assert!(run.out.iter().any(|line| line.contains(said)), "{said}");
    }
}

/// Two Rust tests that assert and state their scenario are no finding.
///
/// Scenario: a branch plants in the same crate a file of two tests, each
/// with an assertion and a doc in three parts.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: clean;
/// - no finding.
#[test]
fn two_rust_tests_that_assert_and_state_their_scenario_are_no_finding() {
    let (run, printed, exited) = replayed(include_str!("../cases/known/source-rust-control.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), NONE);
}

/// A Python test that asserts nothing and one whose docstring is one line
/// are one finding each, through a whole run.
///
/// Scenario: a branch plants in the Python member a test file of two
/// tests: one that carries its docstring and asserts nothing, and one that
/// asserts and whose docstring is a first line alone.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - one `TEST-017` finding at the first test's line, and one `TEST-005`
///   finding at the second's, which names the two parts that it lacks;
/// - no stage of the member finds anything in the file.
#[test]
fn a_python_test_that_asserts_nothing_and_one_with_one_line_of_doc_are_one_finding_each() {
    let case = include_str!("../cases/known/source-python.txt");

    let (run, printed, exited) = replayed_in_the_member(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(
        heads(&run.out),
        [
            "[TEST-017] python/tests/test_planted.py:5",
            "[TEST-005] python/tests/test_planted.py:15",
        ]
    );
    assert!(run.out.iter().any(|line| line.contains(
        "The doc of the test `test_has_one_line_of_doc` holds no paragraph that opens with `Scenario:` and no `Expected behavior:` list."
    )));
}

/// Two Python tests that assert and state their scenario are no finding.
///
/// Scenario: a branch plants in the member a test file of two tests, each
/// with an assertion and a docstring in three parts.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: clean;
/// - no finding.
#[test]
fn two_python_tests_that_assert_and_state_their_scenario_are_no_finding() {
    let (run, printed, exited) =
        replayed_in_the_member(include_str!("../cases/known/source-python-control.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), NONE);
}

/// A planted Rust file that spells `unsafe`, lowers its refusal, silences
/// lints in other forms, includes a file that the stage does not read,
/// gives `include` another name and includes a file in a doc test is
/// eleven findings, through a whole run.
///
/// Scenario: a branch plants in a crate a Rust file that no `mod` line
/// declares, with an inner `allow` that names a reason, an `unsafe` block,
/// an `expect` of `unsafe_code`, a `cfg_attr` that gives `expect` with no
/// reason, `rustfmt::skip` with no comment beside it, an outer `allow`, a
/// `cfg` that names `clippy`, a doc test that spells `unsafe`, an
/// `include!` of a file that ends in `.inc`, `use core::include as
/// bring;`, and a doc test that calls `include!`.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - three `UNSAFE-001` findings, at the block, at the attribute and in
///   the doc test; five `LINTS-002` findings, at the inner `allow`, the
///   `cfg_attr`, the skip, the outer `allow` and the `cfg`; and three of
///   the stage's own, at the `include!`, at the `use` and at the call in
///   the doc test; each at its line;
/// - no other stage finds anything in the file, which no build compiles.
#[test]
fn a_planted_rust_file_of_unsafe_of_suppressions_and_of_code_brought_in_is_eleven_findings() {
    let (run, printed, exited) = replayed(include_str!("../cases/known/source-forms-rust.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(
        heads(&run.out),
        [
            "[LINTS-002] crates/formats/src/planted.rs:4",
            "[UNSAFE-001] crates/formats/src/planted.rs:7",
            "[UNSAFE-001] crates/formats/src/planted.rs:10",
            "[LINTS-002] crates/formats/src/planted.rs:13",
            "[LINTS-002] crates/formats/src/planted.rs:16",
            "[LINTS-002] crates/formats/src/planted.rs:19",
            "[LINTS-002] crates/formats/src/planted.rs:22",
            "[UNSAFE-001] crates/formats/src/planted.rs:28",
            "[source] crates/formats/src/planted.rs:32",
            "[source] crates/formats/src/planted.rs:33",
            "[source] crates/formats/src/planted.rs:38",
        ]
    );
}

/// The same planted Rust file in the admitted forms is no finding.
///
/// Scenario: a branch plants the file without `unsafe`, with `expect` and
/// its reason alone and under a `cfg_attr`, and with `rustfmt::skip` and a
/// comment after it that says why.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: clean;
/// - no finding.
#[test]
fn the_same_planted_rust_file_in_the_admitted_forms_is_no_finding() {
    let (run, printed, exited) =
        replayed(include_str!("../cases/known/source-forms-rust-control.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), NONE);
}

/// A planted Python file whose directive has no comment above it is one
/// finding, through a whole run.
///
/// Scenario: a branch plants in the Python member a test file whose one
/// constant is written on a line that tells the formatter to skip it, with
/// no comment on the line above, and whose one test asserts and states its
/// scenario.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - one `LINTS-002` finding, at the directive's line;
/// - no stage of the member finds anything in the file.
#[test]
fn a_planted_python_directive_with_no_comment_above_it_is_one_finding() {
    let (run, printed, exited) =
        replayed_in_the_member(include_str!("../cases/known/source-forms-python.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(
        heads(&run.out),
        ["[LINTS-002] python/tests/test_planted.py:4"]
    );
}

/// The same planted Python file with a comment above its directive is no
/// finding.
///
/// Scenario: a branch plants the file with a comment on the line above the
/// directive that says why.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: clean;
/// - no finding.
#[test]
fn the_same_planted_python_file_with_a_comment_above_its_directive_is_no_finding() {
    let (run, printed, exited) = replayed_in_the_member(include_str!(
        "../cases/known/source-forms-python-control.txt"
    ));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), NONE);
}
