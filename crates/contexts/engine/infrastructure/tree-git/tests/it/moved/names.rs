// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which files hold a name in git's pass of the files of the same name: a link and a nested tree that left or arrived hold their names, and score nothing; an empty file that left holds none, nor a link that git pairs with a link of its target.

use ports_suite::tree::Prepared;

use super::oracle::{assert_moves, lines, recorded};

/// Returns a base of `a/util.py`, twenty lines of ten bytes, and `a/other.py`, which holds nineteen of the head file's twenty lines; and a head of `c/util.py`, which keeps sixteen of the lines of `a/util.py` and adds four.
fn named() -> (Prepared, Prepared) {
    let base = Prepared::new()
        .file("a/util.py", lines("utila", 0, 20))
        .file(
            "a/other.py",
            lines("utila", 0, 16) + &lines("newer", 0, 3) + &lines("other", 0, 1),
        );
    let head = Prepared::new().file("c/util.py", lines("utila", 0, 16) + &lines("newer", 0, 4));
    (base, head)
}

/// An empty file that left holds no name, so the file of its name moves first.
///
/// Scenario: the base of `a/util.py` and `a/other.py`, with `b/util.py`, which holds no byte; the head of `c/util.py`, eight tenths alike to `a/util.py` and nineteen twentieths to `a/other.py`. The two are recorded and asked what changed.
///
/// Expected behavior:
/// - `a/util.py` is moved to `c/util.py` by likeness, its name held by no other file that left, and `a/other.py` and `b/util.py` are removed;
/// - the working tree tells the same as the head's revision, and `git` finds the same one move.
#[test]
fn an_empty_file_that_left_holds_no_name_so_the_file_of_its_name_moves_first() {
    let (base, head) = named();
    let recorded = recorded("moved-name-empty", &base.file("b/util.py", ""), &head);

    assert_moves(&recorded, &[("a/util.py", "c/util.py", false)]);
}

/// A link that left holds its name, so the file most alike moves.
///
/// Scenario: the base of `a/util.py` and `a/other.py`, with a link `l/util.py` to `a/util.py`; the head of `c/util.py`. The two are recorded and asked what changed.
///
/// Expected behavior:
/// - `a/other.py` is moved to `c/util.py` by likeness, since two things that left are named `util.py`, and `a/util.py` and the link are removed;
/// - the working tree tells the same as the head's revision, and `git` finds the same one move.
#[test]
fn a_link_that_left_holds_its_name_so_the_file_most_alike_moves() {
    let (base, head) = named();
    let base = base.link("l/util.py", "../a/util.py");
    let recorded = recorded("moved-name-link-left", &base, &head);

    assert_moves(&recorded, &[("a/other.py", "c/util.py", false)]);
}

/// A link that arrived holds its name, so the file most alike moves.
///
/// Scenario: the base of `a/util.py` and `a/other.py`; the head of `c/util.py`, with a link `l/util.py` to it. The two are recorded and asked what changed.
///
/// Expected behavior:
/// - `a/other.py` is moved to `c/util.py` by likeness, since two things that arrived are named `util.py`, and the link is added;
/// - the working tree tells the same as the head's revision, and `git` finds the same one move.
#[test]
fn a_link_that_arrived_holds_its_name_so_the_file_most_alike_moves() {
    let (base, head) = named();
    let head = head.link("l/util.py", "../c/util.py");
    let recorded = recorded("moved-name-link-arrived", &base, &head);

    assert_moves(&recorded, &[("a/other.py", "c/util.py", false)]);
}

/// A nested tree that left holds its name, so the file most alike moves.
///
/// Scenario: the base of `a/util.py` and `a/other.py`, with another repository's tree at `n/util.py`; the head of `c/util.py`. The two are recorded and asked what changed.
///
/// Expected behavior:
/// - `a/other.py` is moved to `c/util.py` by likeness, since two things that left are named `util.py`, and the nested tree is removed;
/// - the working tree tells the same as the head's revision, and `git` finds the same one move.
#[test]
fn a_nested_tree_that_left_holds_its_name_so_the_file_most_alike_moves() {
    let (base, head) = named();
    let recorded = recorded("moved-name-nested", &base.nested("n/util.py"), &head);

    assert_moves(&recorded, &[("a/other.py", "c/util.py", false)]);
}

/// A link moved to a link of the same target is no move, and holds no name after.
///
/// Scenario: the base of `a/util.py` and `a/other.py`, with a link `l/util.py` to `shared.py`; the head of `c/util.py`, with a link `m/util.py` to `shared.py` too. The two are recorded and asked what changed.
///
/// Expected behavior:
/// - `a/util.py` is moved to `c/util.py` by likeness: git pairs the two links first, by their one target, so that neither holds its name after, and here the two are removed and added rather than moved;
/// - the working tree tells the same as the head's revision, and `git` finds the same move of a file, beside its move of the link.
#[test]
fn a_link_moved_to_a_link_of_the_same_target_is_no_move_and_holds_no_name_after() {
    let (base, head) = named();
    let base = base.link("l/util.py", "shared.py");
    let head = head.link("m/util.py", "shared.py");
    let recorded = recorded("moved-name-link-moved", &base, &head);

    assert_moves(&recorded, &[("a/util.py", "c/util.py", false)]);
}
