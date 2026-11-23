// SPDX-License-Identifier: MIT OR Apache-2.0
//! The check's own proof: a reader that lies in one way fails it, and one
//! that does not lie passes. The reader that lies is the in-memory form
//! behind one lie at a time.

use std::cell::Cell;

use ports::{MemoryProjects, Projects, Reading};

use super::assert_reads_by_content;

/// Names the one way in which a planted reader lies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lie {
    /// It lies in no way.
    None,
    /// It states another folder at each call.
    CountsItsCalls,
    /// It reads a file of no bytes as one that states the top.
    StatesForNoBytes,
    /// It reads a file that is not UTF-8 as one that states nothing.
    ReadsNotUtf8,
}

/// A reader in memory that lies in one way.
struct Planted {
    /// The honest reader.
    honest: MemoryProjects,
    /// The way in which this one lies.
    lie: Lie,
    /// How many times it was asked.
    asked: Cell<u32>,
}

/// Returns a reader that reads the first of the tests' files as stating `lib`, has read nothing, and lies as `lie` says.
fn planted(lie: Lie) -> Planted {
    Planted {
        honest: MemoryProjects::new().with(FILES[0], Reading::Roots(vec!["lib".to_owned()])),
        lie,
        asked: Cell::new(0),
    }
}

impl Projects for Planted {
    fn reading(&self, folder: &str, file: &[u8], paths: &[String]) -> Reading {
        self.asked.set(self.asked.get() + 1);
        let honest = self.honest.reading(folder, file, paths);
        match self.lie {
            Lie::CountsItsCalls => Reading::Roots(vec![self.asked.get().to_string()]),
            Lie::StatesForNoBytes if file.is_empty() => Reading::Roots(vec![".".to_owned()]),
            Lie::ReadsNotUtf8 if matches!(honest, Reading::Unread(_)) => Reading::Nothing,
            Lie::None | Lie::StatesForNoBytes | Lie::ReadsNotUtf8 => honest,
        }
    }
}

/// The two files that each test here gives: one that the reader reads as stating `lib`, and one that it reads as stating nothing.
const FILES: [&[u8]; 2] = [b"[tool]\n", b"[project]\n"];

/// A reader that does not lie passes the check.
///
/// Scenario: a reader with no lie, which reads the first of two files as stating `lib`, is asked for the two, beside the check's own.
///
/// Expected behavior:
/// - two files or more of different bytes are given;
/// - each file asked twice gives the same reading, and a reader that has read nothing gives the same;
/// - the file of no bytes states nothing;
/// - the file that is not UTF-8 cannot be read.
#[test]
fn a_reader_that_does_not_lie_passes_the_check() {
    assert_reads_by_content(|| planted(Lie::None), &FILES);
}

/// A reader whose reading changes from one call to the next fails the check.
///
/// Scenario: a reader that states another folder at each call is asked for two files.
///
/// Expected behavior:
/// - the check panics, saying that a file asked twice gives the same reading.
#[test]
#[should_panic(expected = "a file asked twice gives the same reading")]
fn a_reader_whose_reading_changes_at_each_call_fails_the_check() {
    assert_reads_by_content(|| planted(Lie::CountsItsCalls), &FILES);
}

/// A reader that reads a file of no bytes as stating a folder fails the check.
///
/// Scenario: a reader that reads a file of no bytes as stating the top is asked for two files.
///
/// Expected behavior:
/// - the check panics, saying that a file of no bytes states nothing.
#[test]
#[should_panic(expected = "a file of no bytes states nothing")]
fn a_reader_that_reads_no_bytes_as_stating_a_folder_fails_the_check() {
    assert_reads_by_content(|| planted(Lie::StatesForNoBytes), &FILES);
}

/// A reader that reads a file that is not UTF-8 as stating nothing fails the check.
///
/// Scenario: a reader that reads bytes that are not UTF-8 as a file that states nothing is asked for two files.
///
/// Expected behavior:
/// - the check panics, saying that a file that is not UTF-8 cannot be read.
#[test]
#[should_panic(expected = "a file that is not UTF-8 cannot be read")]
fn a_reader_that_reads_bytes_that_are_not_utf_8_fails_the_check() {
    assert_reads_by_content(|| planted(Lie::ReadsNotUtf8), &FILES);
}

/// A caller that gives no two files of different bytes fails the check.
///
/// Scenario: an honest reader is asked for the same file twice.
///
/// Expected behavior:
/// - the check panics, saying that two files or more are given, of different bytes.
#[test]
#[should_panic(expected = "two files or more are given, of different bytes")]
fn a_caller_that_gives_no_two_different_files_fails_the_check() {
    assert_reads_by_content(|| planted(Lie::None), &[FILES[0], FILES[0]]);
}
