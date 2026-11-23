// SPDX-License-Identifier: MIT OR Apache-2.0
//! The check's own proof: a parser that lies in one way fails it, and one
//! that does not lie passes. The parser that lies is the in-memory form
//! behind one lie at a time.

use std::cell::Cell;

use facts::{ContentId, Extractor, Facts, Header, ParseStatus};
use ports::{MemoryParser, Parser};

use super::assert_reads_by_content;

/// Names the one way in which a planted parser lies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lie {
    /// It lies in no way.
    None,
    /// Its facts state the content id of no bytes, whatever was asked.
    ContentOfOtherBytes,
    /// Its facts state an extractor whose version rises at each call.
    CountsItsCalls,
    /// Its facts state an extractor whose version is the bytes' length.
    ExtractorOfTheBytes,
}

/// A parser in memory that lies in one way.
struct Planted {
    /// The honest parser.
    honest: MemoryParser,
    /// The way in which this one lies.
    lie: Lie,
    /// How many times it was asked.
    asked: Cell<u32>,
}

/// Returns a parser of the extractor of version 7 that says nothing of any
/// file, and lies as `lie` says.
fn planted(lie: Lie) -> Planted {
    let blank = Facts {
        header: Header {
            extractor: Extractor::new(7),
            content: ContentId::of(b""),
            parse: ParseStatus::Valid,
            caps: Vec::new(),
        },
        definitions: Vec::new(),
        imports: Vec::new(),
        lazy_modules: Vec::new(),
        all: Vec::new(),
    };
    Planted {
        honest: MemoryParser::new(blank),
        lie,
        asked: Cell::new(0),
    }
}

impl Parser for Planted {
    fn facts(&self, bytes: &[u8]) -> Facts {
        self.asked.set(self.asked.get() + 1);
        let mut facts = self.honest.facts(bytes);
        match self.lie {
            Lie::None => {}
            Lie::ContentOfOtherBytes => facts.header.content = ContentId::of(b""),
            Lie::CountsItsCalls => facts.header.extractor = Extractor::new(self.asked.get()),
            Lie::ExtractorOfTheBytes => {
                let length = u32::try_from(bytes.len()).unwrap_or(u32::MAX);
                facts.header.extractor = Extractor::new(length);
            }
        }
        facts
    }
}

/// The two files that each test here asks: an import, and an assignment.
const FILES: [&[u8]; 2] = [b"import os\n", b"x = 1\n"];

/// A parser whose facts state another content id fails the check.
///
/// Scenario: a parser whose every facts state the content id of no bytes is asked for two files.
///
/// Expected behavior:
/// - the check panics, saying that the header states the content id of the bytes.
#[test]
#[should_panic(expected = "the header states the content id of the bytes")]
fn a_parser_whose_facts_state_another_content_id_fails_the_check() {
    assert_reads_by_content(&planted(Lie::ContentOfOtherBytes), &FILES);
}

/// A parser that gives other facts for the same bytes fails the check.
///
/// Scenario: a parser whose facts state an extractor's version that rises at each call is asked for two files, each twice.
///
/// Expected behavior:
/// - the check panics, saying that a file asked twice gives the same facts.
#[test]
#[should_panic(expected = "a file asked twice gives the same facts")]
fn a_parser_that_gives_other_facts_for_the_same_bytes_fails_the_check() {
    assert_reads_by_content(&planted(Lie::CountsItsCalls), &FILES);
}

/// A parser whose extractor follows the bytes fails the check.
///
/// Scenario: a parser whose facts state an extractor's version equal to the length of the bytes asked is asked for two files of ten and of six bytes.
///
/// Expected behavior:
/// - the check panics, saying that every file's facts state one extractor.
#[test]
#[should_panic(expected = "every file's facts state one extractor")]
fn a_parser_whose_extractor_follows_the_bytes_fails_the_check() {
    assert_reads_by_content(&planted(Lie::ExtractorOfTheBytes), &FILES);
}

/// One file, or the same file twice, is not held to one extractor.
///
/// Scenario: a parser with no lie is asked for the same file twice, and for nothing else.
///
/// Expected behavior:
/// - the check panics, saying that two files or more are given, of different bytes.
#[test]
#[should_panic(expected = "two files or more are given, of different bytes")]
fn one_file_twice_is_not_held_to_one_extractor() {
    assert_reads_by_content(&planted(Lie::None), &[b"x = 1\n", b"x = 1\n"]);
}

/// A parser that does not lie passes the check.
///
/// Scenario: a parser with no lie is asked for two files of different bytes.
///
/// Expected behavior:
/// - two files of different bytes are given;
/// - the header of each file's facts states the content id of its bytes;
/// - each file asked twice gives the same facts;
/// - both files' facts state one extractor.
#[test]
fn a_parser_that_does_not_lie_passes_the_check() {
    assert_reads_by_content(&planted(Lie::None), &FILES);
}
