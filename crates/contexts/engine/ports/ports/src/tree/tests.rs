// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of a tree's own types: how a path is taken and refused, the
//! plain comparison of two trees, and each refusal's text. A tree here is
//! the in-memory form, and each expected value is written out from the
//! rules that the types' docs state.

use super::{Carried, Changes, MemoryTree, Moved, Revision, Tree, TreeError, TreePath};

/// Returns the path that `text` spells.
fn path(text: &str) -> TreePath {
    TreePath::new(text).expect("the path names a place inside a tree")
}

/// Returns a tree at the working revision that holds nothing.
fn tree() -> MemoryTree {
    MemoryTree::new(Revision::Working)
}

/// A path from the tree's top is taken as its bytes.
///
/// Scenario: `pkg/sub/mod.py`, and the one name `README.md`, are each given as a path.
///
/// Expected behavior:
/// - each is taken, and gives back the bytes and the text that it was given.
#[test]
fn a_path_from_the_top_is_taken_as_its_bytes() {
    for text in ["pkg/sub/mod.py", "README.md"] {
        let taken = TreePath::new(text).expect("a path from the top is taken");

        assert_eq!(
            (taken.as_bytes(), taken.text()),
            (text.as_bytes(), Some(text)),
            "{text}"
        );
    }
}

/// Bytes that name no place inside a tree are refused as outside it.
///
/// Scenario: the members are eight spellings, written out here: no bytes at all; a path from the file system's top; one that ends with `/`; one with an empty part; `.` alone; one with a part `.`; one that climbs with `..`; and one that holds a NUL byte.
///
/// Expected behavior:
/// - each is refused as outside the tree, with the bytes that were given.
#[test]
fn bytes_that_name_no_place_inside_a_tree_are_refused_as_outside_it() {
    let spellings: [&[u8]; 8] = [
        b"",
        b"/etc/passwd",
        b"pkg/",
        b"pkg//mod.py",
        b".",
        b"pkg/./mod.py",
        b"pkg/../../etc/passwd",
        b"pkg/\0.py",
    ];

    for spelling in spellings {
        let refusal = TreePath::new(spelling);

        assert_eq!(
            refusal,
            Err(TreeError::Outside {
                path: spelling.to_vec()
            }),
            "{}",
            spelling.escape_ascii()
        );
    }
}

/// A name that only resembles a climb is a name like any other.
///
/// Scenario: `...`, `..py` and `pkg/.hidden` are each given as a path: none has a part that is `.` or `..`.
///
/// Expected behavior:
/// - each is taken.
#[test]
fn a_name_that_only_resembles_a_climb_is_taken() {
    for text in ["...", "..py", "pkg/.hidden"] {
        assert_eq!(
            TreePath::new(text).map(|taken| taken.as_bytes().to_vec()),
            Ok(text.as_bytes().to_vec()),
            "{text}"
        );
    }
}

/// A path that is not UTF-8 is named by its bytes, and has no text.
///
/// Scenario: the bytes `pkg/caf`, `0xE9`, `.py`, a name in Latin-1, are given as a path.
///
/// Expected behavior:
/// - the path is taken, and gives back the same bytes;
/// - it has no text;
/// - it is written for a person as `pkg/caf\xe9.py`.
#[test]
fn a_path_that_is_not_utf_8_is_named_by_its_bytes_and_has_no_text() {
    let bytes = b"pkg/caf\xe9.py";

    let taken = TreePath::new(bytes.as_slice()).expect("bytes that are not UTF-8 are a path");

    assert_eq!(taken.as_bytes(), bytes);
    assert_eq!(taken.text(), None);
    assert_eq!(taken.to_string(), r"pkg/caf\xe9.py");
}

/// Paths are ordered byte by byte, which for text is code point by code point.
///
/// Scenario: four paths are sorted: `a/b`, `a.py`, `a-b` and `é`, whose first bytes after `a` are `/` (0x2F), `.` (0x2E) and `-` (0x2D), and whose last opens with 0xC3.
///
/// Expected behavior:
/// - the order is `a-b`, `a.py`, `a/b`, `é`.
#[test]
fn paths_are_ordered_byte_by_byte() {
    let mut paths = vec![path("a/b"), path("a.py"), path("a-b"), path("é")];

    paths.sort();

    assert_eq!(paths, [path("a-b"), path("a.py"), path("a/b"), path("é")]);
}

/// The plain comparison tells what was added, removed and changed.
///
/// Scenario: a base holds `kept.py`, `edited.py` and `gone.py`; the head holds `kept.py` with the same bytes, `edited.py` with other bytes, and `added.py`, whose bytes no file of the base has.
///
/// Expected behavior:
/// - `added.py` is added, `gone.py` removed and `edited.py` changed, and nothing is moved;
/// - the head compared with itself changed in nothing.
#[test]
fn the_plain_comparison_tells_what_was_added_removed_and_changed() {
    let base = tree()
        .with_file(path("kept.py"), "kept")
        .with_file(path("edited.py"), "one")
        .with_file(path("gone.py"), "gone");
    let head = tree()
        .with_file(path("kept.py"), "kept")
        .with_file(path("edited.py"), "two")
        .with_file(path("added.py"), "added");

    let changes = head.changed_since(&base);

    assert_eq!(
        changes,
        Ok(Changes {
            added: vec![path("added.py")],
            removed: vec![path("gone.py")],
            changed: vec![path("edited.py")],
            moved: Vec::new(),
        })
    );
    assert_eq!(
        head.changed_since(&head).map(|changes| changes.is_empty()),
        Ok(true)
    );
}

/// The same bytes at another path are a move that carried them whole.
///
/// Scenario: a base holds `a/one.py` and `a/two.py` with the same bytes, and `z.py` with other bytes; the head holds those same bytes at `b/one.py` and `b/two.py`, and the bytes of `z.py` at no path, with `new.py` of bytes that the base has nowhere.
///
/// Expected behavior:
/// - the two files of the same bytes are moved in the order of their paths, `a/one.py` to `b/one.py` and `a/two.py` to `b/two.py`, each carried whole;
/// - `z.py` is removed and `new.py` added, and nothing is changed;
/// - with no move, the four paths of the moves are two removals and two additions beside those.
#[test]
fn the_same_bytes_at_another_path_are_a_move_that_carried_them_whole() {
    let base = tree()
        .with_file(path("a/one.py"), "same")
        .with_file(path("a/two.py"), "same")
        .with_file(path("z.py"), "left");
    let head = tree()
        .with_file(path("b/one.py"), "same")
        .with_file(path("b/two.py"), "same")
        .with_file(path("new.py"), "arrived");

    let changes = head
        .changed_since(&base)
        .expect("two trees in memory are compared");

    let moved = |from, to| Moved {
        from: path(from),
        to: path(to),
        carried: Carried::Whole,
    };
    assert_eq!(
        changes.moved,
        [moved("a/one.py", "b/one.py"), moved("a/two.py", "b/two.py")]
    );
    assert_eq!(
        (&changes.added, &changes.removed, &changes.changed),
        (&vec![path("new.py")], &vec![path("z.py")], &Vec::new())
    );
    assert_eq!(
        changes.with_no_move(),
        Changes {
            added: vec![path("b/one.py"), path("b/two.py"), path("new.py")],
            removed: vec![path("a/one.py"), path("a/two.py"), path("z.py")],
            changed: Vec::new(),
            moved: Vec::new(),
        }
    );
}

/// More files that left than arrived with the same bytes leave the rest removed.
///
/// Scenario: a base holds `a.py`, `b.py` and `c.py` with the same bytes; the head holds those bytes at `x.py` alone.
///
/// Expected behavior:
/// - `a.py`, the first path, is moved to `x.py`;
/// - `b.py` and `c.py` are removed, and nothing is added.
#[test]
fn more_files_that_left_than_arrived_leave_the_rest_removed() {
    let base = tree()
        .with_file(path("a.py"), "same")
        .with_file(path("b.py"), "same")
        .with_file(path("c.py"), "same");
    let head = tree().with_file(path("x.py"), "same");

    let changes = head
        .changed_since(&base)
        .expect("two trees in memory are compared");

    assert_eq!(
        changes.moved,
        [Moved {
            from: path("a.py"),
            to: path("x.py"),
            carried: Carried::Whole
        }]
    );
    assert_eq!(
        (changes.removed, changes.added),
        (vec![path("b.py"), path("c.py")], Vec::new())
    );
}

/// Files are paired by their bytes, whatever the order of their paths.
///
/// Scenario: the members are two pairs of trees, in each of which two files move and the paths and the bytes stand in opposite orders, on the side that the files left in the first pair and on the side that they reached in the second: `a.py` of `zz` and `b.py` of `aa` become `x.py` of `aa` and `y.py` of `zz`; and `a.py` of `aa` and `b.py` of `zz` become `x.py` of `zz` and `y.py` of `aa`.
///
/// Expected behavior:
/// - in each pair, `a.py` is moved to `y.py` and `b.py` to `x.py`, each carried whole, and nothing is added, removed or changed.
#[test]
fn files_are_paired_by_their_bytes_whatever_the_order_of_their_paths() {
    let pairs = [
        [
            ("a.py", "zz"),
            ("b.py", "aa"),
            ("x.py", "aa"),
            ("y.py", "zz"),
        ],
        [
            ("a.py", "aa"),
            ("b.py", "zz"),
            ("x.py", "zz"),
            ("y.py", "aa"),
        ],
    ];

    for [first, second, third, fourth] in pairs {
        let base = tree()
            .with_file(path(first.0), first.1)
            .with_file(path(second.0), second.1);
        let head = tree()
            .with_file(path(third.0), third.1)
            .with_file(path(fourth.0), fourth.1);

        let changes = head.changed_since(&base);

        let moved = |from, to| Moved {
            from: path(from),
            to: path(to),
            carried: Carried::Whole,
        };
        assert_eq!(
            changes,
            Ok(Changes {
                moved: vec![moved("a.py", "y.py"), moved("b.py", "x.py")],
                ..Changes::default()
            }),
            "{first:?} {second:?}"
        );
    }
}

/// A place whose kind or whose link's target differs is changed, and a link is never a move.
///
/// Scenario: a base holds a link `link` to `a.py`, a file `swap`, a nested tree `vendor`, and a link `old` to `t`; the head holds `link` to `b.py`, a link `swap` to `a.py`, a file `vendor`, a link `new` to `t`, and a file `copy.txt` whose bytes are `t`, the text of the old link's target.
///
/// Expected behavior:
/// - `link`, `swap` and `vendor` are changed;
/// - `old` is removed, and `new` and `copy.txt` added, with no move, though the two links state one target and the file holds its text.
#[test]
fn a_place_whose_kind_or_target_differs_is_changed_and_a_link_is_never_a_move() {
    let base = tree()
        .with_link(path("link"), "a.py")
        .with_file(path("swap"), "a file")
        .with_nested(path("vendor"))
        .with_link(path("old"), "t");
    let head = tree()
        .with_link(path("link"), "b.py")
        .with_link(path("swap"), "a.py")
        .with_file(path("vendor"), "a file")
        .with_link(path("new"), "t")
        .with_file(path("copy.txt"), "t");

    let changes = head.changed_since(&base);

    assert_eq!(
        changes,
        Ok(Changes {
            added: vec![path("copy.txt"), path("new")],
            removed: vec![path("old")],
            changed: vec![path("link"), path("swap"), path("vendor")],
            moved: Vec::new(),
        })
    );
}

/// Each refusal says what happened and what to do, with the name or the path that it is about.
///
/// Scenario: the members are the seven alternatives of the tree's error, each made with `r1`, `pkg/mod.py`, the bytes `../x` or `/srv/code` as its alternative takes, and written as text.
///
/// Expected behavior:
/// - each text is exactly the one written beside it here.
#[test]
fn each_refusal_says_what_happened_and_what_to_do() {
    let revision = || "r1".to_owned();
    let cases = [
        (
            TreeError::NoSuchRevision {
                revision: revision(),
            },
            "No revision `r1` is there. Name a revision that the repository holds.",
        ),
        (
            TreeError::Shallow {
                revision: revision(),
            },
            "The clone is shallow and holds no revision `r1`, which may stand before the cut of its history. Fetch more of the history, or name a revision that the clone holds.",
        ),
        (
            TreeError::Outside {
                path: b"../x".to_vec(),
            },
            "`../x` names no place inside a tree. Give a path from the tree's top, with `/` between its parts and no part that is empty, `.` or `..`.",
        ),
        (
            TreeError::NoSuchFile {
                path: path("pkg/mod.py"),
            },
            "The tree holds no file at `pkg/mod.py`. Ask for a path that the tree lists as a file.",
        ),
        (
            TreeError::NotAFile {
                path: path("pkg/mod.py"),
            },
            "`pkg/mod.py` is a link or a nested tree, and neither is followed. Ask for a path that the tree lists as a file.",
        ),
        (
            TreeError::NoRepository {
                folder: "/srv/code".to_owned(),
            },
            "`/srv/code` is in no repository. Give a folder of a repository.",
        ),
        (
            TreeError::Unreadable {
                what: "The folder `/srv/code`".to_owned(),
                why: "permission denied".to_owned(),
            },
            "The folder `/srv/code` could not be read: permission denied. Mend what refused, and ask again.",
        ),
    ];

    for (error, text) in cases {
        assert_eq!(error.to_string(), text);
    }
}

/// A revision is written as its id, and the working tree as its name.
///
/// Scenario: the fixed revision `3f2a` and the working revision are each written as text.
///
/// Expected behavior:
/// - the first is `3f2a`, and the second `the working tree`.
#[test]
fn a_revision_is_written_as_its_id_and_the_working_tree_as_its_name() {
    assert_eq!(Revision::Fixed("3f2a".to_owned()).to_string(), "3f2a");
    assert_eq!(Revision::Working.to_string(), "the working tree");
}
