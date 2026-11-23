// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the in-memory form of a parser. The facts given here
//! differ by their parse status alone, which is all that these tests ask
//! of what a file says.

use facts::{ContentId, Extractor, Facts, Header, ParseStatus};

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
        definitions: Vec::new(),
        imports: Vec::new(),
        lazy_modules: Vec::new(),
        all: Vec::new(),
    }
}

/// The parser in memory gives the facts that it was given for the bytes, under their content id and its own extractor.
///
/// Scenario: a parser made from blank facts of the extractor of version 7 is given, for the bytes `\xff`, facts that state the extractor of version 2, the content id of no bytes, and that the file is not UTF-8 from its first byte; those bytes are asked.
///
/// Expected behavior:
/// - the facts say that the file is not UTF-8 from offset 0, as they were given;
/// - their header states the content id of the bytes asked, and the extractor of version 7.
#[test]
fn the_parser_in_memory_gives_the_facts_given_for_the_bytes_under_their_content_id() {
    let not_utf_8 = ParseStatus::NotUtf8 { offset: 0 };
    let parser = MemoryParser::new(saying(7, ParseStatus::Valid))
        .with(b"\xff", saying(2, not_utf_8.clone()));

    let facts = parser.facts(b"\xff");

    assert_eq!(facts.header.parse, not_utf_8);
    assert_eq!(
        (facts.header.content, facts.header.extractor),
        (ContentId::of(b"\xff"), Extractor::new(7))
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
        .with(b"\xff", saying(2, ParseStatus::NotUtf8 { offset: 0 }));

    let facts = parser.facts(b"x = 1\n");

    let mut blank = saying(7, ParseStatus::Valid);
    blank.header.content = ContentId::of(b"x = 1\n");
    assert_eq!(facts, blank);
}
