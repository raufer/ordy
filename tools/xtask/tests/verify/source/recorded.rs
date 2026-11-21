// SPDX-License-Identifier: MIT OR Apache-2.0
//! `TEST-017` and `TEST-005` through a whole run of `verify`: cases recorded
//! from real runs in a scratch repository, a planted file of a crate and a
//! planted test file of the Python member, each with a control that passes.

use crate::known::{NONE, recorded, replayed};

/// A Rust test that asserts nothing and one with no doc are one finding
/// each, through a whole run.
///
/// Scenario: a branch plants in a crate a file of two tests: one that
/// carries its doc and asserts nothing, and one that asserts and carries no
/// doc.
///
/// Expected behavior:
/// - one `TEST-017` finding at the first test's line, and one `TEST-005`
///   finding at the second's;
/// - each says what its test lacks.
#[test]
fn a_rust_test_that_asserts_nothing_and_one_with_no_doc_are_one_finding_each() {
    let case = include_str!("../cases/known/source-rust.txt");

    assert_eq!(
        replayed(case),
        [
            "[TEST-017] crates/hosts/importa/src/planted.rs:12",
            "[TEST-005] crates/hosts/importa/src/planted.rs:18",
        ]
    );
    let printed = recorded(case).run().out;
    for said in [
        "The test `asserts_nothing` asserts nothing: it holds no oracle.",
        "The test `has_no_doc` has no doc, so nothing states its scenario or what it expects.",
    ] {
        assert!(printed.iter().any(|line| line.contains(said)), "{said}");
    }
}

/// Two Rust tests that assert and state their scenario are no finding.
///
/// Scenario: a branch plants in the same crate a file of two tests, each
/// with an assertion and a doc in three parts.
///
/// Expected behavior:
/// - no finding.
#[test]
fn two_rust_tests_that_assert_and_state_their_scenario_are_no_finding() {
    assert_eq!(
        replayed(include_str!("../cases/known/source-rust-control.txt")),
        NONE
    );
}

/// A Python test that asserts nothing and one whose docstring is one line
/// are one finding each, through a whole run.
///
/// Scenario: a branch plants in the Python member a test file of two
/// tests: one that carries its docstring and asserts nothing, and one that
/// asserts and whose docstring is a first line alone.
///
/// Expected behavior:
/// - one `TEST-017` finding at the first test's line, and one `TEST-005`
///   finding at the second's, which names the two parts that it lacks;
/// - no stage of the member finds anything in the file.
#[test]
fn a_python_test_that_asserts_nothing_and_one_with_one_line_of_doc_are_one_finding_each() {
    let case = include_str!("../cases/known/source-python.txt");

    assert_eq!(
        replayed(case),
        [
            "[TEST-017] python/tests/test_planted.py:5",
            "[TEST-005] python/tests/test_planted.py:15",
        ]
    );
    assert!(recorded(case).run().out.iter().any(|line| line.contains(
        "The doc of the test `test_has_one_line_of_doc` holds no paragraph that opens with `Scenario:` and no `Expected behavior:` list."
    )));
}

/// Two Python tests that assert and state their scenario are no finding.
///
/// Scenario: a branch plants in the member a test file of two tests, each
/// with an assertion and a docstring in three parts.
///
/// Expected behavior:
/// - no finding.
#[test]
fn two_python_tests_that_assert_and_state_their_scenario_are_no_finding() {
    assert_eq!(
        replayed(include_str!("../cases/known/source-python-control.txt")),
        NONE
    );
}
