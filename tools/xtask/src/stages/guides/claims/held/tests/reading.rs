// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where a holder stands in a guide's prose, and which holders are looked up.

use super::given::read;

/// A span directly after the words is a holder, and one that another word gives its home is not read.
///
/// Scenario: five rules of one line each. The first names a test directly after `Held by`; the second a check after "the suite's"; the third says that a lock is held by a caller, and then names a setting; the fourth names a lint after "the compiler's"; the fifth a lint with its tool, and a group after "the group".
///
/// Expected behavior:
/// - the test of the first rule is read, at its line;
/// - nothing of the other four is read.
#[test]
fn a_span_directly_after_the_words_is_a_holder_and_one_after_another_word_is_not() {
    let text = "- Held by `a_test_holds`.\n- Held by the suite's `a_check_of_the_suite`.\n- The lock is held by the first caller, and `lock_wait` says how long.\n- Held by the compiler's `dead_code`.\n- Held by `clippy::needless_pass_by_value`, which the group `pedantic_group` denies.\n";

    assert_eq!(read(text), ["1:a_test_holds"]);
}

/// The words are read in either case and as words of their own, and plain words may stand between them and what they lead to.
///
/// Scenario: six paragraphs: `held by` in small letters in the middle of a sentence; `Held By`; `upheld by`; `held bygone by`; `Held by`, then plain words, then `open with` and a name; and a name after `by` in a sentence that never says the words.
///
/// Expected behavior:
/// - the names after the words in small letters and in capitals are read;
/// - `upheld by` and `held bygone` are not the words, and their names are not read;
/// - the name after the plain words is read, as an opening;
/// - with no words in its sentence, the name after `by` is not read.
#[test]
fn the_words_are_read_in_either_case_and_as_words_of_their_own() {
    let text = "For a row, held by `a_row_has_a_case`.\n\nHeld By `a_row_names_its_hub`.\n\nA ruling upheld by `a_court_of_two`.\n\nA rule held bygone by `a_time_long_past`.\n\nHeld by the tests whose names open with `a_line_is_`.\n\nA file read by `a_reader_of_files`.\n";

    assert_eq!(
        read(text),
        [
            "1:a_row_has_a_case",
            "3:a_row_names_its_hub",
            "9:a_line_is_*"
        ]
    );
}

/// A comma, `and` and `or` each join a holder to the holder before it, and nothing else does.
///
/// Scenario: a rule names six tests after the words, joined in turn by a comma, by `and`, by a comma and `and`, by `or`, and by a comma and `or`; a second names a lint id and then a test after a comma; a third names three keys after "the key", joined by a comma and by `and`; a fourth, a fifth and a sixth each name a second name after a semicolon, after a colon, and after "which reads the key".
///
/// Expected behavior:
/// - the six tests of the first rule are read;
/// - the test after the lint id is read, since a holder of another form keeps the list;
/// - none of the three keys is read, since a join after what is no holder joins nothing;
/// - of each of the last three rules the first name alone is read.
#[test]
fn a_comma_and_and_or_each_join_a_holder_to_the_one_before_and_nothing_else_does() {
    let text = "- Held by `a_one`, `a_two` and `a_three`, and `a_four` or `a_five`, or `a_six`.\n- Held by `MAP-002`, `a_test_after_an_id`.\n- Held by the key `a_key`, `b_key` and `c_key`.\n- Held by `a_seven`; `not_after_a_semicolon` too.\n- Held by `a_eight`: `not_after_a_colon`.\n- Held by `a_nine`, which reads the key `may_depend_on`.\n";

    assert_eq!(
        read(text),
        [
            "1:a_one",
            "1:a_two",
            "1:a_three",
            "1:a_four",
            "1:a_five",
            "1:a_six",
            "2:a_test_after_an_id",
            "4:a_seven",
            "5:a_eight",
            "6:a_nine",
        ]
    );
}

/// The word `by` names one more holder in the sentence of the words, as a word of its own.
///
/// Scenario: a rule names a test after the words, a second after "and for the other by", and a third after "; by"; a second rule names a test after the words and another name after "nearby".
///
/// Expected behavior:
/// - the three tests of the first rule are read;
/// - of the second rule the first alone, since `nearby` is not the word.
#[test]
fn the_word_by_names_one_more_holder_in_the_sentence_of_the_words() {
    let text = "- Held by `a_first`, for one side, and for the other by `a_second`; by `a_third`.\n- Held by `a_fourth`, with its copy nearby `not_a_holder`.\n";

    assert_eq!(
        read(text),
        ["1:a_first", "1:a_second", "1:a_third", "2:a_fourth"]
    );
}

/// A sentence's end closes what the words opened, and a full stop inside a number ends nothing.
///
/// Scenario: three rules each name a test after the words, end the sentence, with a full stop, a question mark and an exclamation mark in turn, and name another after `by` in the next sentence; a fourth names a test, then "since 1.2 by" and a second test; a fifth says the words with no name, ends the sentence, and names one after `by` in the next; a sixth does the same after a sentence of its own; a seventh and an eighth do as the sixth, with a question mark and then a full stop, and a full stop and then an exclamation mark.
///
/// Expected behavior:
/// - of each of the first three rules the first test alone is read;
/// - both tests of the fourth are read;
/// - the names of the fifth to the eighth are not read, since the words stand in a sentence before their own, whichever marks end the sentences.
#[test]
fn a_sentence_s_end_closes_what_the_words_opened() {
    let text = "- Held by `a_first`. The key is read by `not_this_one`.\n- Held by `a_second`? It is read by `not_this_two`.\n- Held by `a_third`! It is read by `not_this_three`.\n- Held by `a_fourth`, and since 1.2 by `a_fifth`.\n- A rule held by its test. It is read by `not_this_four`.\n- A rule. It is held by a lint. It is read by `not_this_five`.\n- A rule? It is held by a lint. It is read by `not_this_six`.\n- A rule. It is held by a lint! It is read by `not_this_seven`.\n";

    assert_eq!(
        read(text),
        [
            "1:a_first",
            "2:a_second",
            "3:a_third",
            "4:a_fourth",
            "4:a_fifth"
        ]
    );
}

/// An opening is what stands directly after `open with`, a join keeps it one, and `reopen with` gives none.
///
/// Scenario: a rule says "Held by the tests whose names open with" and gives two names joined by `and`; a second says "the doors that reopen with" before a name; a third names, directly after the words, a name that ends with `_`.
///
/// Expected behavior:
/// - both names of the first rule are read as openings;
/// - the name of the second is not read;
/// - the name of the third is read whole, and not as an opening.
#[test]
fn an_opening_stands_after_open_with_and_a_join_keeps_it_one() {
    let text = "- Held by the tests whose names open with `a_line_is_` and `a_page_is_`.\n- Held by the doors that reopen with `a_door_is_`.\n- Held by `a_name_that_ends_so_`.\n";

    assert_eq!(
        read(text),
        ["1:a_line_is_*", "1:a_page_is_*", "3:a_name_that_ends_so_"]
    );
}

/// A holder before `of` and a path that is no Rust or Python file is that file's, and a file after `of` parts no list.
///
/// Scenario: a rule names a key before "of" and a TOML file; a second a key before ", a key of" and a TOML file under a folder; a third a key before "of" and a folder; a fourth three tests joined by a comma and by `and`, each before "of" and a file, a Rust file, a Python file and a stub; a fifth a test before "the proof" and a TOML file; a sixth a test before "of" and a second test's name.
///
/// Expected behavior:
/// - none of the three keys is read;
/// - the three tests of a Rust file, a Python file and a stub are read, each joined across the file before it;
/// - the test before "the proof" is read, since `proof` is not the word `of`;
/// - the test before "of" and a name that is no path is read, and that name is not.
#[test]
fn a_holder_before_of_and_a_file_that_is_no_code_is_not_looked_up() {
    let text = "- Held by `xfail_strict` of `pyproject.toml`.\n- Held by `a_key_read`, a key of `python/pyproject.toml`.\n- Held by `a_key_of_a_folder` of `settings/`.\n- Held by `a_test_of_one` of `tests.rs`, `a_test_of_two` of `test_a.py` and `a_test_of_three` of `stub.pyi`.\n- Held by `a_proof_holds`, the proof `notes.toml`.\n- Held by `a_test_of_four` of `a_test_of_five`.\n";

    assert_eq!(
        read(text),
        [
            "4:a_test_of_one",
            "4:a_test_of_two",
            "4:a_test_of_three",
            "5:a_proof_holds",
            "6:a_test_of_four",
        ]
    );
}

/// A holder is looked up when it has the form of a function's name of two words or more.
///
/// Scenario: one rule names, after the words and joined by commas, a test, a test with `()`, two names that hold digits, a type, a constant, a word with no `_`, a name with `::`, a name that opens with a digit, a path, a name that holds a capital, and a name that opens with `_`.
///
/// Expected behavior:
/// - the test, the test without its `()` and the two names with digits are read;
/// - no span of another form is read.
#[test]
fn a_holder_is_looked_up_when_it_has_the_form_of_a_function_s_name() {
    let text = "- Held by `a_key_is_read_plain`, `a_key_given_twice_is_refused()`, `map_002_the_tools_depend`, `a_test_is_test_016`, `Reader`, `KEYS_READ`, `pytest`, `formats::read_plain`, `2_keys`, `src/read/tests.rs`, `a_Key`, `_private_name`.\n";

    assert_eq!(
        read(text),
        [
            "1:a_key_is_read_plain",
            "1:a_key_given_twice_is_refused",
            "1:map_002_the_tools_depend",
            "1:a_test_is_test_016",
        ]
    );
}
