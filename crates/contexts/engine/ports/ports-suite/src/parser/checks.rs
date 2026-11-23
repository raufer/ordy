// SPDX-License-Identifier: MIT OR Apache-2.0
//! The check that every parser passes. It panics where the parser fails
//! it, and its doc lists what it checks, which a test that calls it lists
//! as its outcomes.

use facts::ContentId;
use ports::Parser;

/// Asserts that `parser` reads each of `files`, the bytes of a file each,
/// by its content alone. It checks that:
///
/// - two files or more are given, of different bytes, so that one
///   extractor is held;
/// - the header of each file's facts states the content id of that file's
///   bytes;
/// - a file asked twice gives the same facts;
/// - the header of every file's facts states one extractor.
///
/// # Panics
///
/// Where the parser fails one of these.
pub fn assert_reads_by_content<P: Parser>(parser: &P, files: &[&[u8]]) {
    assert!(
        files
            .windows(2)
            .any(|pair| matches!(pair, [one, other] if one != other)),
        "two files or more are given, of different bytes"
    );
    let read: Vec<_> = files.iter().map(|bytes| parser.facts(bytes)).collect();
    for (bytes, facts) in files.iter().zip(&read) {
        assert_eq!(
            facts.header.content,
            ContentId::of(bytes),
            "the header states the content id of the bytes"
        );
        assert_eq!(
            &parser.facts(bytes),
            facts,
            "a file asked twice gives the same facts"
        );
    }
    assert!(
        read.windows(2).all(
            |pair| matches!(pair, [one, other] if one.header.extractor == other.header.extractor)
        ),
        "every file's facts state one extractor"
    );
}
