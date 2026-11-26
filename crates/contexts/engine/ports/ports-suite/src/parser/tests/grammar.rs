// SPDX-License-Identifier: MIT OR Apache-2.0
//! The lies of what the grammar says of a file, each failing the check by
//! the check's own words.

use super::FILES;
use crate::parser::assert_reads_by_content;
use crate::parser::planted::{CALLERS_REFUSED, Grammar, misreading};

/// A parser that says that a file that the grammar refuses is valid fails the check.
///
/// Scenario: a parser that gives a valid status for a file that the grammar refuses is asked for three files beside the check's own six, of which `def (` is such a file.
///
/// Expected behavior:
/// - the check panics, saying that a file that the grammar refuses is read as invalid.
#[test]
#[should_panic(expected = "a file that the grammar refuses is read as invalid")]
fn a_parser_that_says_that_a_file_that_the_grammar_refuses_is_valid_fails_the_check() {
    assert_reads_by_content(|| misreading(Grammar::ValidForWhatIsRefused), &FILES);
}

/// A parser that names no place where the grammar refuses a file fails the check.
///
/// Scenario: a parser that says that the grammar refuses a file, and names no place where it does, is asked for three files beside the check's own six, of which `def (` is such a file.
///
/// Expected behavior:
/// - the check panics, saying that a file that is read as invalid is refused at one place or more.
#[test]
#[should_panic(expected = "a file that is read as invalid is refused at one place or more")]
fn a_parser_that_names_no_place_where_the_grammar_refuses_a_file_fails_the_check() {
    assert_reads_by_content(|| misreading(Grammar::RefusedAtNoPlace), &FILES);
}

/// A parser that refuses a file of the caller's at no place fails the check.
///
/// Scenario: a parser that reads each of the check's own files rightly, and says of one file, whose second line the grammar refuses, that it is refused at no place, is asked for two files and that one.
///
/// Expected behavior:
/// - the check panics, saying that a file that is read as invalid is refused at one place or more.
#[test]
#[should_panic(expected = "a file that is read as invalid is refused at one place or more")]
fn a_parser_that_refuses_a_file_of_the_caller_s_at_no_place_fails_the_check() {
    assert_reads_by_content(
        || misreading(Grammar::RefusedAtNoPlaceForACallersFile),
        &[FILES[0], FILES[1], CALLERS_REFUSED],
    );
}

/// A parser that refuses what is valid fails the check.
///
/// Scenario: a parser that says of every file that is valid that the grammar refuses it on its first line is asked for three files beside the check's own six, one of which declares UTF-8 and holds a letter of two bytes.
///
/// Expected behavior:
/// - the check panics, saying that a file that declares UTF-8 and holds a letter of two bytes is read as valid.
#[test]
#[should_panic(
    expected = "a file that declares UTF-8 and holds a letter of two bytes is read as valid"
)]
fn a_parser_that_refuses_what_is_valid_fails_the_check() {
    assert_reads_by_content(|| misreading(Grammar::RefusesWhatIsValid), &FILES);
}
