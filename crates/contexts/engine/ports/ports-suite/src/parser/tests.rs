// SPDX-License-Identifier: MIT OR Apache-2.0
//! The check's own proof: a parser that lies in one way fails it, by the
//! check's own words, and one that does not lie passes. The parser that
//! lies is in `planted.rs`.

use super::assert_reads_by_content;
use super::planted::{DECLARES, Lie, planted};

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

/// A parser that reads every file as not UTF-8 fails the check.
///
/// Scenario: a parser that reads every file as not UTF-8 from offset 17, which is right for the check's own file that is not UTF-8, is asked for three files beside the check's own.
///
/// Expected behavior:
/// - the check panics, saying that a file that is UTF-8 is not read as not UTF-8.
#[test]
#[should_panic(expected = "a file that is UTF-8 is not read as not UTF-8")]
fn a_parser_that_reads_every_file_as_not_utf_8_fails_the_check() {
    assert_reads_by_content(|| planted(Lie::NotUtf8ForEveryFile), &FILES);
}

/// A parser that reads ASCII alone fails the check.
///
/// Scenario: a parser that reads a file as not UTF-8 from its first byte above 127 is asked for three files beside the check's own, whose file that is not UTF-8 holds a letter of two bytes, at offset 15, before the byte that is not, at offset 17.
///
/// Expected behavior:
/// - the check panics, saying that a file that is not UTF-8 is read as not UTF-8 from its offset.
#[test]
#[should_panic(expected = "a file that is not UTF-8 is read as not UTF-8 from its offset")]
fn a_parser_that_reads_ascii_alone_fails_the_check() {
    assert_reads_by_content(|| planted(Lie::ReadsAsciiAlone), &FILES);
}

/// A parser that counts a byte's offset in characters fails the check.
///
/// Scenario: a parser that says where a file stops being UTF-8 as a count of characters is asked for three files beside the check's own, whose file that is not UTF-8 holds a letter of two bytes before the byte that is not: 16 characters stand before that byte, and 17 bytes.
///
/// Expected behavior:
/// - the check panics, saying that a file that is not UTF-8 is read as not UTF-8 from its offset.
#[test]
#[should_panic(expected = "a file that is not UTF-8 is read as not UTF-8 from its offset")]
fn a_parser_that_counts_a_byte_s_offset_in_characters_fails_the_check() {
    assert_reads_by_content(|| planted(Lie::OffsetInCharacters), &FILES);
}

/// A parser that counts a byte's offset from the start of its line fails the check.
///
/// Scenario: a parser that says where a file stops being UTF-8 as an offset from the start of the byte's line is asked for three files beside the check's own, whose file that is not UTF-8 holds the byte on its second line, 7 bytes from that line's start and 17 from the file's.
///
/// Expected behavior:
/// - the check panics, saying that a file that is not UTF-8 is read as not UTF-8 from its offset.
#[test]
#[should_panic(expected = "a file that is not UTF-8 is read as not UTF-8 from its offset")]
fn a_parser_that_counts_a_byte_s_offset_from_the_start_of_its_line_fails_the_check() {
    assert_reads_by_content(|| planted(Lie::OffsetInItsLine), &FILES);
}

/// A parser that reads every file as encoded fails the check.
///
/// Scenario: a parser that reads every file as encoded in `latin-1` is asked for three files beside the check's own, none of which holds a comment.
///
/// Expected behavior:
/// - the check panics, saying that a file is read as encoded only where a comment of its first two lines writes the encoding.
#[test]
#[should_panic(
    expected = "a file is read as encoded only where a comment of its first two lines writes the encoding"
)]
fn a_parser_that_reads_every_file_as_encoded_fails_the_check() {
    assert_reads_by_content(|| planted(Lie::EncodedForEveryFile), &FILES);
}

/// A parser that reads a file as encoded by a comment on its third line fails the check.
///
/// Scenario: a parser that reads as encoded in `latin-1` every file that writes `latin-1` anywhere is asked for two files and a third whose third line is the comment `# coding: latin-1`.
///
/// Expected behavior:
/// - the check panics, saying that a file is read as encoded only where a comment of its first two lines writes the encoding.
#[test]
#[should_panic(
    expected = "a file is read as encoded only where a comment of its first two lines writes the encoding"
)]
fn a_parser_that_reads_a_file_as_encoded_by_a_comment_on_its_third_line_fails_the_check() {
    let on_its_third_line: &[u8] = b"import os\n\n# coding: latin-1\n";

    assert_reads_by_content(
        || planted(Lie::EncodedWhereverTheNameIsWritten),
        &[FILES[0], FILES[1], on_its_third_line],
    );
}

/// A parser that reads a file as encoded by a name written before a comment fails the check.
///
/// Scenario: a parser that reads as encoded in `latin-1` every file that writes `latin-1` anywhere is asked for two files and a third whose first line writes `latin-1` in a string, and after it a comment that does not.
///
/// Expected behavior:
/// - the check panics, saying that a file is read as encoded only where a comment of its first two lines writes the encoding.
#[test]
#[should_panic(
    expected = "a file is read as encoded only where a comment of its first two lines writes the encoding"
)]
fn a_parser_that_reads_a_file_as_encoded_by_a_name_written_before_a_comment_fails_the_check() {
    let before_a_comment: &[u8] = b"x = 'latin-1'  # a note\n";

    assert_reads_by_content(
        || planted(Lie::EncodedWhereverTheNameIsWritten),
        &[FILES[0], FILES[1], before_a_comment],
    );
}

/// A parser that reads a file as encoded by a name written in no comment fails the check.
///
/// Scenario: a parser that reads as encoded in `latin-1` every file that writes `latin-1` anywhere is asked for two files and a third whose one line writes `latin-1` in a string, and holds no comment.
///
/// Expected behavior:
/// - the check panics, saying that a file is read as encoded only where a comment of its first two lines writes the encoding.
#[test]
#[should_panic(
    expected = "a file is read as encoded only where a comment of its first two lines writes the encoding"
)]
fn a_parser_that_reads_a_file_as_encoded_by_a_name_written_in_no_comment_fails_the_check() {
    let in_no_comment: &[u8] = b"x = 'latin-1'\n";

    assert_reads_by_content(
        || planted(Lie::EncodedWhereverTheNameIsWritten),
        &[FILES[0], FILES[1], in_no_comment],
    );
}

/// A parser that reads a file as encoded in an encoding of no name fails the check.
///
/// Scenario: a parser that reads a file that declares an encoding as encoded in an encoding of no name is asked for two files and a third whose first line is the comment `# coding: latin-1`.
///
/// Expected behavior:
/// - the check panics, saying that a file is read as encoded only where a comment of its first two lines writes the encoding.
#[test]
#[should_panic(
    expected = "a file is read as encoded only where a comment of its first two lines writes the encoding"
)]
fn a_parser_that_reads_a_file_as_encoded_in_an_encoding_of_no_name_fails_the_check() {
    assert_reads_by_content(
        || planted(Lie::EncodedInNoEncoding),
        &[FILES[0], FILES[1], DECLARES],
    );
}

/// A parser that says that a file that the grammar refuses is valid fails the check.
///
/// Scenario: a parser that gives a valid status for a file that the grammar refuses is asked for three files beside the check's own, of which `def (` is such a file.
///
/// Expected behavior:
/// - the check panics, saying that a file that the grammar refuses is read as invalid, at one place or more.
#[test]
#[should_panic(
    expected = "a file that the grammar refuses is read as invalid, at one place or more"
)]
fn a_parser_that_says_that_a_file_that_the_grammar_refuses_is_valid_fails_the_check() {
    assert_reads_by_content(|| planted(Lie::ValidForWhatTheGrammarRefuses), &FILES);
}

/// A parser that names no place where the grammar refuses a file fails the check.
///
/// Scenario: a parser that says that the grammar refuses a file, and names no place where it does, is asked for three files beside the check's own, of which `def (` is such a file.
///
/// Expected behavior:
/// - the check panics, saying that a file that the grammar refuses is read as invalid, at one place or more.
#[test]
#[should_panic(
    expected = "a file that the grammar refuses is read as invalid, at one place or more"
)]
fn a_parser_that_names_no_place_where_the_grammar_refuses_a_file_fails_the_check() {
    assert_reads_by_content(|| planted(Lie::InvalidAtNoPlace), &FILES);
}

/// A parser that does not lie passes the check.
///
/// Scenario: a parser with no lie is asked for four files of different bytes beside the check's own: an import, two assignments, and a file whose first line is the comment `# coding: latin-1` and whose second holds a byte that is not UTF-8, which the parser reads as encoded in `latin-1`.
///
/// Expected behavior:
/// - two files or more of different bytes are given;
/// - the header of each file's facts states the content id of its bytes;
/// - each file's facts hold together;
/// - each file asked twice gives the same facts, and a parser that has read nothing gives the same;
/// - the one file that is read as encoded writes its encoding in a comment of its first line, and none of the check's own is read so;
/// - the check's own file that is not UTF-8 is read as not UTF-8 from offset 17, in bytes, and the file that is read as encoded is held to no offset;
/// - no file that is UTF-8 is read as not UTF-8;
/// - `def (` is read as invalid, at one place;
/// - every file's facts state one extractor.
#[test]
fn a_parser_that_does_not_lie_passes_the_check() {
    let files = [FILES[0], FILES[1], FILES[2], DECLARES];

    assert_reads_by_content(|| planted(Lie::None), &files);
}
