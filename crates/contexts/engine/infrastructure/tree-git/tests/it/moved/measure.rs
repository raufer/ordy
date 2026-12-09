// SPDX-License-Identifier: MIT OR Apache-2.0
//! git's measure of how alike two files are, at its edges: a carriage return before a line feed left out of a text file, and kept in a binary one.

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
