// SPDX-License-Identifier: MIT OR Apache-2.0
//! The check's own proof: a reader that lies in one way fails it, and one
//! that does not lie passes. The reader that lies is the in-memory form
//! behind one lie at a time.

use std::cell::{Cell, RefCell};

use ports::{Beside, MemoryProjects, Projects, Reading, StatedRoot};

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
    /// Once it has read a file that states folders, it reads each file that it has not read before as stating them too, and each file again as it first read it.
    CarriesWhatItRead,
}

/// A reader in memory that lies in one way.
struct Planted {
    /// The honest reader.
    honest: MemoryProjects,
    /// The way in which this one lies.
    lie: Lie,
    /// How many times it was asked.
    asked: Cell<u32>,
    /// Each file that it read, with the reading that it first gave.
    seen: RefCell<Vec<(Vec<u8>, Reading)>>,
    /// The folders of the last file that it read as stating some.
    carried: RefCell<Option<Reading>>,
}

/// Returns a reader that reads the first of the tests' files as stating `lib`, has read nothing, and lies as `lie` says.
fn planted(lie: Lie) -> Planted {
    Planted {
        honest: MemoryProjects::new()
            .with(FILES[0], Reading::Roots(vec![StatedRoot::itself("lib")])),
        lie,
        asked: Cell::new(0),
        seen: RefCell::new(Vec::new()),
        carried: RefCell::new(None),
    }
}

impl Projects for Planted {
    fn reading(&self, folder: &str, file: &[u8], paths: &[String], beside: &[Beside]) -> Reading {
        self.asked.set(self.asked.get() + 1);
        let honest = self.honest.reading(folder, file, paths, beside);
        match self.lie {
            Lie::CarriesWhatItRead => self.carrying(file, honest),
            Lie::CountsItsCalls => {
                Reading::Roots(vec![StatedRoot::itself(&self.asked.get().to_string())])
            }
            Lie::StatesForNoBytes if file.is_empty() => {
                Reading::Roots(vec![StatedRoot::itself(".")])
            }
            Lie::ReadsNotUtf8 if matches!(honest, Reading::Invalid(_)) => Reading::Nothing,
            Lie::None | Lie::StatesForNoBytes | Lie::ReadsNotUtf8 => honest,
        }
    }

    fn reader(&self) -> u32 {
        self.honest.reader()
    }
}

impl Planted {
    /// Returns what the reader that carries what it read gives for `file`, whose honest reading is `honest`.
    fn carrying(&self, file: &[u8], honest: Reading) -> Reading {
        if let Some((_, first)) = self.seen.borrow().iter().find(|(bytes, _)| bytes == file) {
            return first.clone();
        }
        let reading = match (&honest, self.carried.borrow().clone()) {
            (Reading::Nothing, Some(carried)) => carried,
            _ => honest,
        };
        if matches!(reading, Reading::Roots(..)) {
            self.carried.replace(Some(reading.clone()));
        }
        self.seen
            .borrow_mut()
            .push((file.to_vec(), reading.clone()));
        reading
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
/// - the file that is not UTF-8 is invalid.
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

/// A reader that carries what it read of one file into the next fails the check.
///
/// Scenario: a reader that, once it has read the file that states `lib`, reads each file that it has not read before as stating `lib` too, and each file again as it first read it, is asked for two files.
///
/// Expected behavior:
/// - the check panics, saying that a reader that has read nothing gives the same reading.
#[test]
#[should_panic(expected = "a reader that has read nothing gives the same reading")]
fn a_reader_that_carries_what_it_read_into_the_next_file_fails_the_check() {
    assert_reads_by_content(|| planted(Lie::CarriesWhatItRead), &FILES);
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
/// - the check panics, saying that a file that is not UTF-8 is invalid.
#[test]
#[should_panic(expected = "a file that is not UTF-8 is invalid")]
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
