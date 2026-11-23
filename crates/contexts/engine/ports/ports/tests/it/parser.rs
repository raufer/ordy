// SPDX-License-Identifier: MIT OR Apache-2.0
//! The in-memory form of a parser, held to the suite of the parser.

use facts::{ContentId, Extractor, Facts, Header, ParseStatus};
use ordy_ports::MemoryParser;
use ports_suite::parser::assert_reads_by_content;

/// The parser in memory reads each file by its content alone.
///
/// Scenario: a parser in memory of the extractor of version 3, which was given facts for the bytes `def (` that say that the grammar refuses the file, is held to the suite with those bytes and `x = 1`, for which it was given nothing, beside the check's own three files.
///
/// Expected behavior:
/// - two files of different bytes are given;
/// - the header of each file's facts states the content id of its bytes;
/// - each file's facts hold together, and are written as bytes;
/// - each file asked twice gives the same facts, and a parser that has read nothing gives the same;
/// - the file whose byte at offset 10 is not UTF-8 is read as not UTF-8 from offset 10;
/// - every file's facts state one extractor.
#[test]
fn the_parser_in_memory_reads_each_file_by_its_content_alone() {
    let saying = |parse| Facts {
        header: Header {
            extractor: Extractor::new(3),
            content: ContentId::of(b""),
            parse,
            caps: Vec::new(),
        },
        enclosures: Vec::new(),
        definitions: Vec::new(),
        imports: Vec::new(),
        lazy_modules: Vec::new(),
        all: Vec::new(),
    };
    let parser = MemoryParser::new(saying(ParseStatus::Valid))
        .with(b"def (\n", saying(ParseStatus::Invalid(Vec::new())));

    assert_reads_by_content(|| parser.clone(), &[b"def (\n", b"x = 1\n"]);
}
