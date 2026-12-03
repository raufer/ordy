// SPDX-License-Identifier: MIT OR Apache-2.0
//! The check's own proof: a parser that lies in one way fails it, by the
//! check's own words, and one that does not lie passes. The parser that
//! lies is in `planted.rs`. This file holds the lies of what a file's
//! facts state beside how far the file was read, and the parser that does
//! not lie; `tests/bytes.rs`, `tests/declaration.rs` and
//! `tests/grammar.rs` hold the lies of how far a file was read, by what
//! is misread.

use super::planted::{
    CALLERS_LETTER, CALLERS_NOT_UTF_8, CALLERS_REFUSED, DECLARES, DECLARES_UTF_8, Lie, planted,
};
use super::{assert_reads_by_content, assert_states_the_stack_it_parses_on};

mod bytes;
mod declaration;
mod grammar;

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

/// A parser that says that it reads with another extractor than its facts state fails the check.
///
/// Scenario: a parser whose facts state its extractor, and which says that it reads with another, is held to reading by content over the suite's files.
///
/// Expected behavior:
/// - the check panics, saying that every file's facts state the extractor that the parser says.
#[test]
#[should_panic(expected = "every file's facts state the extractor that the parser says")]
fn a_parser_that_says_another_extractor_than_its_facts_state_fails_the_check() {
    assert_reads_by_content(|| planted(Lie::SaysAnotherExtractor), &FILES);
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

/// A parser that states half the stack that it parses a file on fails the check of its stack.
///
/// Scenario: a parser that parses a file on 2 MiB of stack, as the in-memory parser states, and states half of it, is held to stating the stack that it parses on.
///
/// Expected behavior:
/// - the check panics, saying that the parser states the stack that it parses a file on.
#[test]
#[should_panic(expected = "the parser states the stack that it parses a file on")]
fn a_parser_that_states_half_its_stack_fails_the_check() {
    assert_states_the_stack_it_parses_on(&planted(Lie::StatesHalfItsStack), 2 << 20);
}

/// A parser that does not lie passes the check.
///
/// Scenario: a parser with no lie is asked for eight files of different bytes beside the check's own six: an import and two assignments; a file whose first line is the comment `# coding: latin-1` and whose second holds a byte that is not UTF-8, which it reads as encoded in `latin-1`; a file that declares `utf8` under a program line, and one that holds a letter of two bytes, each of which it reads as valid; a file that is not UTF-8 from offset 5; and a file that it says the grammar refuses on its second line; and it is held to stating the stack that it parses on, 2 MiB.
///
/// Expected behavior:
/// - two files or more of different bytes are given;
/// - the header of each file's facts states the content id of its bytes;
/// - each file's facts hold together;
/// - each file asked twice gives the same facts, and a parser that has read nothing gives the same;
/// - each of the three files that are read as encoded, two of the check's own and one of the caller's, declares `latin-1`, and no other file is read so;
/// - each of the two files that are not UTF-8 and declare nothing is read as not UTF-8 from its offset in bytes, the check's own from 17 and the caller's from 5, and the files that are read as encoded are held to no offset;
/// - no file that is UTF-8 is read as not UTF-8;
/// - each of the two files that are read as invalid is refused at one place;
/// - `def (` is read as invalid, the check's own file that declares UTF-8 as valid, and each of its two that declare `latin-1` as encoded in it;
/// - every file's facts state one extractor;
/// - it states the stack that it parses a file on, 2 MiB.
#[test]
fn a_parser_that_does_not_lie_passes_the_check() {
    let files = [
        FILES[0],
        FILES[1],
        FILES[2],
        DECLARES,
        DECLARES_UTF_8,
        CALLERS_LETTER,
        CALLERS_NOT_UTF_8,
        CALLERS_REFUSED,
    ];

    assert_reads_by_content(|| planted(Lie::None), &files);
    assert_states_the_stack_it_parses_on(&planted(Lie::None), 2 << 20);
}
