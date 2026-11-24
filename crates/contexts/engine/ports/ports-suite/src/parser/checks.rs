// SPDX-License-Identifier: MIT OR Apache-2.0
//! The check that every parser passes. It panics where the parser fails
//! it, and its doc lists what it checks, which a test that calls it lists
//! as its outcomes.

use facts::{ContentId, Facts, ParseStatus};
use ports::Parser;

/// The file that the check reads of its own to learn what a parser says of
/// bytes that are not UTF-8: an import on its first line, and on its second
/// a string that holds `é`, a letter of two bytes, and then a byte that is
/// no UTF-8, at offset 17. A count of characters gives that byte 16, a
/// count from the start of its line 7, and a reading of ASCII alone stops
/// at 15, so each is told from the offset in bytes.
const NOT_UTF_8: &[u8] = b"import os\nx = '\xc3\xa9\xff'\n";

/// The file that the check reads of its own that the grammar refuses.
pub(super) const REFUSED: &[u8] = b"def (\n";

/// The files that the check reads of its own beside the caller's: one of
/// no bytes, one that is not UTF-8, and one that the grammar refuses. None
/// holds a comment, so none declares an encoding.
const OWN: [&[u8]; 3] = [b"", NOT_UTF_8, REFUSED];

/// Asserts that a parser reads each file by its content alone. `fresh`
/// makes a parser that has read nothing, and `files` are the bytes of a
/// file each, which the check reads after three files of its own: one of
/// no bytes; `import os`, and on a second line a string that holds `é`
/// and then, at offset 17, a byte that is not UTF-8; and `def (`. It
/// checks that:
///
/// - the caller gives two files or more, of different bytes;
/// - the header of each file's facts states the content id of that file's
///   bytes;
/// - each file's facts hold together, so that they are written as bytes;
/// - a file asked twice of one parser gives the same facts;
/// - a parser that has read nothing gives each file the facts that the
///   parser that read every file before it gave;
/// - a file is read as encoded only where a comment of one of its first
///   two lines writes the encoding that the facts name, a name of one
///   character or more: so none of the check's own files is, and a file
///   of the caller's that declares an encoding may be;
/// - each file that is not UTF-8, and is not read as encoded, is read as
///   not UTF-8 from the offset, in bytes, of its first byte that is not:
///   the check's own from offset 17;
/// - no file that is UTF-8 is read as not UTF-8;
/// - `def (`, which the grammar refuses, is read as invalid, at one place
///   or more;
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
        assert_agrees_with_the_bytes(bytes, &facts.header.parse);
    }
    assert!(
        matches!(
            fresh().facts(REFUSED).header.parse,
            ParseStatus::Invalid(places) if !places.is_empty()
        ),
        "a file that the grammar refuses is read as invalid, at one place or more"
    );
    assert!(
        read.windows(2).all(
            |pair| matches!(pair, [one, other] if one.header.extractor == other.header.extractor)
        ),
        "every file's facts state one extractor"
    );
}

/// Asserts that `parse`, what a parser says of how far it read the file of
/// `bytes`, agrees with what the bytes are: a file is read as encoded only
/// where a comment of its first two lines writes that encoding; any other
/// file that is not UTF-8 is read as not UTF-8 from the offset of its
/// first such byte; and no file that is UTF-8 is read as not UTF-8.
fn assert_agrees_with_the_bytes(bytes: &[u8], parse: &ParseStatus) {
    let encoded = match parse {
        ParseStatus::Encoded { encoding } => {
            assert!(
                written_in_a_comment(bytes, encoding),
                "a file is read as encoded only where a comment of its first two lines writes the encoding"
            );
            true
        }
        ParseStatus::Valid | ParseStatus::NotUtf8 { .. } | ParseStatus::Invalid(_) => false,
    };
    match std::str::from_utf8(bytes) {
        Err(error) if !encoded => {
            let offset = u64::try_from(error.valid_up_to()).unwrap_or(u64::MAX);
            assert_eq!(
                parse,
                &ParseStatus::NotUtf8 { offset },
                "a file that is not UTF-8 is read as not UTF-8 from its offset"
            );
        }
        Err(_) => {}
        Ok(_) => assert!(
            !matches!(parse, ParseStatus::NotUtf8 { .. }),
            "a file that is UTF-8 is not read as not UTF-8"
        ),
    }
}

/// Returns whether a comment of one of the first two lines of the file of
/// `bytes` writes `encoding`, a name of one character or more: after a
/// `#`, on a line that a line feed ends. Every file that declares an
/// encoding does so, and not every file that does so declares one: which
/// comments declare an encoding is the parser's to read.
fn written_in_a_comment(bytes: &[u8], encoding: &str) -> bool {
    let name = encoding.as_bytes();
    !name.is_empty()
        && bytes.split(|byte| *byte == b'\n').take(2).any(|line| {
            let comment = line
                .iter()
                .position(|byte| *byte == b'#')
                .and_then(|at| line.get(at..))
                .unwrap_or_default();
            comment.windows(name.len()).any(|window| window == name)
        })
}
