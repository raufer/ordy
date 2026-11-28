// SPDX-License-Identifier: MIT OR Apache-2.0
//! The check that every reader of a project's file passes. It panics where
//! the reader fails it, and its doc lists what it checks, which a test that
//! calls it lists as its outcomes.

use ports::{Projects, Reading};

/// The file that the check reads of its own to learn what a reader says
/// of bytes that are not UTF-8: a table, and then one such byte.
const NOT_UTF_8: &[u8] = b"[project]\n\xff";

/// The files that the check reads of its own beside the caller's: one of
/// no bytes, and one that is not UTF-8.
const OWN: [&[u8]; 2] = [b"", NOT_UTF_8];

/// Asserts that a reader of a project's file reads each file by its content alone. `fresh` makes a reader that has read nothing, and `files` are the bytes of a file each, which the check reads, as the file of a project at the folder `p` in a tree of no file, with nothing beside it, after two files of its own: one of no bytes, and a table and then a byte that is not UTF-8.
///
/// It checks that:
///
/// - the caller gives two files or more, of different bytes;
/// - a file asked twice of one reader gives the same reading;
/// - a reader that has read nothing gives each file the reading that the
///   reader that read every file before it gave;
/// - the file of no bytes states nothing;
/// - the file that is not UTF-8 is invalid.
///
/// # Panics
///
/// Where the reader fails one of these.
pub fn assert_reads_by_content<P: Projects>(fresh: impl Fn() -> P, files: &[&[u8]]) {
    assert!(
        files
            .windows(2)
            .any(|pair| matches!(pair, [one, other] if one != other)),
        "two files or more are given, of different bytes"
    );
    let all: Vec<&[u8]> = OWN.iter().chain(files).copied().collect();
    let seasoned = fresh();
    let read: Vec<Reading> = all
        .iter()
        .map(|bytes| seasoned.reading("p", bytes, &[], &[]))
        .collect();
    for (bytes, reading) in all.iter().zip(&read) {
        assert_eq!(
            &seasoned.reading("p", bytes, &[], &[]),
            reading,
            "a file asked twice gives the same reading"
        );
        assert_eq!(
            &fresh().reading("p", bytes, &[], &[]),
            reading,
            "a reader that has read nothing gives the same reading"
        );
    }
    assert_eq!(
        fresh().reading("p", b"", &[], &[]),
        Reading::Nothing,
        "a file of no bytes states nothing"
    );
    assert!(
        matches!(
            fresh().reading("p", NOT_UTF_8, &[], &[]),
            Reading::Invalid(_)
        ),
        "a file that is not UTF-8 is invalid"
    );
}
