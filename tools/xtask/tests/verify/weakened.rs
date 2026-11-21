// SPDX-License-Identifier: MIT OR Apache-2.0
//! `TEST-016`: a test removed, renamed, skipped or loosened, each with a case
//! that must fail and the same change with its trailer, which passes,
//! replayed from the recorded cases of `cases/known/` as `known.rs` reads
//! them. The facts of tests that ast-grep gives are held in
//! `weakened/facts.rs`, from `cases/known/facts.txt`.

mod edges;
mod facts;
mod unhooked;

use xtask::finding::Exit;

use self::unhooked::UNHOOKED;
use crate::fake::{heads, tool_lines};
use crate::known::{NONE, recorded, replayed};

/// A test removed without a trailer is `TEST-016`.
///
/// Scenario: a branch deletes one test function of a file of the tool, and
/// its commit carries no trailer.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - one `TEST-016` finding at the file's first line.
#[test]
fn a_test_removed_without_a_trailer_is_test_016() {
    let (run, printed, exited) = replayed(include_str!("cases/known/test-removed.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), ["[TEST-016] tools/xtask/src/finding.rs:1"]);
}

/// A trailer that names the removed test answers for it.
///
/// Scenario: the same branch, whose commit carries a `Test-Change` trailer
/// that names the test.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: clean;
/// - no finding.
#[test]
fn a_trailer_that_names_the_removed_test_answers_for_it() {
    let (run, printed, exited) = replayed(include_str!("cases/known/test-removed-named.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), NONE);
}

/// A trailer that names another test does not answer for this one.
///
/// Scenario: the same branch, whose commit carries a `Test-Change` trailer
/// that names another test of the file.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the `TEST-016` finding stays.
#[test]
fn a_trailer_that_names_another_test_does_not_answer_for_this_one() {
    let (run, printed, exited) = replayed(include_str!("cases/known/test-removed-other-named.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), ["[TEST-016] tools/xtask/src/finding.rs:1"]);
}

/// A renamed test is a removal.
///
/// Scenario: a branch renames one test function, with no trailer.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - one `TEST-016` finding at the file's first line, for the name that the
///   base holds.
#[test]
fn a_renamed_test_is_a_removal() {
    let (run, printed, exited) = replayed(include_str!("cases/known/test-renamed.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), ["[TEST-016] tools/xtask/src/finding.rs:1"]);
}

/// A trailer that names the test's former name answers for the rename.
///
/// Scenario: the same branch, whose commit carries a `Test-Change` trailer
/// that names the test as the base holds it.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: clean;
/// - no finding.
#[test]
fn a_trailer_that_names_the_former_name_answers_for_the_rename() {
    let (run, printed, exited) = replayed(include_str!("cases/known/test-renamed-named.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), NONE);
}

/// A trailer that names another test does not answer for a rename.
///
/// Scenario: the same branch, whose commit carries a `Test-Change` trailer
/// that names another test of the file.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the `TEST-016` finding stays.
#[test]
fn a_trailer_that_names_another_test_does_not_answer_for_a_rename() {
    let (run, printed, exited) = replayed(include_str!("cases/known/test-renamed-other-named.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), ["[TEST-016] tools/xtask/src/finding.rs:1"]);
}

/// A test marked to be skipped is `TEST-016`.
///
/// Scenario: a branch puts `#[ignore = "…"]` on one test, with no trailer.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - one `TEST-016` finding at the line of the test's `fn`.
#[test]
fn a_test_marked_to_be_skipped_is_test_016() {
    let (run, printed, exited) = replayed(include_str!("cases/known/test-skipped.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(
        heads(&run.out),
        ["[TEST-016] tools/xtask/src/finding.rs:295"]
    );
}

/// A trailer that names the skipped test answers for it.
///
/// Scenario: the same branch, whose commit carries a `Test-Change` trailer
/// that names the test.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: clean;
/// - no finding.
#[test]
fn a_trailer_that_names_the_skipped_test_answers_for_it() {
    let (run, printed, exited) = replayed(include_str!("cases/known/test-skipped-named.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), NONE);
}

/// A trailer that names another test does not answer for a skip.
///
/// Scenario: the same branch, whose commit carries a `Test-Change` trailer
/// that names another test of the file.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the `TEST-016` finding stays.
#[test]
fn a_trailer_that_names_another_test_does_not_answer_for_a_skip() {
    let (run, printed, exited) = replayed(include_str!("cases/known/test-skipped-other-named.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(
        heads(&run.out),
        ["[TEST-016] tools/xtask/src/finding.rs:295"]
    );
}

/// A test with an assertion removed is `TEST-016`.
///
/// Scenario: a branch deletes one of the two assertions of a test, with no
/// trailer.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - one `TEST-016` finding at the line of the test's `fn`.
#[test]
fn a_test_with_an_assertion_removed_is_test_016() {
    let (run, printed, exited) = replayed(include_str!("cases/known/test-loosened.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(
        heads(&run.out),
        ["[TEST-016] tools/xtask/src/finding.rs:279"]
    );
}

/// A trailer that names the loosened test answers for it.
///
/// Scenario: the same branch, whose commit carries a `Test-Change` trailer
/// that names the test.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: clean;
/// - no finding.
#[test]
fn a_trailer_that_names_the_loosened_test_answers_for_it() {
    let (run, printed, exited) = replayed(include_str!("cases/known/test-loosened-named.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), NONE);
}

/// A trailer that names another test does not answer for a lost oracle.
///
/// Scenario: the same branch, whose commit carries a `Test-Change` trailer
/// that names another test of the file.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the `TEST-016` finding stays.
#[test]
fn a_trailer_that_names_another_test_does_not_answer_for_a_lost_oracle() {
    let (run, printed, exited) =
        replayed(include_str!("cases/known/test-loosened-other-named.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(
        heads(&run.out),
        ["[TEST-016] tools/xtask/src/finding.rs:279"]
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
/// - the run prints and exits as the real run did: with findings;
/// - git prints no trailer for the commit, and the `TEST-016` finding stays.
#[test]
fn a_line_of_a_commit_s_body_that_only_looks_like_a_trailer_answers_for_nothing() {
    let (run, printed, exited) = replayed(include_str!("cases/known/test-removed-in-the-body.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), ["[TEST-016] tools/xtask/src/finding.rs:1"]);
}

/// A change that adds a test and weakens none is clean.
///
/// Scenario: a branch adds one test to a file of the tool and touches no
/// other.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: clean;
/// - no finding.
#[test]
fn a_change_that_adds_a_test_and_weakens_none_is_clean() {
    let (run, printed, exited) = replayed(include_str!("cases/known/clean.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), NONE);
}

/// A file whose name reads as an option does not make ast-grep read nothing.
///
/// Scenario: a branch deletes one test, and the change holds a file named
/// `-h.rs` at the root, not yet tracked, which ast-grep would take for its
/// option to print help.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the one `TEST-016` finding of the deleted test.
#[test]
fn a_file_whose_name_reads_as_an_option_does_not_make_ast_grep_read_nothing() {
    let (run, printed, exited) = replayed(include_str!("cases/known/reader-dash-h.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), ["[TEST-016] tools/xtask/src/finding.rs:1"]);
}

/// A configuration of ast-grep in the tree is not read.
///
/// Scenario: a branch deletes one test, and adds an `sgconfig.yml` at the
/// root that tells ast-grep to read `*.rs` as another language.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the one `TEST-016` finding of the deleted test.
#[test]
fn a_configuration_of_ast_grep_in_the_tree_is_not_read() {
    let (run, printed, exited) = replayed(include_str!("cases/known/reader-sgconfig.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), ["[TEST-016] tools/xtask/src/finding.rs:1"]);
}

/// A comment that tells ast-grep to disregard what follows hides no test.
///
/// Scenario: a branch puts `#[ignore = "…"]` on one test, under a comment of
/// ast-grep's own that tells it to disregard its matches on the next line.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the one `TEST-016` finding of the skip, at the line of the test's `fn`.
#[test]
fn a_comment_that_tells_ast_grep_to_disregard_what_follows_hides_no_test() {
    let (run, printed, exited) = replayed(include_str!("cases/known/reader-suppressed.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(
        heads(&run.out),
        ["[TEST-016] tools/xtask/src/finding.rs:296"]
    );
}

/// A file too large for ast-grep to read is its failure, and never "no
/// tests".
///
/// Scenario: a branch grows a file that holds one test to 210,000 lines,
/// past what ast-grep reads: it prints nothing for the file, and exits 0.
///
/// Expected behavior:
/// - the run exits 2 and reports no finding;
/// - one line names `ast-grep`, the file and the side that was passed over.
#[test]
fn a_file_too_large_for_ast_grep_to_read_is_its_failure_and_never_no_tests() {
    let run = recorded(include_str!("cases/known/reader-too-large.txt")).run();

    assert_eq!(
        (run.exit, run.out),
        (Exit::ToolFailed, Vec::<String>::new())
    );
    assert_eq!(tool_lines(&run.err).len(), 1);
    assert!(tool_lines(&run.err)[0].starts_with(
        "tool `ast-grep` failed: `ast-grep scan` gave no answer for `planted/large.rs` as the change holds it, a file of "
    ));
}

/// A test of a file whose path holds a space is found, and a trailer
/// answers for it.
///
/// Scenario: a branch deletes the one test of `planted/with space.rs`, with
/// no trailer; then with a `Test-Change` trailer that names it.
///
/// Expected behavior:
/// - without the trailer, the run prints and exits as the real run did: with findings;
/// - one `TEST-016` finding at the file;
/// - with it, the run prints and exits as the real run did: clean;
/// - no finding.
#[test]
fn a_test_of_a_file_whose_path_holds_a_space_is_found_and_a_trailer_answers_for_it() {
    let (unnamed, unnamed_printed, unnamed_exited) =
        replayed(include_str!("cases/known/test-removed-spaced.txt"));
    let (named, named_printed, named_exited) =
        replayed(include_str!("cases/known/test-removed-spaced-named.txt"));

    assert_eq!(unnamed.out, unnamed_printed);
    assert_eq!(unnamed.exit, Exit::Findings);
    assert_eq!(unnamed.exit.code(), unnamed_exited);
    assert_eq!(heads(&unnamed.out), ["[TEST-016] planted/with space.rs:1"]);
    assert_eq!(named.out, named_printed);
    assert_eq!(named.exit, Exit::Clean);
    assert_eq!(named.exit.code(), named_exited);
    assert_eq!(heads(&named.out), NONE);
}

/// A trailer that names the test and gives no reason answers for nothing.
///
/// Scenario: a branch deletes one test; its commit carries a `Test-Change`
/// trailer whose value is the test's name and nothing after it.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the `TEST-016` finding stays, and says that the trailer gives no reason.
#[test]
fn a_trailer_that_names_the_test_and_gives_no_reason_answers_for_nothing() {
    let case = include_str!("cases/known/test-removed-no-reason.txt");

    let (run, printed, exited) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), ["[TEST-016] tools/xtask/src/finding.rs:1"]);
    assert!(run.out.iter().all(|line| line.contains(
        "which the base holds, and the `Test-Change` trailer that names it gives no reason. — fix:"
    )));
}

/// An inner attribute put in a `mod` of tests skips every test in it.
///
/// Scenario: a branch writes `#![cfg(any())]` as the first line inside the
/// `mod tests` of a file that holds five tests.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - one `TEST-016` finding for each of the five, at the line of its `fn`,
///   which names the inner attribute.
#[test]
fn an_inner_attribute_put_in_a_mod_of_tests_skips_every_test_in_it() {
    let case = include_str!("cases/known/mod-inner-attribute.txt");

    let (run, printed, exited) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(
        heads(&run.out),
        [
            "[TEST-016] tools/xtask/src/system.rs:393",
            "[TEST-016] tools/xtask/src/system.rs:421",
            "[TEST-016] tools/xtask/src/system.rs:439",
            "[TEST-016] tools/xtask/src/system.rs:456",
            "[TEST-016] tools/xtask/src/system.rs:473",
        ]
    );
    assert!(
        recorded(case)
            .run()
            .out
            .iter()
            .all(|line| line.contains("under `#![cfg(any())]`, so it may not run"))
    );
}

/// A `mod` line put under a skip takes every test of its file with it.
///
/// Scenario: a branch changes `#[cfg(test)]` to `#[cfg(any())]` above the
/// `mod tests;` of a file, and does not touch the file of tests it declares,
/// which holds eight tests.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - one `TEST-016` finding for each of the eight, at the file of tests,
///   which names the `mod` line, its skip and the file that declares it.
#[test]
fn a_mod_line_put_under_a_skip_takes_every_test_of_its_file_with_it() {
    let case = include_str!("cases/known/mod-declared-off.txt");

    let (run, printed, exited) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), UNHOOKED);
    assert!(run.out.iter().all(|line| line.contains(
        "The change puts `mod tests;` under `#[cfg(any())]` in `tools/xtask/src/known/list.rs`, so the test `"
    )));
}

/// A `mod` line removed takes every test of its file with it.
///
/// Scenario: a branch deletes the `mod tests;` of a file, with its
/// attribute, and does not touch the file of tests it declared.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - one `TEST-016` finding for each of the eight tests, at the file of
///   tests, which says that the test may not be compiled.
#[test]
fn a_mod_line_removed_takes_every_test_of_its_file_with_it() {
    let case = include_str!("cases/known/mod-undeclared.txt");

    let (run, printed, exited) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), UNHOOKED);
    assert!(run.out.iter().all(|line| line.contains(
        "The change removes `mod tests;` from `tools/xtask/src/known/list.rs`, so the test `"
    )));
}
