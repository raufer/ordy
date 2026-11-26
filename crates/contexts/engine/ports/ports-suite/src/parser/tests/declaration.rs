// SPDX-License-Identifier: MIT OR Apache-2.0
//! The lies of the encoding that a file declares, each failing the check
//! by the check's own words.

use super::FILES;
use crate::parser::assert_reads_by_content;
use crate::parser::planted::{DECLARES_UTF_8, Declaration, misreading};

/// A parser that reads every file as encoded fails the check.
///
/// Scenario: a parser that reads every file as encoded in `latin-1` is asked for three files beside the check's own six, the first of which holds no bytes.
///
/// Expected behavior:
/// - the check panics, saying that a file is read as encoded only where it declares that encoding, which is not UTF-8.
#[test]
#[should_panic(
    expected = "a file is read as encoded only where it declares that encoding, which is not UTF-8"
)]
fn a_parser_that_reads_every_file_as_encoded_fails_the_check() {
    assert_reads_by_content(|| misreading(Declaration::EncodedForEveryFile), &FILES);
}

/// A parser that reads a file as encoded by a comment on its third line fails the check.
///
/// Scenario: a parser that reads as encoded in `latin-1` every file that writes `latin-1` anywhere is asked for two files and a third whose third line is the comment `# coding: latin-1`.
///
/// Expected behavior:
/// - the check panics, saying that a file is read as encoded only where it declares that encoding, which is not UTF-8.
#[test]
#[should_panic(
    expected = "a file is read as encoded only where it declares that encoding, which is not UTF-8"
)]
fn a_parser_that_reads_a_file_as_encoded_by_a_comment_on_its_third_line_fails_the_check() {
    let on_its_third_line: &[u8] = b"import os\n\n# coding: latin-1\n";

    assert_reads_by_content(
        || misreading(Declaration::EncodedWhereverTheNameIsWritten),
        &[FILES[0], FILES[1], on_its_third_line],
    );
}

/// A parser that reads a file as encoded by a name written before a comment fails the check.
///
/// Scenario: a parser that reads as encoded in `latin-1` every file that writes `latin-1` anywhere is asked for two files and a third whose first line writes `latin-1` in a string, and after it a comment that does not.
///
/// Expected behavior:
/// - the check panics, saying that a file is read as encoded only where it declares that encoding, which is not UTF-8.
#[test]
#[should_panic(
    expected = "a file is read as encoded only where it declares that encoding, which is not UTF-8"
)]
fn a_parser_that_reads_a_file_as_encoded_by_a_name_written_before_a_comment_fails_the_check() {
    let before_a_comment: &[u8] = b"x = 'latin-1'  # a note\n";

    assert_reads_by_content(
        || misreading(Declaration::EncodedWhereverTheNameIsWritten),
        &[FILES[0], FILES[1], before_a_comment],
    );
}

/// A parser that reads a file as encoded by a name written in no comment fails the check.
///
/// Scenario: a parser that reads as encoded in `latin-1` every file that writes `latin-1` anywhere is asked for two files and a third whose one line writes `latin-1` in a string, and holds no comment.
///
/// Expected behavior:
/// - the check panics, saying that a file is read as encoded only where it declares that encoding, which is not UTF-8.
#[test]
#[should_panic(
    expected = "a file is read as encoded only where it declares that encoding, which is not UTF-8"
)]
fn a_parser_that_reads_a_file_as_encoded_by_a_name_written_in_no_comment_fails_the_check() {
    let in_no_comment: &[u8] = b"x = 'latin-1'\n";

    assert_reads_by_content(
        || misreading(Declaration::EncodedWhereverTheNameIsWritten),
        &[FILES[0], FILES[1], in_no_comment],
    );
}

/// A parser that reads a file as encoded in an encoding of no name fails the check.
///
/// Scenario: a parser that reads a file that declares an encoding as encoded in an encoding of no name is asked for three files beside the check's own six, two of which declare `latin-1`.
///
/// Expected behavior:
/// - the check panics, saying that a file is read as encoded only where it declares that encoding, which is not UTF-8.
#[test]
#[should_panic(
    expected = "a file is read as encoded only where it declares that encoding, which is not UTF-8"
)]
fn a_parser_that_reads_a_file_as_encoded_in_an_encoding_of_no_name_fails_the_check() {
    assert_reads_by_content(|| misreading(Declaration::EncodedInNoEncoding), &FILES);
}

/// A parser that reads a file as encoded in a part of the name that it declares fails the check.
///
/// Scenario: a parser that reads every file that declares `latin-1` as encoded in `latin` is asked for three files beside the check's own six, two of which declare `latin-1`.
///
/// Expected behavior:
/// - the check panics, saying that a file is read as encoded only where it declares that encoding, which is not UTF-8.
#[test]
#[should_panic(
    expected = "a file is read as encoded only where it declares that encoding, which is not UTF-8"
)]
fn a_parser_that_reads_a_file_as_encoded_in_a_part_of_the_name_that_it_declares_fails_the_check() {
    assert_reads_by_content(|| misreading(Declaration::EncodedInAPartOfTheName), &FILES);
}

/// A parser that reads a file that declares UTF-8 as encoded fails the check.
///
/// Scenario: a parser that reads as encoded in `utf-8` every file that writes `coding: utf-8` is asked for three files beside the check's own six, one of which declares `utf-8` on its first line, between `-*-`.
///
/// Expected behavior:
/// - the check panics, saying that a file is read as encoded only where it declares that encoding, which is not UTF-8.
#[test]
#[should_panic(
    expected = "a file is read as encoded only where it declares that encoding, which is not UTF-8"
)]
fn a_parser_that_reads_a_file_that_declares_utf_8_as_encoded_fails_the_check() {
    assert_reads_by_content(|| misreading(Declaration::EncodedForUtf8), &FILES);
}

/// A parser that reads a file of the caller's that declares UTF-8 under another name as encoded fails the check.
///
/// Scenario: a parser that reads each of the check's own files rightly, and reads one file, which declares `utf8` on its second line under a program line, as encoded in `utf8`, is asked for two files and that one.
///
/// Expected behavior:
/// - the check panics, saying that a file is read as encoded only where it declares that encoding, which is not UTF-8.
#[test]
#[should_panic(
    expected = "a file is read as encoded only where it declares that encoding, which is not UTF-8"
)]
fn a_parser_that_reads_a_file_of_the_caller_s_that_declares_utf8_as_encoded_fails_the_check() {
    assert_reads_by_content(
        || misreading(Declaration::EncodedForACallersUtf8),
        &[FILES[0], FILES[1], DECLARES_UTF_8],
    );
}

/// A parser that reads no declaration fails the check.
///
/// Scenario: a parser that reads every file by its bytes alone, a file that declares an encoding as valid or as not UTF-8 from the right offset, is asked for three files beside the check's own six, two of which declare `latin-1`.
///
/// Expected behavior:
/// - the check panics, saying that a file that declares an encoding other than UTF-8 is read as encoded in it.
#[test]
#[should_panic(
    expected = "a file that declares an encoding other than UTF-8 is read as encoded in it"
)]
fn a_parser_that_reads_no_declaration_fails_the_check() {
    assert_reads_by_content(|| misreading(Declaration::ReadsNone), &FILES);
}

/// A parser that reads no declaration on a second line fails the check.
///
/// Scenario: a parser that reads a declaration on a file's first line, and reads by its bytes a file whose first line writes no `coding`, is asked for three files beside the check's own six, one of which declares `latin-1` on its second line, under a program line.
///
/// Expected behavior:
/// - the check panics, saying that a file that declares an encoding other than UTF-8 is read as encoded in it.
#[test]
#[should_panic(
    expected = "a file that declares an encoding other than UTF-8 is read as encoded in it"
)]
fn a_parser_that_reads_no_declaration_on_a_second_line_fails_the_check() {
    assert_reads_by_content(|| misreading(Declaration::ReadsNoneOnTheSecondLine), &FILES);
}

/// A parser that reads a file that is not UTF-8 as such whatever it declares fails the check.
///
/// Scenario: a parser that tries a file's bytes first, and reads a declaration only where they are UTF-8, is asked for three files beside the check's own six, one of which declares `latin-1` and holds a byte that is not UTF-8: the parser reads that one as not UTF-8, from the right offset.
///
/// Expected behavior:
/// - the check panics, saying that a file that declares an encoding other than UTF-8 is read as encoded in it.
#[test]
#[should_panic(
    expected = "a file that declares an encoding other than UTF-8 is read as encoded in it"
)]
fn a_parser_that_reads_a_file_that_is_not_utf_8_as_such_whatever_it_declares_fails_the_check() {
    assert_reads_by_content(
        || misreading(Declaration::NotUtf8WhateverIsDeclared),
        &FILES,
    );
}

/// A parser that reads a file that is UTF-8 as valid whatever it declares fails the check.
///
/// Scenario: a parser that reads a declaration only where a file's bytes are not UTF-8 is asked for three files beside the check's own six, one of which declares `latin-1` and is UTF-8: the parser reads that one as valid.
///
/// Expected behavior:
/// - the check panics, saying that a file that declares an encoding other than UTF-8 is read as encoded in it.
#[test]
#[should_panic(
    expected = "a file that declares an encoding other than UTF-8 is read as encoded in it"
)]
fn a_parser_that_reads_a_file_that_is_utf_8_as_valid_whatever_it_declares_fails_the_check() {
    assert_reads_by_content(|| misreading(Declaration::ValidWhateverIsDeclared), &FILES);
}
