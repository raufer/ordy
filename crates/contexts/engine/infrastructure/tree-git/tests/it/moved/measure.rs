// SPDX-License-Identifier: MIT OR Apache-2.0
//! git's measure of how alike two files are, at its edges: a carriage return before a line feed left out of a text file, and kept in a binary one; a file that shrank, measured against the larger of the two; and a file whose lines are only reordered, alike but not whole.

use ports_suite::tree::Prepared;

use super::oracle::{assert_moves, lines, recorded};

/// A text file whose lines lose their carriage returns moves by likeness.
///
/// Scenario: a base of `dos/before.py`, ten lines of ten bytes each ended by a carriage return and a line feed; a head where it is gone and `unix/after.py` holds the same lines ended by a line feed alone. The two are recorded and asked what changed.
///
/// Expected behavior:
/// - `dos/before.py` is moved to `unix/after.py` by likeness: its carriage returns are left out of the measure, so the head file's hundred bytes are all its own, out of its hundred and ten;
/// - the working tree tells the same as the head's revision, and `git` finds the same one move.
#[test]
fn a_text_file_whose_lines_lose_their_carriage_returns_moves_by_likeness() {
    let unix = lines("texts", 0, 10);
    let base = Prepared::new().file("dos/before.py", unix.replace('\n', "\r\n"));
    let head = Prepared::new().file("unix/after.py", &unix);
    let recorded = recorded("moved-carriage-returns", &base, &head);

    assert_moves(&recorded, &[("dos/before.py", "unix/after.py", false)]);
}

/// A binary file whose lines lose their carriage returns is another file.
///
/// Scenario: a base of `dos/before.dat`, a zero byte and a line feed, then ten lines of ten bytes each ended by a carriage return and a line feed; a head where it is gone and `unix/after.dat` holds the same bytes, its lines ended by a line feed alone. The two are recorded and asked what changed.
///
/// Expected behavior:
/// - no file is moved: the zero byte makes each file binary, whose carriage returns stay in the measure, so the two share the first two bytes alone;
/// - the working tree tells the same as the head's revision, and `git` finds no move.
#[test]
fn a_binary_file_whose_lines_lose_their_carriage_returns_is_another_file() {
    let unix = lines("bytes", 0, 10);
    let base = Prepared::new().file(
        "dos/before.dat",
        format!("\0\n{}", unix.replace('\n', "\r\n")),
    );
    let head = Prepared::new().file("unix/after.dat", format!("\0\n{unix}"));
    let recorded = recorded("moved-binary-returns", &base, &head);

    assert_moves(&recorded, &[]);
}

/// A file that shrank is measured against its size before, the larger of the two.
///
/// Scenario: a base of `less/before.py` and `half/before.py`, each ten lines of ten bytes; a head where both are gone, `less/after.py` keeps four lines of the first and adds two, and `half/after.py` keeps five of the second and adds one. The two are recorded and asked what changed.
///
/// Expected behavior:
/// - `half/before.py` is moved to `half/after.py` by likeness, at half of its hundred bytes;
/// - `less/before.py` is removed and `less/after.py` added: it keeps four tenths of the larger file's bytes, though two thirds of its own;
/// - the working tree tells the same as the head's revision, and `git` finds the same one move.
#[test]
fn a_file_that_shrank_is_measured_against_its_size_before() {
    let base = Prepared::new()
        .file("less/before.py", lines("lessa", 0, 10))
        .file("half/before.py", lines("halfa", 0, 10));
    let head = Prepared::new()
        .file(
            "less/after.py",
            lines("lessa", 0, 4) + &lines("lessb", 0, 2),
        )
        .file(
            "half/after.py",
            lines("halfa", 0, 5) + &lines("halfb", 0, 1),
        );
    let recorded = recorded("moved-shrank", &base, &head);

    assert_moves(&recorded, &[("half/before.py", "half/after.py", false)]);
}

/// A file whose lines are only reordered moves by likeness, not whole.
///
/// Scenario: a base of `order/before.py`, ten lines of ten bytes; a head where it is gone and `order/after.py` holds the same lines in the reverse order. The two are recorded and asked what changed.
///
/// Expected behavior:
/// - `order/before.py` is moved to `order/after.py` by likeness: each of its lines is in the head's file, which git scores a hundred, but the bytes are not the same;
/// - the working tree tells the same as the head's revision, and `git` finds the same one move, its two blobs not the same.
#[test]
fn a_file_whose_lines_are_only_reordered_moves_by_likeness_not_whole() {
    let forward = lines("order", 0, 10);
    let reversed: String = (0..10).rev().map(|at| lines("order", at, 1)).collect();
    let base = Prepared::new().file("order/before.py", &forward);
    let head = Prepared::new().file("order/after.py", &reversed);
    let recorded = recorded("moved-reordered", &base, &head);

    assert_moves(&recorded, &[("order/before.py", "order/after.py", false)]);
}
