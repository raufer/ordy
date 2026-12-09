// SPDX-License-Identifier: MIT OR Apache-2.0
//! What git's rename detection pairs and what it does not: a copy, an empty file, a file at and below half alike, files of the same bytes, files of the same name, and files alike to one file.

use ports_suite::tree::Prepared;

use super::oracle::{assert_moves, lines, recorded};

/// A copy is no move, and a file that left is paired with one file at most.
///
/// Scenario: a base of `kept.py` and `old.py`; a head where `kept.py` stays, `copy.py` holds its bytes, and `one.py` and `two.py` each hold the bytes of `old.py`, which is gone. The two are recorded and asked what changed.
///
/// Expected behavior:
/// - `old.py` is moved whole to `one.py`, the first of the two by its path, and `copy.py` and `two.py` are added;
/// - the working tree tells the same as the head's revision, and `git` finds the same one move.
#[test]
fn a_copy_is_no_move_and_a_file_that_left_is_paired_with_one_file_at_most() {
    let (kept, old) = (lines("kepta", 0, 4), lines("olden", 0, 4));
    let base = Prepared::new().file("kept.py", &kept).file("old.py", &old);
    let head = Prepared::new()
        .file("kept.py", &kept)
        .file("copy.py", &kept)
        .file("one.py", &old)
        .file("two.py", &old);
    let recorded = recorded("moved-copy", &base, &head);

    assert_moves(&recorded, &[("old.py", "one.py", true)]);
}

/// An empty file never moves.
///
/// Scenario: a base whose `pkg/old/__init__.py` holds no byte; a head where it is gone and `pkg/new/__init__.py`, which holds no byte either, stands. The two are recorded and asked what changed.
///
/// Expected behavior:
/// - no file is moved;
/// - the working tree tells the same as the head's revision, and `git`, asked for no empty file, finds no move.
#[test]
fn an_empty_file_never_moves() {
    let base = Prepared::new().file("pkg/old/__init__.py", "");
    let head = Prepared::new().file("pkg/new/__init__.py", "");
    let recorded = recorded("moved-empty", &base, &head);

    assert_moves(&recorded, &[]);
}

/// A file half alike moves by likeness, and one less alike does not.
///
/// Scenario: a base of `half/before.py` and `less/before.py`, each of ten lines of ten bytes; a head where `half/after.py` keeps the first five lines of the first and adds five others, so that half its bytes are the old file's, and `less/after.py` keeps the first four lines of the second and adds six others. The two are recorded and asked what changed.
///
/// Expected behavior:
/// - `half/before.py` is moved to `half/after.py` by likeness, at exactly half, git's least similarity;
/// - `less/before.py` is removed and `less/after.py` added, at four tenths;
/// - the working tree tells the same as the head's revision, and `git` finds the same one move.
#[test]
fn a_file_half_alike_moves_by_likeness_and_one_less_alike_does_not() {
    let base = Prepared::new()
        .file("half/before.py", lines("halfa", 0, 10))
        .file("less/before.py", lines("lessa", 0, 10));
    let head = Prepared::new()
        .file(
            "half/after.py",
            lines("halfa", 0, 5) + &lines("halfb", 0, 5),
        )
        .file(
            "less/after.py",
            lines("lessa", 0, 4) + &lines("lessb", 0, 6),
        );
    let recorded = recorded("moved-half", &base, &head);

    assert_moves(&recorded, &[("half/before.py", "half/after.py", false)]);
}

/// Of the files of the same bytes, the one of the same name moves first.
///
/// Scenario: a base of `a/first.py` and `b/twin.py`, of the same bytes; a head where both are gone and `c/twin.py` holds those bytes. The two are recorded and asked what changed.
///
/// Expected behavior:
/// - `b/twin.py` is moved whole to `c/twin.py`, though `a/first.py` comes first by its path, and `a/first.py` is removed;
/// - the working tree tells the same as the head's revision, and `git` finds the same one move.
#[test]
fn of_the_files_of_the_same_bytes_the_one_of_the_same_name_moves_first() {
    let bytes = lines("twins", 0, 3);
    let base = Prepared::new()
        .file("a/first.py", &bytes)
        .file("b/twin.py", &bytes);
    let head = Prepared::new().file("c/twin.py", &bytes);
    let recorded = recorded("moved-twins", &base, &head);

    assert_moves(&recorded, &[("b/twin.py", "c/twin.py", true)]);
}

/// A file of the same name moves first where it is three quarters alike, though another is more alike.
///
/// Scenario: a base of `one/config.py`, whose twenty lines of ten bytes hold sixteen of the head's file, and `two/settings.py`, which holds nineteen; a head where both are gone and `three/config.py` stands. The two are recorded and asked what changed.
///
/// Expected behavior:
/// - `one/config.py` is moved to `three/config.py` by likeness, at eight tenths, past the three quarters that a file of the same name must reach, and `two/settings.py` is removed;
/// - the working tree tells the same as the head's revision, and `git` finds the same one move.
#[test]
fn a_file_of_the_same_name_moves_first_where_it_is_three_quarters_alike() {
    let base = Prepared::new()
        .file(
            "one/config.py",
            lines("headf", 0, 16) + &lines("other", 0, 4),
        )
        .file(
            "two/settings.py",
            lines("headf", 0, 19) + &lines("thing", 0, 1),
        );
    let head = Prepared::new().file("three/config.py", lines("headf", 0, 20));
    let recorded = recorded("moved-same-name", &base, &head);

    assert_moves(&recorded, &[("one/config.py", "three/config.py", false)]);
}

/// A file of the same name moves first where it is exactly three quarters alike, though another is more alike.
///
/// Scenario: a base of `a/x.py`, four lines of ten bytes, and `a/y.py`, the head file's four lines and one more; a head where both are gone and `b/x.py` keeps three of the lines of `a/x.py` and adds one. The two are recorded and asked what changed.
///
/// Expected behavior:
/// - `a/x.py` is moved to `b/x.py` by likeness, at exactly three quarters, which a file of the same name must reach, though `a/y.py` holds eight tenths of it, and `a/y.py` is removed;
/// - the working tree tells the same as the head's revision, and `git` finds the same one move.
#[test]
fn a_file_of_the_same_name_moves_first_where_it_is_exactly_three_quarters_alike() {
    let head_file = lines("xline", 0, 3) + &lines("other", 0, 1);
    let base = Prepared::new()
        .file("a/x.py", lines("xline", 0, 4))
        .file("a/y.py", head_file.clone() + &lines("extra", 0, 1));
    let head = Prepared::new().file("b/x.py", &head_file);
    let recorded = recorded("moved-three-quarters", &base, &head);

    assert_moves(&recorded, &[("a/x.py", "b/x.py", false)]);
}

/// A file that left moves by likeness to the file most alike alone, though another is half alike too.
///
/// Scenario: a base of `src/module.py`, ten lines of ten bytes; a head where it is gone, `one/first.py` keeps eight of its lines and adds two, and `two/second.py` keeps seven and adds three. The two are recorded and asked what changed.
///
/// Expected behavior:
/// - `src/module.py` is moved to `one/first.py` by likeness, at eight tenths, and `two/second.py`, at seven tenths, is added;
/// - the working tree tells the same as the head's revision, and `git` finds the same one move.
#[test]
fn a_file_that_left_moves_by_likeness_to_the_file_most_alike_alone() {
    let base = Prepared::new().file("src/module.py", lines("modul", 0, 10));
    let head = Prepared::new()
        .file("one/first.py", lines("modul", 0, 8) + &lines("first", 0, 2))
        .file(
            "two/second.py",
            lines("modul", 0, 7) + &lines("secnd", 0, 3),
        );
    let recorded = recorded("moved-most-alike", &base, &head);

    assert_moves(&recorded, &[("src/module.py", "one/first.py", false)]);
}

/// Of two files equally alike and less than three quarters alike, the one of the same name moves.
///
/// Scenario: a base of `a/first.py` and `a/target.py`, each six common lines of ten bytes and four of its own; a head where both are gone and `z/target.py` holds the six common lines and four others, so that each is six tenths alike. The two are recorded and asked what changed.
///
/// Expected behavior:
/// - `a/target.py` is moved to `z/target.py` by likeness, though `a/first.py` comes first by its path, and `a/first.py` is removed;
/// - the working tree tells the same as the head's revision, and `git` finds the same one move.
#[test]
fn of_two_files_equally_alike_the_one_of_the_same_name_moves() {
    let common = lines("commo", 0, 6);
    let base = Prepared::new()
        .file("a/first.py", common.clone() + &lines("first", 0, 4))
        .file("a/target.py", common.clone() + &lines("targt", 0, 4));
    let head = Prepared::new().file("z/target.py", common + &lines("heads", 0, 4));
    let recorded = recorded("moved-equally-alike", &base, &head);

    assert_moves(&recorded, &[("a/target.py", "z/target.py", false)]);
}
