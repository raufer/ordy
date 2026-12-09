// SPDX-License-Identifier: MIT OR Apache-2.0
//! git's rename limit: where the files that left times those that arrived pass a thousand times a thousand, no file moves by likeness, a link counted among them and an empty file not.

use ports_suite::tree::Prepared;

use super::oracle::{assert_moves, lines, recorded};

/// Returns a base of `old/module.py`, ten lines of ten bytes, with whatever
/// `beside` adds; and a head of `new/moved.py`, which keeps eight of its
/// lines and adds two, with 999 files under `added/` that hold one line,
/// the same in each, so that `git` stores their bytes once.
fn limited(beside: impl Fn(Prepared, usize) -> Prepared) -> (Prepared, Prepared) {
    let mut base = Prepared::new().file("old/module.py", lines("modul", 0, 10));
    let mut head =
        Prepared::new().file("new/moved.py", lines("modul", 0, 8) + &lines("moved", 0, 2));
    for at in 0..1000 {
        base = beside(base, at);
    }
    for at in 0..999 {
        head = head.file(format!("added/a{at:04}.py"), "added\n");
    }
    (base, head)
}

/// Past the rename limit, no file moves by likeness.
///
/// Scenario: a base of `old/module.py` and a thousand other files under `gone/`, each holding one line, the same in each; a head where all are gone, `new/moved.py` is eight tenths alike to `old/module.py`, and 999 other files stand under `added/`. The two are recorded and asked what changed.
///
/// Expected behavior:
/// - no file is moved: 1,001 files left and 1,000 arrived, more pairs than a thousand times a thousand;
/// - the working tree tells the same as the head's revision, and `git` finds no move.
#[test]
fn past_the_rename_limit_no_file_moves_by_likeness() {
    let (base, head) = limited(|base, at| base.file(format!("gone/g{at:04}.py"), "gone\n"));
    let recorded = recorded("moved-past-the-limit", &base, &head);

    assert_moves(&recorded, &[]);
}

/// An empty file that left is not counted toward the rename limit.
///
/// Scenario: a base of `old/module.py` and a thousand files under `empty/`, each holding no byte; a head where all are gone, `new/moved.py` is eight tenths alike to `old/module.py`, and 999 other files stand under `added/`. The two are recorded and asked what changed.
///
/// Expected behavior:
/// - `old/module.py` is moved to `new/moved.py` by likeness: one file left, the empty files counted for nothing, and 1,000 arrived, within the limit;
/// - the working tree tells the same as the head's revision, and `git` finds the same one move.
#[test]
fn an_empty_file_that_left_is_not_counted_toward_the_rename_limit() {
    let (base, head) = limited(|base, at| base.file(format!("empty/e{at:04}.py"), ""));
    let recorded = recorded("moved-limit-empty", &base, &head);

    assert_moves(&recorded, &[("old/module.py", "new/moved.py", false)]);
}

/// A link that left is counted toward the rename limit.
///
/// Scenario: a base of `old/module.py` and a thousand links under `links/`, each to it; a head where all are gone, `new/moved.py` is eight tenths alike to `old/module.py`, and 999 other files stand under `added/`. The two are recorded and asked what changed.
///
/// Expected behavior:
/// - no file is moved: one file and a thousand links left and 1,000 files arrived, more pairs than a thousand times a thousand;
/// - the working tree tells the same as the head's revision, and `git` finds no move.
#[test]
fn a_link_that_left_is_counted_toward_the_rename_limit() {
    let (base, head) =
        limited(|base, at| base.link(format!("links/l{at:04}.py"), "../old/module.py"));
    let recorded = recorded("moved-limit-links", &base, &head);

    assert_moves(&recorded, &[]);
}
