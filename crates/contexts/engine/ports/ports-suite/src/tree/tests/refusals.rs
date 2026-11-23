// SPDX-License-Identifier: MIT OR Apache-2.0
//! The lies that the check of what a tree refuses must find.

use super::planted::{Lie, planted};
use crate::tree::{Prepared, assert_refuses};

/// A tree that gives bytes where nothing stands fails the check of what it refuses.
///
/// Scenario: the suite's base, behind a tree that gives no bytes, and no refusal, for `no/such/file.py`, is held to its refusals.
///
/// Expected behavior:
/// - the check panics at the bytes of `no/such/file.py`.
#[test]
#[should_panic(expected = "the bytes of `no/such/file.py`")]
fn a_tree_that_gives_bytes_where_nothing_stands_fails_the_check_of_what_it_refuses() {
    let prepared = Prepared::base();

    assert_refuses(
        &planted(&prepared, "r1", Lie::BytesWhereNothingStands),
        &prepared,
    );
}

/// A tree that gives a token where nothing stands fails the check of what it refuses.
///
/// Scenario: the suite's base, behind a tree that gives a token, and no refusal, for `no/such/file.py` asked alone, and refuses it asked with another path, is held to its refusals.
///
/// Expected behavior:
/// - the check panics at the token of `no/such/file.py`, asked alone.
#[test]
#[should_panic(expected = "the token of `no/such/file.py`, asked alone")]
fn a_tree_that_gives_a_token_where_nothing_stands_fails_the_check_of_what_it_refuses() {
    let prepared = Prepared::base();

    assert_refuses(
        &planted(&prepared, "r1", Lie::TokenWhereNothingStands),
        &prepared,
    );
}

/// A tree that gives bytes for a folder fails the check of what it refuses.
///
/// Scenario: the suite's base, behind a tree that gives no bytes, and no refusal, for a folder, and refuses `no/such/file.py` as it must, is held to its refusals.
///
/// Expected behavior:
/// - the check panics at the bytes of the first folder, `a`.
#[test]
#[should_panic(expected = "the bytes of `a`")]
fn a_tree_that_gives_bytes_for_a_folder_fails_the_check_of_what_it_refuses() {
    let prepared = Prepared::base();

    assert_refuses(&planted(&prepared, "r1", Lie::BytesForAFolder), &prepared);
}

/// A tree that reads through a link to a folder fails the check of what it refuses.
///
/// Scenario: the suite's base, behind a tree that reads through the link `links/folder`, which points at the folder `pkg`, as a disk does, is held to its refusals.
///
/// Expected behavior:
/// - the check panics at the bytes of `links/folder/__init__.py`, the first file that a disk reaches through the link.
#[test]
#[should_panic(expected = "the bytes of `links/folder/__init__.py`")]
fn a_tree_that_reads_through_a_link_to_a_folder_fails_the_check_of_what_it_refuses() {
    let prepared = Prepared::base();

    assert_refuses(&planted(&prepared, "r1", Lie::ReadsThroughALink), &prepared);
}

/// A tree that reads beneath a nested tree fails the check of what it refuses.
///
/// Scenario: the suite's base, behind a tree that gives bytes for a path beneath a nested tree, is held to its refusals.
///
/// Expected behavior:
/// - the check panics at the bytes of `vendor/kept/inside.py`.
#[test]
#[should_panic(expected = "the bytes of `vendor/kept/inside.py`")]
fn a_tree_that_reads_beneath_a_nested_tree_fails_the_check_of_what_it_refuses() {
    let prepared = Prepared::base();

    assert_refuses(
        &planted(&prepared, "r1", Lie::ReadsBeneathANestedTree),
        &prepared,
    );
}

/// A tree that reads beneath a file fails the check of what it refuses.
///
/// Scenario: the suite's base, behind a tree that gives a file's bytes for any path beneath the file, is held to its refusals.
///
/// Expected behavior:
/// - the check panics at the bytes of `README.md/inside.py`.
#[test]
#[should_panic(expected = "the bytes of `README.md/inside.py`")]
fn a_tree_that_reads_beneath_a_file_fails_the_check_of_what_it_refuses() {
    let prepared = Prepared::base();

    assert_refuses(&planted(&prepared, "r1", Lie::ReadsBeneathAFile), &prepared);
}

/// A tree that folds case fails the check of what it refuses.
///
/// Scenario: the suite's base, behind a tree that answers a path spelled in another case, as a disk that folds case does, is held to its refusals.
///
/// Expected behavior:
/// - the check panics at the bytes of `readme.MD`, the first prepared path spelled in the other case.
#[test]
#[should_panic(expected = "the bytes of `readme.MD`")]
fn a_tree_that_folds_case_fails_the_check_of_what_it_refuses() {
    let prepared = Prepared::base();

    assert_refuses(&planted(&prepared, "r1", Lie::FoldsCase), &prepared);
}

/// A tree that folds the two spellings of a letter fails the check of what it refuses.
///
/// Scenario: the suite's base, behind a tree that answers `pkg/café.py` spelled with `e` and a combining accent, as a disk that folds Unicode's two spellings does, is held to its refusals.
///
/// Expected behavior:
/// - the check panics at the bytes of the path spelled with its letter decomposed.
#[test]
#[should_panic(expected = "the bytes of `pkg/cafe\u{301}.py`")]
fn a_tree_that_folds_the_two_spellings_of_a_letter_fails_the_check_of_what_it_refuses() {
    let prepared = Prepared::base();

    assert_refuses(&planted(&prepared, "r1", Lie::FoldsMarks), &prepared);
}

/// A tree that reads through a link fails the check of what it refuses.
///
/// Scenario: the suite's base, behind a tree that gives bytes for a link, is held to its refusals.
///
/// Expected behavior:
/// - the check panics at the bytes of the first link, `links/escape`.
#[test]
#[should_panic(expected = "the bytes of `links/escape`")]
fn a_tree_that_reads_through_a_link_fails_the_check_of_what_it_refuses() {
    let prepared = Prepared::base();

    assert_refuses(&planted(&prepared, "r1", Lie::FollowsLinks), &prepared);
}

/// A tree that gives a token for a link fails the check of what it refuses.
///
/// Scenario: the suite's base, behind a tree that gives a token for a link, is held to its refusals.
///
/// Expected behavior:
/// - the check panics at the token of the first link, `links/escape`.
#[test]
#[should_panic(expected = "the token of `links/escape`")]
fn a_tree_that_gives_a_token_for_a_link_fails_the_check_of_what_it_refuses() {
    let prepared = Prepared::base();

    assert_refuses(&planted(&prepared, "r1", Lie::TokenForALink), &prepared);
}

/// A tree that gives bytes for a nested tree fails the check of what it refuses.
///
/// Scenario: the suite's base, behind a tree that gives bytes for a nested tree, is held to its refusals.
///
/// Expected behavior:
/// - the check panics at the bytes of the first nested tree, `vendor/kept`.
#[test]
#[should_panic(expected = "the bytes of `vendor/kept`")]
fn a_tree_that_gives_bytes_for_a_nested_tree_fails_the_check_of_what_it_refuses() {
    let prepared = Prepared::base();

    assert_refuses(
        &planted(&prepared, "r1", Lie::BytesForANestedTree),
        &prepared,
    );
}

/// A tree that reads names as another system does fails the check of what it refuses.
///
/// Scenario: the suite's base, behind a tree that takes `\` for a separator, follows a `..`, drops a `.` or a space at a name's end and takes `::$DATA` for the file's own stream, is held to its refusals.
///
/// Expected behavior:
/// - the check panics at the bytes of `README.md.`, the first prepared file with a `.` after it.
#[test]
#[should_panic(expected = "the bytes of `README.md.`")]
fn a_tree_that_reads_names_as_another_system_does_fails_the_check_of_what_it_refuses() {
    let prepared = Prepared::base();

    assert_refuses(
        &planted(&prepared, "r1", Lie::ReadsNamesAsAnotherSystem),
        &prepared,
    );
}

/// A tree that gives a token beneath a nested tree when asked with other paths fails the check of what it refuses.
///
/// Scenario: the suite's base, behind a tree that refuses a path beneath a nested tree asked alone, and gives a token for it asked with another path, is held to its refusals.
///
/// Expected behavior:
/// - the check panics at the token of `vendor/kept/inside.py`, asked after a file.
#[test]
#[should_panic(expected = "the token of `vendor/kept/inside.py`, asked after a file")]
fn a_tree_that_gives_a_token_beneath_a_nested_tree_when_asked_with_other_paths_fails_the_check() {
    let prepared = Prepared::base();

    assert_refuses(
        &planted(&prepared, "r1", Lie::TokenBeneathANestedTreeAskedWithOthers),
        &prepared,
    );
}

/// A tree that gives a token beneath a link when asked with other paths fails the check of what it refuses.
///
/// Scenario: the suite's base, behind a tree that refuses a path beneath a link asked alone, and gives a token for it asked with another path, is held to its refusals.
///
/// Expected behavior:
/// - the check panics at the token of `links/folder/__init__.py`, the first path beneath a link, asked after a file.
#[test]
#[should_panic(expected = "the token of `links/folder/__init__.py`, asked after a file")]
fn a_tree_that_gives_a_token_beneath_a_link_when_asked_with_other_paths_fails_the_check() {
    let prepared = Prepared::base();

    assert_refuses(
        &planted(&prepared, "r1", Lie::TokenBeneathALinkAskedWithOthers),
        &prepared,
    );
}
