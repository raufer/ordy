// SPDX-License-Identifier: MIT OR Apache-2.0
//! `TEST-016`: a test removed, renamed, skipped or loosened, each with a case
//! that must fail and the same change with its trailer, which passes,
//! replayed from the recorded cases of `cases/known/` as `known.rs` reads
//! them; and the facts of tests that ast-grep gives, from
//! `cases/known/facts.txt`.

use std::collections::BTreeMap;

use xtask::known::facts::{Test, tests};

use crate::known::{NONE, replayed};

/// A test removed without a trailer is `TEST-016`.
///
/// Scenario: a branch deletes one test function of a file of the tool, and
/// its commit carries no trailer.
///
/// Expected behavior:
/// - one `TEST-016` finding at the file's first line.
#[test]
fn a_test_removed_without_a_trailer_is_test_016() {
    assert_eq!(
        replayed(include_str!("cases/known/test-removed.txt")),
        ["[TEST-016] tools/xtask/src/finding.rs:1"]
    );
}

/// A trailer that names the removed test answers for it.
///
/// Scenario: the same branch, whose commit carries a `Test-Change` trailer
/// that names the test.
///
/// Expected behavior:
/// - no finding.
#[test]
fn a_trailer_that_names_the_removed_test_answers_for_it() {
    assert_eq!(
        replayed(include_str!("cases/known/test-removed-named.txt")),
        NONE
    );
}

/// A trailer that names another test does not answer for this one.
///
/// Scenario: the same branch, whose commit carries a `Test-Change` trailer
/// that names another test of the file.
///
/// Expected behavior:
/// - the `TEST-016` finding stays.
#[test]
fn a_trailer_that_names_another_test_does_not_answer_for_this_one() {
    assert_eq!(
        replayed(include_str!("cases/known/test-removed-other-named.txt")),
        ["[TEST-016] tools/xtask/src/finding.rs:1"]
    );
}

/// A renamed test is a removal.
///
/// Scenario: a branch renames one test function, with no trailer.
///
/// Expected behavior:
/// - one `TEST-016` finding at the file's first line, for the name that the
///   base holds.
#[test]
fn a_renamed_test_is_a_removal() {
    assert_eq!(
        replayed(include_str!("cases/known/test-renamed.txt")),
        ["[TEST-016] tools/xtask/src/finding.rs:1"]
    );
}

/// A trailer that names the test's former name answers for the rename.
///
/// Scenario: the same branch, whose commit carries a `Test-Change` trailer
/// that names the test as the base holds it.
///
/// Expected behavior:
/// - no finding.
#[test]
fn a_trailer_that_names_the_former_name_answers_for_the_rename() {
    assert_eq!(
        replayed(include_str!("cases/known/test-renamed-named.txt")),
        NONE
    );
}

/// A trailer that names another test does not answer for a rename.
///
/// Scenario: the same branch, whose commit carries a `Test-Change` trailer
/// that names another test of the file.
///
/// Expected behavior:
/// - the `TEST-016` finding stays.
#[test]
fn a_trailer_that_names_another_test_does_not_answer_for_a_rename() {
    assert_eq!(
        replayed(include_str!("cases/known/test-renamed-other-named.txt")),
        ["[TEST-016] tools/xtask/src/finding.rs:1"]
    );
}

/// A test marked to be skipped is `TEST-016`.
///
/// Scenario: a branch puts `#[ignore = "…"]` on one test, with no trailer.
///
/// Expected behavior:
/// - one `TEST-016` finding at the line of the test's `fn`.
#[test]
fn a_test_marked_to_be_skipped_is_test_016() {
    assert_eq!(
        replayed(include_str!("cases/known/test-skipped.txt")),
        ["[TEST-016] tools/xtask/src/finding.rs:255"]
    );
}

/// A trailer that names the skipped test answers for it.
///
/// Scenario: the same branch, whose commit carries a `Test-Change` trailer
/// that names the test.
///
/// Expected behavior:
/// - no finding.
#[test]
fn a_trailer_that_names_the_skipped_test_answers_for_it() {
    assert_eq!(
        replayed(include_str!("cases/known/test-skipped-named.txt")),
        NONE
    );
}

/// A trailer that names another test does not answer for a skip.
///
/// Scenario: the same branch, whose commit carries a `Test-Change` trailer
/// that names another test of the file.
///
/// Expected behavior:
/// - the `TEST-016` finding stays.
#[test]
fn a_trailer_that_names_another_test_does_not_answer_for_a_skip() {
    assert_eq!(
        replayed(include_str!("cases/known/test-skipped-other-named.txt")),
        ["[TEST-016] tools/xtask/src/finding.rs:255"]
    );
}

/// A test with an assertion removed is `TEST-016`.
///
/// Scenario: a branch deletes one of the two assertions of a test, with no
/// trailer.
///
/// Expected behavior:
/// - one `TEST-016` finding at the line of the test's `fn`.
#[test]
fn a_test_with_an_assertion_removed_is_test_016() {
    assert_eq!(
        replayed(include_str!("cases/known/test-loosened.txt")),
        ["[TEST-016] tools/xtask/src/finding.rs:246"]
    );
}

/// A trailer that names the loosened test answers for it.
///
/// Scenario: the same branch, whose commit carries a `Test-Change` trailer
/// that names the test.
///
/// Expected behavior:
/// - no finding.
#[test]
fn a_trailer_that_names_the_loosened_test_answers_for_it() {
    assert_eq!(
        replayed(include_str!("cases/known/test-loosened-named.txt")),
        NONE
    );
}

/// A trailer that names another test does not answer for a lost oracle.
///
/// Scenario: the same branch, whose commit carries a `Test-Change` trailer
/// that names another test of the file.
///
/// Expected behavior:
/// - the `TEST-016` finding stays.
#[test]
fn a_trailer_that_names_another_test_does_not_answer_for_a_lost_oracle() {
    assert_eq!(
        replayed(include_str!("cases/known/test-loosened-other-named.txt")),
        ["[TEST-016] tools/xtask/src/finding.rs:246"]
    );
}

/// A line of a commit's body that only looks like a trailer answers for
/// nothing.
///
/// Scenario: a branch deletes one test; its commit names the test in a
/// `Test-Change:` line of the body, and ends with a paragraph of prose, so
/// that the line is not in git's trailer block.
///
/// Expected behavior:
/// - git prints no trailer for the commit, and the `TEST-016` finding stays.
#[test]
fn a_line_of_a_commit_s_body_that_only_looks_like_a_trailer_answers_for_nothing() {
    assert_eq!(
        replayed(include_str!("cases/known/test-removed-in-the-body.txt")),
        ["[TEST-016] tools/xtask/src/finding.rs:1"]
    );
}

/// A change that adds a test and weakens none is clean.
///
/// Scenario: a branch adds one test to a file of the tool and touches no
/// other.
///
/// Expected behavior:
/// - no finding.
#[test]
fn a_change_that_adds_a_test_and_weakens_none_is_clean() {
    assert_eq!(replayed(include_str!("cases/known/clean.txt")), NONE);
}

/// What ast-grep printed with the rules of the facts over the three sample
/// files of `cases/known/facts.txt`.
fn scanned() -> BTreeMap<String, Vec<Test>> {
    let case = include_str!("cases/known/facts.txt");
    let (_, scan) = case.split_once("--json=stream").unwrap_or_default();
    tests(scan)
}

fn test(name: &str, line: u32, oracles: usize) -> Test {
    Test {
        name: name.to_owned(),
        line,
        oracles,
        skipped: false,
    }
}

fn skipped(name: &str, line: u32, oracles: usize) -> Test {
    Test {
        skipped: true,
        ..test(name, line, oracles)
    }
}

/// Each test has its `mod`s, its oracles and its skip.
///
/// Scenario: ast-grep's matches over `facts.rs`, which holds a test of each
/// kind and a helper that is none.
///
/// Expected behavior:
/// - seven tests, in the order of their lines, each named with the `mod`s
///   around it;
/// - each with the count of its assertions, its `should_panic` and its
///   `expected`;
/// - skipped where `ignore`, `cfg_attr(…, ignore)` or a `cfg` other than
///   `cfg(test)` stands on it or around it;
/// - the helper is not a test.
#[test]
fn each_test_has_its_mods_its_oracles_and_its_skip() {
    assert_eq!(
        scanned().get("facts.rs").cloned().unwrap_or_default(),
        [
            skipped("tests::ignored", 8, 2),
            test("tests::inner::in_a_module", 15, 1),
            test("tests::panics_with_its_message", 22, 2),
            test("tests::asserts_nothing", 25, 0),
            skipped("tests::skipped_on_windows", 30, 1),
            test("tests::with_arguments", 33, 1),
            skipped("off::compiled_on_unix_alone", 45, 1),
        ]
    );
}

/// Each form of a skip and of an expected panic is read, and an attribute
/// that only looks like one is not.
///
/// Scenario: ast-grep's matches over `forms.rs`: five forms of `ignore`, six
/// of `should_panic`, and three tests that only hold the words.
///
/// Expected behavior:
/// - the five ignored tests are skipped, on one line or several;
/// - a `should_panic` is one oracle, and its `expected` one more;
/// - an attribute of a longer name, a doc comment and a string mark nothing.
#[test]
fn each_form_of_a_skip_and_of_an_expected_panic_is_read_and_a_look_alike_is_not() {
    assert_eq!(
        scanned().get("forms.rs").cloned().unwrap_or_default(),
        [
            skipped("tests::ignored_bare", 9, 1),
            skipped("tests::ignored_with_a_reason", 15, 1),
            skipped("tests::ignored_with_a_reason_wrapped", 22, 1),
            skipped("tests::ignored_on_windows", 28, 1),
            skipped("tests::ignored_on_two_machines", 37, 1),
            test("tests::panics_bare", 43, 1),
            test("tests::panics_with_its_message", 49, 2),
            test("tests::panics_with_a_long_message", 57, 2),
            test("tests::panics_off_miri", 63, 1),
            test("tests::panics_with_its_message_off_miri", 69, 2),
            test("tests::panics_with_a_long_message_off_miri", 78, 2),
            test("tests::looks_ignored", 84, 1),
            test("tests::quotes_the_attributes_in_its_doc", 90, 1),
            test("tests::holds_the_words_in_a_string", 96, 1),
        ]
    );
}

/// A test under an attribute wrapped over lines is read, and a `cfg` on the
/// test itself is a skip.
///
/// Scenario: ast-grep's matches over `wrapped.rs`: one test whose attribute
/// spans four lines, and one under `#[cfg(unix)]`.
///
/// Expected behavior:
/// - both are tests, at the lines of their `fn`, each with its one oracle;
/// - the second is skipped, and the first is not.
#[test]
fn a_test_under_a_wrapped_attribute_is_read_and_a_cfg_on_the_test_is_a_skip() {
    assert_eq!(
        scanned().get("wrapped.rs").cloned().unwrap_or_default(),
        [
            test("tests::under_a_wrapped_attribute", 11, 1),
            skipped("tests::compiled_on_unix_alone", 17, 1),
        ]
    );
}
