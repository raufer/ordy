// SPDX-License-Identifier: MIT OR Apache-2.0
//! The in-memory form of a parser, held to the suite of the parser.

use std::num::NonZeroU32;

use facts::{ContentId, Extractor, Facts, Header, ParseStatus, Unparsed};
use ordy_ports::MemoryParser;
use ports_suite::parser::assert_reads_by_content;

/// The parser in memory reads each file by its content alone.
///
/// Scenario: a parser in memory of the extractor of version 3 is given facts for two files: for the bytes `def (`, that the grammar refuses the file on its first line; and for a file whose first line is the comment `# coding: latin-1`, that it is encoded in `latin-1`. It is held to the suite with that second file and `x = 1`, for which it was given nothing, beside the check's own three files, of which `def (` is one.
///
/// Expected behavior:
/// - two files of different bytes are given;
/// - the header of each file's facts states the content id of its bytes;
/// - each file's facts hold together, and are written as bytes;
/// - each file asked twice gives the same facts, and a parser that has read nothing gives the same;
/// - the one file that is read as encoded writes its encoding in a comment of its first line, and none of the check's own is read so;
/// - the check's own file that is not UTF-8 is read as not UTF-8 from offset 17, in bytes;
/// - no file that is UTF-8 is read as not UTF-8;
/// - `def (` is read as invalid, at one place;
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
    let refused = ParseStatus::Invalid(vec![Unparsed {
        line: NonZeroU32::MIN,
        message: "a name is expected".to_owned(),
    }]);
    let declares: &[u8] = b"# coding: latin-1\nimport os\n";
    let encoding = "latin-1".to_owned();
    let parser = MemoryParser::new(saying(ParseStatus::Valid))
        .with(b"def (\n", saying(refused))
        .with(declares, saying(ParseStatus::Encoded { encoding }));

    assert_reads_by_content(|| parser.clone(), &[declares, b"x = 1\n"]);
}
