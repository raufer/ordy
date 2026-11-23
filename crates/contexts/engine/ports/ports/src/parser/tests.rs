// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the in-memory form of a parser. The facts given here
//! differ by their parse status and their caps alone, which is all that
//! these tests ask of what a file says.

use std::num::NonZeroU32;

use facts::{Cap, ContentId, Extractor, Facts, Header, ParseStatus};

use super::{MemoryParser, Parser};

/// Returns facts that say nothing but `parse`, under the extractor of
/// version `extractor` and the content id of no bytes.
fn saying(extractor: u32, parse: ParseStatus) -> Facts {
    Facts {
        header: Header {
            extractor: Extractor::new(extractor),
            content: ContentId::of(b""),
            parse,
            caps: Vec::new(),
        },
        enclosures: Vec::new(),
        definitions: Vec::new(),
        imports: Vec::new(),
        lazy_modules: Vec::new(),
        all: Vec::new(),
    }
}

/// The parser in memory gives the facts that it was given for the bytes, under their content id and its own extractor.
///
/// Scenario: a parser made from blank facts of the extractor of version 7 is given, for the bytes `def (`, facts that state the extractor of version 2, the content id of no bytes, and that the grammar refuses the file; those bytes are asked.
///
/// Expected behavior:
/// - the facts say that the grammar refuses the file, as they were given;
/// - their header states the content id of the bytes asked, and the extractor of version 7.
#[test]
fn the_parser_in_memory_gives_the_facts_given_for_the_bytes_under_their_content_id() {
    let refused = ParseStatus::Invalid(Vec::new());
    let parser = MemoryParser::new(saying(7, ParseStatus::Valid))
        .with(b"def (\n", saying(2, refused.clone()));

    let facts = parser.facts(b"def (\n");

    assert_eq!(facts.header.parse, refused);
    assert_eq!(
        (facts.header.content, facts.header.extractor),
        (ContentId::of(b"def (\n"), Extractor::new(7))
    );
}

/// The parser in memory gives the blank facts for bytes that it was given nothing for, under those bytes' content id.
///
/// Scenario: the same parser is asked for the bytes `x = 1`, for which it was given nothing.
///
/// Expected behavior:
/// - the facts are the blank ones, with the content id of the bytes asked in their header.
#[test]
fn the_parser_in_memory_gives_the_blank_facts_for_bytes_that_it_was_given_nothing_for() {
    let parser = MemoryParser::new(saying(7, ParseStatus::Valid))
        .with(b"def (\n", saying(2, ParseStatus::Invalid(Vec::new())));

    let facts = parser.facts(b"x = 1\n");

    let mut blank = saying(7, ParseStatus::Valid);
    blank.header.content = ContentId::of(b"x = 1\n");
    assert_eq!(facts, blank);
}

/// The parser in memory reads bytes that are not UTF-8 as such, with nothing said, whatever it was given.
///
/// Scenario: a parser is given, for the bytes `ab` and then `0xFF`, facts that say that the file is valid and that hold a cap; and for no other bytes anything. Those bytes, and the bytes `0xFF` alone, are asked.
///
/// Expected behavior:
/// - the first file is read as not UTF-8 from offset 2, and its facts hold no cap;
/// - the second is read as not UTF-8 from offset 0.
#[test]
fn the_parser_in_memory_reads_bytes_that_are_not_utf_8_as_such_whatever_it_was_given() {
    let mut given = saying(7, ParseStatus::Valid);
    let (bound, line) = (1, NonZeroU32::MIN);
    given.header.caps.push(Cap::Depth { bound, line });
    let parser = MemoryParser::new(saying(7, ParseStatus::Valid)).with(b"ab\xff", given);

    let (first, second) = (parser.facts(b"ab\xff"), parser.facts(b"\xff"));

    assert_eq!(
        (first.header.parse, first.header.caps),
        (ParseStatus::NotUtf8 { offset: 2 }, Vec::new())
    );
    assert_eq!(second.header.parse, ParseStatus::NotUtf8 { offset: 0 });
}

/// The parser in memory reads facts given as not UTF-8 for bytes that are UTF-8 as valid.
///
/// Scenario: a parser is given, for the bytes `x = 1`, facts that say that the file is not UTF-8 from offset 3; those bytes are asked.
///
/// Expected behavior:
/// - the facts say that the file is valid.
#[test]
fn the_parser_in_memory_reads_facts_given_as_not_utf_8_for_bytes_that_are_as_valid() {
    let parser = MemoryParser::new(saying(7, ParseStatus::Valid))
        .with(b"x = 1\n", saying(7, ParseStatus::NotUtf8 { offset: 3 }));

    let facts = parser.facts(b"x = 1\n");

    assert_eq!(facts.header.parse, ParseStatus::Valid);
}
