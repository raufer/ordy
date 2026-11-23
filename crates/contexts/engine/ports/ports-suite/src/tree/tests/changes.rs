// SPDX-License-Identifier: MIT OR Apache-2.0
//! The lies that the checks of what a tree tells of two trees must find.

use ports::{Revision, TreePath};

use super::planted::{Lie, planted};
use crate::tree::{Prepared, assert_follows_bytes, assert_tells};

/// A tree that says that nothing changed fails the check of what it tells.
///
/// Scenario: the suite's base and head, each behind a tree that says that nothing changed, are held to the suite's plain answer.
///
/// Expected behavior:
/// - the check panics at what changed from the base to the head.
#[test]
#[should_panic(expected = "what changed from the base to the head")]
fn a_tree_that_says_that_nothing_changed_fails_the_check_of_what_it_tells() {
    let base = planted(&Prepared::base(), "r1", Lie::NoChange);
    let head = planted(&Prepared::head(), "r2", Lie::NoChange);
    let expected = Prepared::plainly_changed().expect("the suite's paths are paths");

    assert_tells(&base, &head, &expected);
}

/// A tree that tells a copy as a move fails the check of what it tells.
///
/// Scenario: the suite's base and head, in which `pkg/copy.py` is added with the bytes of `pkg/kept.py`, which stays, each behind a tree that tells such a file as the staying file moved, are held to the suite's plain answer.
///
/// Expected behavior:
/// - the check panics at what changed from the base to the head.
#[test]
#[should_panic(expected = "what changed from the base to the head")]
fn a_tree_that_tells_a_copy_as_a_move_fails_the_check_of_what_it_tells() {
    let base = planted(&Prepared::base(), "r1", Lie::CopyAsAMove);
    let head = planted(&Prepared::head(), "r2", Lie::CopyAsAMove);
    let expected = Prepared::plainly_changed().expect("the suite's paths are paths");

    assert_tells(&base, &head, &expected);
}

/// A tree that tells a change that the plain comparison does not find fails the check of what it tells.
///
/// Scenario: the suite's base and head, each behind a tree that tells `README.md` as changed beside the true changes, are held to an expected answer that holds the same untruth, so that only the plain comparison can find it.
///
/// Expected behavior:
/// - the check panics at what the plain comparison gives with no move.
#[test]
#[should_panic(expected = "with no move, what the plain comparison gives")]
fn a_tree_that_tells_a_change_that_the_plain_comparison_does_not_find_fails_the_check() {
    let base = planted(&Prepared::base(), "r1", Lie::OneChangeMore);
    let head = planted(&Prepared::head(), "r2", Lie::OneChangeMore);
    let mut expected = Prepared::plainly_changed().expect("the suite's paths are paths");
    expected
        .changed
        .push(TreePath::new("README.md").expect("the path is a path"));
    expected = expected.sorted();

    assert_tells(&base, &head, &expected);
}

/// A tree that changed since itself fails the check of what it tells.
///
/// Scenario: the suite's base and head, each behind a tree that tells a change only since a tree of its own revision, are held to the suite's plain answer.
///
/// Expected behavior:
/// - the check panics, saying that nothing changed from the head to itself.
#[test]
#[should_panic(expected = "nothing changed from the head to itself")]
fn a_tree_that_changed_since_itself_fails_the_check_of_what_it_tells() {
    let base = planted(&Prepared::base(), "r1", Lie::ChangedSinceItself);
    let head = planted(&Prepared::head(), "r2", Lie::ChangedSinceItself);
    let expected = Prepared::plainly_changed().expect("the suite's paths are paths");

    assert_tells(&base, &head, &expected);
}

/// A tree whose tokens differ from one revision to the next for the same bytes fails the check that tokens follow bytes.
///
/// Scenario: the suite's base and head, each behind a tree whose tokens hold its own revision's id, are held to tokens that follow the bytes.
///
/// Expected behavior:
/// - the check panics at the first file that kept its bytes, `README.md`.
#[test]
#[should_panic(expected = "the tokens of `README.md` are equal exactly where its bytes are")]
fn a_tree_whose_tokens_differ_for_the_same_bytes_fails_the_check_that_tokens_follow_bytes() {
    let base = planted(&Prepared::base(), "r1", Lie::TokenOfTheRevision);
    let head = planted(&Prepared::head(), "r2", Lie::TokenOfTheRevision);

    assert_follows_bytes(&base, &head);
}

/// Two trees that differ in no file fail the check that tokens follow bytes, since one of its two cases is not met.
///
/// Scenario: the suite's base, in memory with no lie, is held with itself to tokens that follow the bytes.
///
/// Expected behavior:
/// - the check panics, saying that 18 files kept their bytes and 0 did not.
#[test]
#[should_panic(expected = "18 files kept their bytes and 0 did not")]
fn two_trees_that_differ_in_no_file_fail_the_check_that_tokens_follow_bytes() {
    let base = Prepared::base()
        .in_memory(Revision::Fixed("r1".to_owned()))
        .expect("a prepared tree stands in memory");

    assert_follows_bytes(&base, &base);
}

/// A tree that moves an empty file fails the check of what it tells.
///
/// Scenario: the suite's base and head, in which the empty `pkg/old_empty.py` is removed and an empty `pkg/sub/new_empty.py` added, each behind a tree that tells the two as a move, are held to the suite's plain answer.
///
/// Expected behavior:
/// - the check panics at what changed from the base to the head.
#[test]
#[should_panic(expected = "what changed from the base to the head")]
fn a_tree_that_moves_an_empty_file_fails_the_check_of_what_it_tells() {
    let base = planted(&Prepared::base(), "r1", Lie::MovesAnEmptyFile);
    let head = planted(&Prepared::head(), "r2", Lie::MovesAnEmptyFile);
    let expected = Prepared::plainly_changed().expect("the suite's paths are paths");

    assert_tells(&base, &head, &expected);
}
