// SPDX-License-Identifier: MIT OR Apache-2.0
//! The check's own proof: a parser that lies in one way fails it, and one
//! that does not lie passes. The parser that lies is the in-memory form
//! behind one lie at a time.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::num::NonZeroU32;

use facts::{Cap, ContentId, Extractor, Facts, Header, ParseStatus};
use ports::{MemoryParser, Parser};

use super::assert_reads_by_content;

/// Names the one way in which a planted parser lies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lie {
    /// It lies in no way.
    None,
    /// Its facts state the content id of no bytes, whatever was asked.
    ContentOfOtherBytes,
    /// Its facts state the content id of no bytes for the last of the
    /// three files that the tests give, and for no other.
    ContentOfOtherBytesForTheLastFile,
    /// Its facts state an extractor whose version rises at each call.
    CountsItsCalls,
    /// Its facts state an extractor whose version is the bytes' length.
    ExtractorOfTheBytes,
    /// Its facts state another extractor for a file of no bytes.
    AnotherExtractorForNoBytes,
    /// It says that a file that is not UTF-8 is valid.
    ValidForNotUtf8,
    /// Its facts of a file that is not UTF-8 hold a cap.
    NotUtf8ThatSaysSomething,
    /// Once it has read a file that is not UTF-8, it reads every file
    /// that it has not read before as not UTF-8, and keeps what it gave.
    RemembersNotUtf8,
}

/// A parser in memory that lies in one way.
struct Planted {
    /// The honest parser.
    honest: MemoryParser,
    /// The way in which this one lies.
    lie: Lie,
    /// How many times it was asked.
    asked: Cell<u32>,
    /// Whether it has read a file that is not UTF-8.
    met_not_utf_8: Cell<bool>,
    /// What it gave for each file, by the content id of its bytes.
    gave: RefCell<BTreeMap<ContentId, Facts>>,
}

/// Returns a parser of the extractor of version 7 that says nothing of any
/// file, has read nothing, and lies as `lie` says.
fn planted(lie: Lie) -> Planted {
    let blank = Facts {
        header: Header {
            extractor: Extractor::new(7),
            content: ContentId::of(b""),
            parse: ParseStatus::Valid,
            caps: Vec::new(),
        },
        enclosures: Vec::new(),
        definitions: Vec::new(),
        imports: Vec::new(),
        lazy_modules: Vec::new(),
        all: Vec::new(),
    };
    Planted {
        honest: MemoryParser::new(blank),
        lie,
        asked: Cell::new(0),
        met_not_utf_8: Cell::new(false),
        gave: RefCell::new(BTreeMap::new()),
    }
}

impl Planted {
    /// Returns what this parser gives for `bytes` once it has read a file
    /// that is not UTF-8: for a file that it reads for the first time,
    /// facts that say not UTF-8; and for one that it has read, what it
    /// gave.
    fn remembered(&self, bytes: &[u8], mut facts: Facts) -> Facts {
        let before = self.met_not_utf_8.get();
        if matches!(facts.header.parse, ParseStatus::NotUtf8 { .. }) {
            self.met_not_utf_8.set(true);
        } else if before {
            facts.header.parse = ParseStatus::NotUtf8 { offset: 0 };
        }
        let mut gave = self.gave.borrow_mut();
        gave.entry(ContentId::of(bytes)).or_insert(facts).clone()
    }
}

impl Parser for Planted {
    fn facts(&self, bytes: &[u8]) -> Facts {
        self.asked.set(self.asked.get() + 1);
        let mut facts = self.honest.facts(bytes);
        let not_utf_8 = matches!(facts.header.parse, ParseStatus::NotUtf8 { .. });
        match self.lie {
            Lie::None => {}
            Lie::ContentOfOtherBytes => facts.header.content = ContentId::of(b"other"),
            Lie::ContentOfOtherBytesForTheLastFile => {
                if bytes == FILES[2] {
                    facts.header.content = ContentId::of(b"other");
                }
            }
            Lie::CountsItsCalls => facts.header.extractor = Extractor::new(self.asked.get()),
            Lie::ExtractorOfTheBytes => {
                let length = u32::try_from(bytes.len()).unwrap_or(u32::MAX);
                facts.header.extractor = Extractor::new(length);
            }
            Lie::AnotherExtractorForNoBytes => {
                if bytes.is_empty() {
                    facts.header.extractor = Extractor::new(8);
                }
            }
            Lie::ValidForNotUtf8 => {
                if not_utf_8 {
                    facts.header.parse = ParseStatus::Valid;
                }
            }
            Lie::NotUtf8ThatSaysSomething => {
                if not_utf_8 {
                    let (bound, line) = (1, NonZeroU32::MIN);
                    facts.header.caps.push(Cap::Depth { bound, line });
                }
            }
            Lie::RemembersNotUtf8 => return self.remembered(bytes, facts),
        }
        facts
    }
}

/// The three files that each test here gives: an import, an assignment,
/// and another assignment.
const FILES: [&[u8]; 3] = [b"import os\n", b"x = 1\n", b"last = True\n"];

/// A parser whose facts state another content id fails the check.
///
/// Scenario: a parser whose every facts state the content id of other bytes is asked for three files.
///
/// Expected behavior:
/// - the check panics, saying that the header states the content id of the bytes.
#[test]
#[should_panic(expected = "the header states the content id of the bytes")]
fn a_parser_whose_facts_state_another_content_id_fails_the_check() {
    assert_reads_by_content(|| planted(Lie::ContentOfOtherBytes), &FILES);
}

/// A parser that lies for the last file alone fails the check.
///
/// Scenario: a parser whose facts state the content id of other bytes for the last of three files, and for no other file, is asked for the three.
///
/// Expected behavior:
/// - the check panics, saying that the header states the content id of the bytes.
#[test]
#[should_panic(expected = "the header states the content id of the bytes")]
fn a_parser_that_lies_for_the_last_file_alone_fails_the_check() {
    assert_reads_by_content(|| planted(Lie::ContentOfOtherBytesForTheLastFile), &FILES);
}

/// A parser whose facts of a file that is not UTF-8 say something fails the check.
///
/// Scenario: a parser whose facts of a file that is not UTF-8 hold a cap, which facts that hold together never do, is asked for three files beside the check's own.
///
/// Expected behavior:
/// - the check panics, saying that the facts hold together, and are written as bytes.
#[test]
#[should_panic(expected = "the facts hold together, and are written as bytes")]
fn a_parser_whose_facts_of_a_file_that_is_not_utf_8_say_something_fails_the_check() {
    assert_reads_by_content(|| planted(Lie::NotUtf8ThatSaysSomething), &FILES);
}

/// A parser that gives other facts for the same bytes fails the check.
///
/// Scenario: a parser whose facts state an extractor's version that rises at each call is asked for three files, each twice.
///
/// Expected behavior:
/// - the check panics, saying that a file asked twice gives the same facts.
#[test]
#[should_panic(expected = "a file asked twice gives the same facts")]
fn a_parser_that_gives_other_facts_for_the_same_bytes_fails_the_check() {
    assert_reads_by_content(|| planted(Lie::CountsItsCalls), &FILES);
}

/// A parser that carries what it read from one file to the next fails the check.
///
/// Scenario: a parser that, once it has read a file that is not UTF-8, reads every file new to it as not UTF-8, and gives a file that it has read what it gave before, is asked for the check's own files, the second of which is not UTF-8, and then for three more.
///
/// Expected behavior:
/// - the check panics, saying that a parser that has read nothing gives the same facts.
#[test]
#[should_panic(expected = "a parser that has read nothing gives the same facts")]
fn a_parser_that_carries_what_it_read_from_one_file_to_the_next_fails_the_check() {
    assert_reads_by_content(|| planted(Lie::RemembersNotUtf8), &FILES);
}

/// A parser that says that a file that is not UTF-8 is valid fails the check.
///
/// Scenario: a parser that gives a valid status for bytes that are not UTF-8 is asked for three files beside the check's own.
///
/// Expected behavior:
/// - the check panics, saying that a file that is not UTF-8 is read as not UTF-8 from its offset.
#[test]
#[should_panic(expected = "a file that is not UTF-8 is read as not UTF-8 from its offset")]
fn a_parser_that_says_that_a_file_that_is_not_utf_8_is_valid_fails_the_check() {
    assert_reads_by_content(|| planted(Lie::ValidForNotUtf8), &FILES);
}

/// A parser whose extractor follows the bytes fails the check.
///
/// Scenario: a parser whose facts state an extractor's version equal to the length of the bytes asked is asked for files of several lengths.
///
/// Expected behavior:
/// - the check panics, saying that every file's facts state one extractor.
#[test]
#[should_panic(expected = "every file's facts state one extractor")]
fn a_parser_whose_extractor_follows_the_bytes_fails_the_check() {
    assert_reads_by_content(|| planted(Lie::ExtractorOfTheBytes), &FILES);
}

/// A parser that states another extractor for a file of no bytes fails the check.
///
/// Scenario: a parser whose facts state the extractor of version 8 for a file of no bytes, and of version 7 for every other, is asked for three files, none of which is empty, beside the check's own.
///
/// Expected behavior:
/// - the check panics, saying that every file's facts state one extractor.
#[test]
#[should_panic(expected = "every file's facts state one extractor")]
fn a_parser_that_states_another_extractor_for_a_file_of_no_bytes_fails_the_check() {
    assert_reads_by_content(|| planted(Lie::AnotherExtractorForNoBytes), &FILES);
}

/// One file given twice is not held to one extractor.
///
/// Scenario: a parser with no lie is asked for the same file twice, and for nothing else.
///
/// Expected behavior:
/// - the check panics, saying that two files or more are given, of different bytes.
#[test]
#[should_panic(expected = "two files or more are given, of different bytes")]
fn one_file_twice_is_not_held_to_one_extractor() {
    assert_reads_by_content(|| planted(Lie::None), &[b"x = 1\n", b"x = 1\n"]);
}

/// A parser that does not lie passes the check.
///
/// Scenario: a parser with no lie is asked for three files of different bytes.
///
/// Expected behavior:
/// - two files or more of different bytes are given;
/// - the header of each file's facts states the content id of its bytes;
/// - each file's facts hold together;
/// - each file asked twice gives the same facts, and a parser that has read nothing gives the same;
/// - the file that is not UTF-8 is read as not UTF-8 from offset 10;
/// - every file's facts state one extractor.
#[test]
fn a_parser_that_does_not_lie_passes_the_check() {
    assert_reads_by_content(|| planted(Lie::None), &FILES);
}
