// SPDX-License-Identifier: MIT OR Apache-2.0
//! The lies of whether a file's bytes are UTF-8, each failing the check by
//! the check's own words.

use super::FILES;
use crate::parser::assert_reads_by_content;
use crate::parser::planted::{Bytes, CALLERS_LETTER, CALLERS_NOT_UTF_8, misreading};

/// A parser that reads every file as not UTF-8 fails the check.
///
/// Scenario: a parser that reads every file as not UTF-8 from offset 17, which is right for the check's own file that is not UTF-8, is asked for three files beside the check's own six.
///
/// Expected behavior:
/// - the check panics, saying that a file that is UTF-8 is not read as not UTF-8.
#[test]
#[should_panic(expected = "a file that is UTF-8 is not read as not UTF-8")]
fn a_parser_that_reads_every_file_as_not_utf_8_fails_the_check() {
    assert_reads_by_content(|| misreading(Bytes::NotUtf8ForEveryFile), &FILES);
}

/// A parser that reads ASCII alone fails the check.
///
/// Scenario: a parser that reads a file as not UTF-8 from its first byte above 127 is asked for three files beside the check's own six, the first of which that holds such a byte is not UTF-8: it holds a letter of two bytes, at offset 15, before the byte that is not UTF-8, at offset 17.
///
/// Expected behavior:
/// - the check panics, saying that a file that is not UTF-8 is read as not UTF-8 from its offset.
#[test]
#[should_panic(expected = "a file that is not UTF-8 is read as not UTF-8 from its offset")]
fn a_parser_that_reads_ascii_alone_fails_the_check() {
    assert_reads_by_content(|| misreading(Bytes::ReadsAsciiAlone), &FILES);
}

/// A parser that counts a byte's offset in characters fails the check.
///
/// Scenario: a parser that says where a file stops being UTF-8 as a count of characters is asked for three files beside the check's own six, whose file that is not UTF-8 holds a letter of two bytes before the byte that is not: 16 characters stand before that byte, and 17 bytes.
///
/// Expected behavior:
/// - the check panics, saying that a file that is not UTF-8 is read as not UTF-8 from its offset.
#[test]
#[should_panic(expected = "a file that is not UTF-8 is read as not UTF-8 from its offset")]
fn a_parser_that_counts_a_byte_s_offset_in_characters_fails_the_check() {
    assert_reads_by_content(|| misreading(Bytes::OffsetInCharacters), &FILES);
}

/// A parser that counts a byte's offset from the start of its line fails the check.
///
/// Scenario: a parser that says where a file stops being UTF-8 as an offset from the start of the byte's line is asked for three files beside the check's own six, whose file that is not UTF-8 holds the byte on its second line, 7 bytes from that line's start and 17 from the file's.
///
/// Expected behavior:
/// - the check panics, saying that a file that is not UTF-8 is read as not UTF-8 from its offset.
#[test]
#[should_panic(expected = "a file that is not UTF-8 is read as not UTF-8 from its offset")]
fn a_parser_that_counts_a_byte_s_offset_from_the_start_of_its_line_fails_the_check() {
    assert_reads_by_content(|| misreading(Bytes::OffsetInItsLine), &FILES);
}

/// A parser that reads a letter of two bytes as not UTF-8 fails the check.
///
/// Scenario: a parser that reads each file that is not UTF-8 rightly, and reads a file that is UTF-8 as not UTF-8 from its first byte above 127, is asked for three files of ASCII beside the check's own six, one of which is UTF-8 and holds a letter of two bytes.
///
/// Expected behavior:
/// - the check panics, saying that a file that is UTF-8 is not read as not UTF-8.
#[test]
#[should_panic(expected = "a file that is UTF-8 is not read as not UTF-8")]
fn a_parser_that_reads_a_letter_of_two_bytes_as_not_utf_8_fails_the_check() {
    assert_reads_by_content(|| misreading(Bytes::NotUtf8ForALetter), &FILES);
}

/// A parser that calls a file of the caller's that is not UTF-8 valid fails the check.
///
/// Scenario: a parser that reads each of the check's own files rightly, and says of one file, `y = '` and then a byte that is not UTF-8, that it is valid, is asked for two files and that one.
///
/// Expected behavior:
/// - the check panics, saying that a file that is not UTF-8 is read as not UTF-8 from its offset.
#[test]
#[should_panic(expected = "a file that is not UTF-8 is read as not UTF-8 from its offset")]
fn a_parser_that_calls_a_file_of_the_caller_s_that_is_not_utf_8_valid_fails_the_check() {
    assert_reads_by_content(
        || misreading(Bytes::ValidForACallersFile),
        &[FILES[0], FILES[1], CALLERS_NOT_UTF_8],
    );
}

/// A parser that reads a file of the caller's that is UTF-8 as not UTF-8 fails the check.
///
/// Scenario: a parser that reads each of the check's own files rightly, and reads one file, `y = 'é'`, as not UTF-8 from its letter of two bytes, is asked for two files and that one.
///
/// Expected behavior:
/// - the check panics, saying that a file that is UTF-8 is not read as not UTF-8.
#[test]
#[should_panic(expected = "a file that is UTF-8 is not read as not UTF-8")]
fn a_parser_that_reads_a_file_of_the_caller_s_that_is_utf_8_as_not_utf_8_fails_the_check() {
    assert_reads_by_content(
        || misreading(Bytes::NotUtf8ForACallersFile),
        &[FILES[0], FILES[1], CALLERS_LETTER],
    );
}
