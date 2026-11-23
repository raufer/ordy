// SPDX-License-Identifier: MIT OR Apache-2.0
//! The check that every parser passes. It panics where the parser fails
//! it, and its doc lists what it checks, which a test that calls it lists
//! as its outcomes.

use facts::{ContentId, Facts, ParseStatus};
use ports::Parser;

/// The file that the check reads of its own to learn what a parser says of
/// bytes that are not UTF-8: an import, and then one such byte, at offset
/// 10.
const NOT_UTF_8: &[u8] = b"import os\n\xff";

/// The files that the check reads of its own beside the caller's: one of
/// no bytes, one that is not UTF-8, and one that no grammar admits.
const OWN: [&[u8]; 3] = [b"", NOT_UTF_8, b"def (\n"];

/// Asserts that a parser reads each file by its content alone. `fresh`
/// makes a parser that has read nothing, and `files` are the bytes of a
/// file each, which the check reads after three files of its own: one of
/// no bytes, `import os` and then a byte that is not UTF-8, and `def (`.
/// It checks that:
///
/// - the caller gives two files or more, of different bytes;
/// - the header of each file's facts states the content id of that file's
///   bytes;
/// - each file's facts hold together, so that they are written as bytes;
/// - a file asked twice of one parser gives the same facts;
/// - a parser that has read nothing gives each file the facts that the
///   parser that read every file before it gave;
/// - the file whose byte at offset 10 is not UTF-8 is read as not UTF-8
///   from offset 10;
/// - the header of every file's facts states one extractor.
///
/// # Panics
///
/// Where the parser fails one of these.
pub fn assert_reads_by_content<P: Parser>(fresh: impl Fn() -> P, files: &[&[u8]]) {
    assert!(
        files
            .windows(2)
            .any(|pair| matches!(pair, [one, other] if one != other)),
        "two files or more are given, of different bytes"
    );
    let all: Vec<&[u8]> = OWN.iter().chain(files).copied().collect();
    let seasoned = fresh();
    let read: Vec<Facts> = all.iter().map(|bytes| seasoned.facts(bytes)).collect();
    for (bytes, facts) in all.iter().zip(&read) {
        assert_eq!(
            facts.header.content,
            ContentId::of(bytes),
            "the header states the content id of the bytes"
        );
        assert!(
            facts.encode().is_ok(),
            "the facts hold together, and are written as bytes"
        );
        assert_eq!(
            &seasoned.facts(bytes),
            facts,
            "a file asked twice gives the same facts"
        );
        assert_eq!(
            &fresh().facts(bytes),
            facts,
            "a parser that has read nothing gives the same facts"
        );
    }
    assert_eq!(
        fresh().facts(NOT_UTF_8).header.parse,
        ParseStatus::NotUtf8 { offset: 10 },
        "a file that is not UTF-8 is read as not UTF-8 from its offset"
    );
    assert!(
        read.windows(2).all(
            |pair| matches!(pair, [one, other] if one.header.extractor == other.header.extractor)
        ),
        "every file's facts state one extractor"
    );
}
