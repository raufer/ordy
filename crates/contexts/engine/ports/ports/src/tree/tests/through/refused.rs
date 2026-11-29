// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of entries that are no tree's, which are given no reading,
//! against 1.66 of `docs/spec/graph.md`.

use super::super::given::path;
use super::{file, link, nested};
use crate::tree::{Entry, NotATree, read_through};

/// Returns `entries` in the reverse order.
fn reversed(entries: &[Entry]) -> Vec<Entry> {
    entries.iter().rev().cloned().collect()
}

/// Returns why `entries` are given no reading, or nothing where they are
/// given one.
fn refused(entries: &[Entry]) -> Option<NotATree> {
    read_through(entries).err()
}

/// Entries that give one path twice are given no reading, and the answer names that path.
///
/// Scenario: the entries are `lib/a.py`, and `app/main.py` twice, once as a file and once as a link to `../lib/a.py`. They are read as given, and again in the reverse order.
///
/// Expected behavior:
/// - in both orders the answer is that the entries are no tree's, with `app/main.py` as given twice.
#[test]
fn entries_that_give_a_path_twice_are_given_no_reading() {
    let entries = [
        file("lib/a.py"),
        file("app/main.py"),
        link("app/main.py", "../lib/a.py"),
    ];

    let answers = [refused(&entries), refused(&reversed(&entries))];

    let twice = Some(NotATree::Twice(path("app/main.py")));
    assert_eq!(answers, [twice.clone(), twice]);
}

/// Entries that hold a path beneath a file, a link or a nested tree are given no reading, and the answer names the path beneath.
///
/// Scenario: the members are three lists of entries: `notes`, a file, with `notes/draft.md`; `cfg`, a link to `conf`, with `cfg-old`, `cfg/base.toml` and `conf/base.toml`, so that a path stands between the link and the one beneath it in the order of paths; and `vendor`, a nested tree, with `vendor/lib/x.py`.
///
/// Expected behavior:
/// - the first names `notes/draft.md` as lying beneath an entry, the second `cfg/base.toml`, and the third `vendor/lib/x.py`.
#[test]
fn entries_that_hold_a_path_beneath_a_file_a_link_or_a_nested_tree_are_given_no_reading() {
    let beneath_a_file = [file("notes"), file("notes/draft.md")];
    let beneath_a_link = [
        link("cfg", "conf"),
        file("cfg-old"),
        file("cfg/base.toml"),
        file("conf/base.toml"),
    ];
    let beneath_a_nested_tree = [nested("vendor"), file("vendor/lib/x.py")];

    let answers = [
        refused(&beneath_a_file),
        refused(&beneath_a_link),
        refused(&beneath_a_nested_tree),
    ];

    let beneath = |at: &str| Some(NotATree::Beneath(path(at)));
    assert_eq!(
        answers,
        [
            beneath("notes/draft.md"),
            beneath("cfg/base.toml"),
            beneath("vendor/lib/x.py"),
        ]
    );
}

/// Where several paths show that entries are no tree's, the answer names the first in the order of paths, byte by byte, whatever order the entries are given in, and a path that is given twice and lies beneath an entry as given twice.
///
/// Scenario: the members are three lists of entries, each read as given and in the reverse order: `tools`, a nested tree, with `tools/run.py` and `tools/zz.py` beneath it, and `app/main.py` twice; `m`, a file, with `m/k.py` twice beneath it; and `q`, a file, with `q/b/c` and `q/b-c` beneath it, of which `q/b-c` is the first byte by byte though `q/b` is the first folder by folder.
///
/// Expected behavior:
/// - the first names `app/main.py` as given twice, in both orders;
/// - the second names `m/k.py` as given twice, in both orders;
/// - the third names `q/b-c` as lying beneath an entry, in both orders.
#[test]
fn the_first_path_that_shows_it_is_named_whatever_order_the_entries_are_given_in() {
    let several = [
        nested("tools"),
        file("tools/zz.py"),
        file("tools/run.py"),
        file("app/main.py"),
        file("app/main.py"),
    ];
    let both = [file("m/k.py"), file("m"), file("m/k.py")];
    let by_bytes = [file("q/b/c"), file("q"), file("q/b-c")];

    let answers = [
        (refused(&several), refused(&reversed(&several))),
        (refused(&both), refused(&reversed(&both))),
        (refused(&by_bytes), refused(&reversed(&by_bytes))),
    ];

    let twice = |at: &str| Some(NotATree::Twice(path(at)));
    let beneath = Some(NotATree::Beneath(path("q/b-c")));
    assert_eq!(
        answers,
        [
            (twice("app/main.py"), twice("app/main.py")),
            (twice("m/k.py"), twice("m/k.py")),
            (beneath.clone(), beneath),
        ]
    );
}

/// Entries that are a tree's are given a reading, however their paths open alike.
///
/// Scenario: the entries are `a`, a file, `a-b/x.py` and `a.d/y.py`, whose folders' names open with the file's name, and `ab`, a link to `a`.
///
/// Expected behavior:
/// - the entries are given a reading: nothing is refused.
#[test]
fn entries_whose_names_open_alike_and_none_beneath_another_are_given_a_reading() {
    let entries = [
        file("a"),
        file("a-b/x.py"),
        file("a.d/y.py"),
        link("ab", "a"),
    ];

    let answer = refused(&entries);

    assert_eq!(answer, None);
}
