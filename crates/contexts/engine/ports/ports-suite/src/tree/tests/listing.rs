// SPDX-License-Identifier: MIT OR Apache-2.0
//! The lies that the checks of a tree's listing must find.

use ports::Revision;

use super::planted::{Lie, planted};
use crate::tree::{Prepared, assert_gives_bytes_to_threads, assert_holds, assert_tokens_as_asked};

/// A tree that lists its entries last path first fails the check of what it holds.
///
/// Scenario: the suite's base, behind a tree that lists its entries last path first, is held to what was prepared.
///
/// Expected behavior:
/// - the check panics, saying that the entries stand in the order of their paths.
#[test]
#[should_panic(expected = "the entries stand in the order of their paths")]
fn a_tree_that_lists_its_entries_last_path_first_fails_the_check_of_what_it_holds() {
    let prepared = Prepared::base();

    assert_holds(&planted(&prepared, "r1", Lie::Unordered), &prepared);
}

/// A tree that lists its entries folder by folder fails the check of what it holds.
///
/// Scenario: the suite's base, which holds `a-b.py` and `a.py` beside the folder `a`, behind a tree that lists each folder's names in order as it descends, so that `a/x.py` comes before `a-b.py`, is held to what was prepared.
///
/// Expected behavior:
/// - the check panics, saying that the entries stand in the order of their paths.
#[test]
#[should_panic(expected = "the entries stand in the order of their paths")]
fn a_tree_that_lists_its_entries_folder_by_folder_fails_the_check_of_what_it_holds() {
    let prepared = Prepared::base();

    assert_holds(&planted(&prepared, "r1", Lie::FolderByFolder), &prepared);
}

/// A tree that lists an entry fewer fails the check of what it holds.
///
/// Scenario: the suite's base, behind a tree that lists every entry but its last, is held to what was prepared.
///
/// Expected behavior:
/// - the check panics, saying that the entries are the prepared ones.
#[test]
#[should_panic(expected = "the entries are the prepared ones")]
fn a_tree_that_lists_an_entry_fewer_fails_the_check_of_what_it_holds() {
    let prepared = Prepared::base();

    assert_holds(&planted(&prepared, "r1", Lie::DropsAnEntry), &prepared);
}

/// A tree that gives other bytes fails the check of what it holds.
///
/// Scenario: the suite's base, behind a tree that gives each file's bytes with one byte more, is held to what was prepared.
///
/// Expected behavior:
/// - the check panics at the bytes of the first file, `README.md`.
#[test]
#[should_panic(expected = "the bytes of `README.md`")]
fn a_tree_that_gives_other_bytes_fails_the_check_of_what_it_holds() {
    let prepared = Prepared::base();

    assert_holds(&planted(&prepared, "r1", Lie::OtherBytes), &prepared);
}

/// A tree that gives a token fewer than the paths asked fails the check of what it holds.
///
/// Scenario: the suite's base, behind a tree that gives one token fewer than the paths that it is asked for, is held to what was prepared.
///
/// Expected behavior:
/// - the check panics, saying that there is one token for each path asked.
#[test]
#[should_panic(expected = "one token for each path asked")]
fn a_tree_that_gives_a_token_fewer_than_the_paths_asked_fails_the_check_of_what_it_holds() {
    let prepared = Prepared::base();

    assert_holds(&planted(&prepared, "r1", Lie::OneTokenFewer), &prepared);
}

/// A tree that gives every file one token fails the check of what it holds.
///
/// Scenario: the suite's base, behind a tree whose every token is the same, is held to what was prepared.
///
/// Expected behavior:
/// - the check panics at the first two files of other bytes, `README.md` and `a-b.py`, whose tokens are equal.
#[test]
#[should_panic(
    expected = "the tokens of `README.md` and `a-b.py` are equal exactly where their bytes are"
)]
fn a_tree_that_gives_every_file_one_token_fails_the_check_of_what_it_holds() {
    let prepared = Prepared::base();

    assert_holds(&planted(&prepared, "r1", Lie::OneToken), &prepared);
}

/// A tree whose tokens hold the path fails the check of what it holds, at its first two files of the same bytes.
///
/// Scenario: the suite's base, which holds two empty files, `pkg/__init__.py` and `pkg/old_empty.py`, and two files of one line, `pkg/twin_a.py` and `pkg/twin_b.py`, behind a tree whose token is the file's path and its bytes, is held to what was prepared.
///
/// Expected behavior:
/// - the check panics at the two empty files, the first two of the same bytes, whose tokens differ.
#[test]
#[should_panic(
    expected = "the tokens of `pkg/__init__.py` and `pkg/old_empty.py` are equal exactly where their bytes are"
)]
fn a_tree_whose_tokens_hold_the_path_fails_the_check_of_what_it_holds() {
    let prepared = Prepared::base();

    assert_holds(&planted(&prepared, "r1", Lie::TokenOfThePath), &prepared);
}

/// A tree that gives its tokens in the order of the paths fails the check of tokens as asked.
///
/// Scenario: the suite's base, behind a tree that gives its tokens in the order of the paths whatever order was asked, is asked for its tokens last path first.
///
/// Expected behavior:
/// - the check panics, saying that the tokens stand in the order asked.
#[test]
#[should_panic(expected = "the tokens stand in the order asked")]
fn a_tree_that_gives_its_tokens_in_the_order_of_the_paths_fails_the_check_of_tokens_as_asked() {
    let prepared = Prepared::base();

    assert_tokens_as_asked(&planted(&prepared, "r1", Lie::TokensInPathOrder), &prepared);
}

/// A tree that answers once a path asked twice fails the check of tokens as asked.
///
/// Scenario: the suite's base, behind a tree that gives one token for a path however often the path was asked, is asked for its first file twice among the others.
///
/// Expected behavior:
/// - the check panics, saying that there is one token for each path asked, a path asked twice answered twice.
#[test]
#[should_panic(expected = "one token for each path asked, a path asked twice answered twice")]
fn a_tree_that_answers_once_a_path_asked_twice_fails_the_check_of_tokens_as_asked() {
    let prepared = Prepared::base();

    assert_tokens_as_asked(&planted(&prepared, "r1", Lie::TokensOncePerPath), &prepared);
}

/// A tree that refuses for the last path that is no file fails the check of tokens as asked.
///
/// Scenario: the suite's base, behind a tree that refuses for the last path asked that is no file, is asked for a file and then for two paths that it does not hold.
///
/// Expected behavior:
/// - the check panics, saying that the refusal is for the first path asked that is no file.
#[test]
#[should_panic(expected = "the refusal is for the first path asked that is no file")]
fn a_tree_that_refuses_for_the_last_path_that_is_no_file_fails_the_check_of_tokens_as_asked() {
    let prepared = Prepared::base();

    assert_tokens_as_asked(
        &planted(&prepared, "r1", Lie::RefusesTheLastPath),
        &prepared,
    );
}

/// A tree of one file is not held to an order of tokens.
///
/// Scenario: a prepared tree of the one file `only.py` stands in memory, with no lie, and is held to tokens as asked.
///
/// Expected behavior:
/// - the check panics, saying that the prepared tree holds two files or more.
#[test]
#[should_panic(expected = "the prepared tree holds two files or more")]
fn a_tree_of_one_file_is_not_held_to_an_order_of_tokens() {
    let prepared = Prepared::new().file("only.py", "only = True\n");
    let tree = prepared
        .in_memory(Revision::Working)
        .expect("a prepared tree stands in memory");

    assert_tokens_as_asked(&tree, &prepared);
}

/// A tree that lists its entries by signed bytes fails the check of what it holds.
///
/// Scenario: the suite's base, which holds `pkg/cafz.py` beside `pkg/café.py`, whose letter's first byte is above 127, behind a tree that sorts its paths with each byte read as signed, is held to what was prepared.
///
/// Expected behavior:
/// - the check panics, saying that the entries stand in the order of their paths.
#[test]
#[should_panic(expected = "the entries stand in the order of their paths")]
fn a_tree_that_lists_its_entries_by_signed_bytes_fails_the_check_of_what_it_holds() {
    let prepared = Prepared::base();

    assert_holds(
        &planted(&prepared, "r1", Lie::SortsBySignedBytes),
        &prepared,
    );
}

/// A tree that lists its entries by their decomposed spelling fails the check of what it holds.
///
/// Scenario: the suite's base, which holds `pkg/cafz.py` beside `pkg/café.py`, behind a tree that sorts its paths with each composed letter decomposed, so that `café` comes before `cafz`, is held to what was prepared.
///
/// Expected behavior:
/// - the check panics, saying that the entries stand in the order of their paths.
#[test]
#[should_panic(expected = "the entries stand in the order of their paths")]
fn a_tree_that_lists_its_entries_by_their_decomposed_spelling_fails_the_check_of_what_it_holds() {
    let prepared = Prepared::base();

    assert_holds(
        &planted(&prepared, "r1", Lie::SortsByTheDecomposedSpelling),
        &prepared,
    );
}

/// A tree that lists a link as a file fails the check of what it holds.
///
/// Scenario: the suite's base, behind a tree that lists each of its three links as a file, at the link's own path, is held to what was prepared.
///
/// Expected behavior:
/// - the check panics, saying that the entries are the prepared ones.
#[test]
#[should_panic(expected = "the entries are the prepared ones")]
fn a_tree_that_lists_a_link_as_a_file_fails_the_check_of_what_it_holds() {
    let prepared = Prepared::base();

    assert_holds(&planted(&prepared, "r1", Lie::LinkAsAFile), &prepared);
}

/// A tree that lists a link with another target fails the check of what it holds.
///
/// Scenario: the suite's base, behind a tree that lists each link with one byte more in its target, is held to what was prepared.
///
/// Expected behavior:
/// - the check panics, saying that the entries are the prepared ones.
#[test]
#[should_panic(expected = "the entries are the prepared ones")]
fn a_tree_that_lists_a_link_with_another_target_fails_the_check_of_what_it_holds() {
    let prepared = Prepared::base();

    assert_holds(
        &planted(&prepared, "r1", Lie::LinkToAnotherTarget),
        &prepared,
    );
}

/// A tree that looks for presence before kind fails the check of tokens as asked.
///
/// Scenario: the suite's base, behind a tree that, asked for several paths, refuses first for one that is not there, is asked for the link `links/escape` and then for `no/such/file.py`.
///
/// Expected behavior:
/// - the check panics, saying that the refusal is for what is no file, asked before a path that is not there.
#[test]
#[should_panic(
    expected = "the refusal is for what is no file, asked before a path that is not there"
)]
fn a_tree_that_looks_for_presence_before_kind_fails_the_check_of_tokens_as_asked() {
    let prepared = Prepared::base();

    assert_tokens_as_asked(
        &planted(&prepared, "r1", Lie::PresenceBeforeKind),
        &prepared,
    );
}

/// A tree that refuses the file asked after a link fails the check of tokens as asked.
///
/// Scenario: the suite's base, behind a tree that, asked for a link and then for a file, refuses the file as no such file, is asked for `links/escape` and then for `README.md`.
///
/// Expected behavior:
/// - the check panics, saying that the refusal is for what is no file, asked before a file.
#[test]
#[should_panic(expected = "the refusal is for what is no file, asked before a file")]
fn a_tree_that_refuses_the_file_asked_after_a_link_fails_the_check_of_tokens_as_asked() {
    let prepared = Prepared::base();

    assert_tokens_as_asked(
        &planted(&prepared, "r1", Lie::LinkThenAFileRefusesTheFile),
        &prepared,
    );
}

/// A tree that gives its files' bytes on the thread that made it alone fails the check of the bytes asked from several threads.
///
/// Scenario: the suite's base, behind a tree that refuses the bytes of its files on every thread but the one that made it, is held to what was prepared, and then asked for its files' bytes from several threads at once.
///
/// Expected behavior:
/// - it holds what was prepared, asked from the thread that made it;
/// - the check of the bytes asked from several threads panics at the bytes of the first file, `README.md`.
#[test]
#[should_panic(expected = "the bytes of `README.md`, asked from several threads at once")]
fn a_tree_that_gives_its_bytes_on_its_own_thread_alone_fails_the_check_of_the_bytes_asked_from_threads()
 {
    let prepared = Prepared::base();
    let tree = planted(&prepared, "r1", Lie::BytesOnItsOwnThread);

    assert_holds(&tree, &prepared);
    assert_gives_bytes_to_threads(&tree, &prepared);
}

/// A tree of one file is not held to the bytes asked from several threads.
///
/// Scenario: a prepared tree of the one file `only.py` stands in memory, with no lie, and is asked for its files' bytes from several threads at once.
///
/// Expected behavior:
/// - the check panics, saying that the prepared tree holds two files or more.
#[test]
#[should_panic(expected = "the prepared tree holds two files or more")]
fn a_tree_of_one_file_is_not_held_to_the_bytes_asked_from_threads() {
    let prepared = Prepared::new().file("only.py", "only = True\n");
    let tree = prepared
        .in_memory(Revision::Working)
        .expect("a prepared tree stands in memory");

    assert_gives_bytes_to_threads(&tree, &prepared);
}
