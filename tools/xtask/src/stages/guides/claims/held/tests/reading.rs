// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which spans of a guide's prose are read as holders, and which are a file's.

use super::given::read;

/// Every span of a name's form after the words, on their line, is read, wherever on the line it stands.
///
/// Scenario: six paragraphs. The first names a lint id and a stage after `Held by`, and a test after a colon; the second names a lint id, and two tests in the next sentence of the line; the third names a check after "the suite's", and a test after a semicolon; the fourth names a test and then says the words; the fifth, of two lines, says the words on its first line and names a test on each; the sixth names a test and never says the words.
///
/// Expected behavior:
/// - the test after the colon, the two tests of the later sentence, the check after "the suite's" and the test after the semicolon are read, each at its line;
/// - the test that stands before the words is not read;
/// - of the paragraph of two lines, the test on the words' own line is read, and the one on the next line is not;
/// - with no words on its line, a test is not read.
#[test]
fn every_span_of_a_name_s_form_after_the_words_on_their_line_is_read() {
    let text = "Held by `STRUCT-009`, in the stage `sizes`: `a_folder_of_one_entry_is_found`.\n\nHeld by `TEST-016`, for a test of Rust. `a_test_removed_is_found` and `a_renamed_test_is_a_removal` prove it.\n\nHeld by the suite's `assert_holds_bytes`; `a_tree_refuses_a_path`, for the rest.\n\nThe test `a_name_stands_before` is what this is held by.\n\nHeld by `a_first_line_holds`, and\nby `a_second_line_holds`.\n\nAs `a_name_with_no_words` shows.\n";

    assert_eq!(
        read(text),
        [
            "1:a_folder_of_one_entry_is_found",
            "3:a_test_removed_is_found",
            "3:a_renamed_test_is_a_removal",
            "5:assert_holds_bytes",
            "5:a_tree_refuses_a_path",
            "9:a_first_line_holds",
        ]
    );
}

/// The words are read in either case, and as words of their own.
///
/// Scenario: four paragraphs: `held by` in small letters in the middle of a sentence; `Held By`; `upheld by`; and `held bygone by`; each before a name.
///
/// Expected behavior:
/// - the names after the words in small letters and in capitals are read;
/// - `upheld by` and `held bygone` are not the words, and their names are not read.
#[test]
fn the_words_are_read_in_either_case_and_as_words_of_their_own() {
    let text = "For a row, held by `a_row_has_a_case`.\n\nHeld By `a_row_names_its_hub`.\n\nA ruling upheld by `a_court_of_two`.\n\nA rule held bygone by `a_time_long_past`.\n";

    assert_eq!(read(text), ["1:a_row_has_a_case", "3:a_row_names_its_hub"]);
}

/// A span is read when it has the form of a function's name of two words or more, and one that ends with `_` is an opening.
///
/// Scenario: one rule names, after the words, a test, a test with `()`, two names that hold digits, a name that ends with `_`, a type, a constant, a word with no `_`, a name with `::`, a name that opens with a digit, a path, a name that holds a capital, and a name that opens with `_`.
///
/// Expected behavior:
/// - the test, the test without its `()` and the two names with digits are read whole;
/// - the name that ends with `_` is read as an opening;
/// - no span of another form is read.
#[test]
fn a_span_is_read_when_it_has_the_form_of_a_function_s_name() {
    let text = "- Held by `a_key_is_read_plain`, `a_key_given_twice_is_refused()`, `map_002_the_tools_depend`, `a_test_is_test_016`, the tests that open with `a_line_is_`, `Reader`, `KEYS_READ`, `pytest`, `formats::read_plain`, `2_keys`, `src/read/tests.rs`, `a_Key`, `_private_name`.\n";

    assert_eq!(
        read(text),
        [
            "1:a_key_is_read_plain",
            "1:a_key_given_twice_is_refused",
            "1:map_002_the_tools_depend",
            "1:a_test_is_test_016",
            "1:a_line_is_*",
        ]
    );
}

/// A name before `of` and a path that is no Rust or Python file is that file's, and so is each name joined to it from before.
///
/// Scenario: ten rules. Two keys joined by `and` before "of" and a TOML file; one key before "of" and a TOML file; a key before ", a key of" and a TOML file under a folder; a key before "of" and a folder; six keys joined in turn by a comma, by `and`, by a comma and `and`, by `or`, and by a comma and `or`, before "of" and a TOML file; three keys before "of" and a TOML file, then a test after ", and by"; a key after a semicolon and a second key before "of" and a TOML file; three tests, each before "of" and a file, a Rust file, a Python file and a stub; a test before "the proof" and a TOML file; and a test before "of" and a second test.
///
/// Expected behavior:
/// - none of the keys of the first six rules is read, and the test after the three keys' file is;
/// - the key after the semicolon is read, since a semicolon joins nothing, and the key before "of" is not;
/// - the three tests of a Rust file, a Python file and a stub are read;
/// - the test before "the proof" is read, since `proof` is not the word `of`;
/// - both tests of the last rule are read, since a test's name is no path.
#[test]
fn a_name_before_of_and_a_file_that_is_no_code_is_that_file_s_with_each_name_joined_to_it() {
    let text = "- Held by `root_package` and `containers` of `pyproject.toml`.\n- Held by `xfail_strict` of `pyproject.toml`.\n- Held by `a_key_read`, a key of `python/pyproject.toml`.\n- Held by `a_key_of_a_folder` of `settings/`.\n- Held by `k_one`, `k_two` and `k_three`, and `k_four` or `k_five`, or `k_six` of `keys.toml`.\n- Held by `a_first`, `a_second`, and `a_third` of `notes.toml`, and by `a_fourth_is_a_test`.\n- Held by `a_lone_key`; `b_key` of `notes.toml`.\n- Held by `a_test_of_one` of `tests.rs`, `a_test_of_two` of `test_a.py` and `a_test_of_three` of `stub.pyi`.\n- Held by `a_proof_holds`, the proof `notes.toml`.\n- Held by `a_test_of_four` of `a_test_of_five`.\n";

    assert_eq!(
        read(text),
        [
            "6:a_fourth_is_a_test",
            "7:a_lone_key",
            "8:a_test_of_one",
            "8:a_test_of_two",
            "8:a_test_of_three",
            "9:a_proof_holds",
            "10:a_test_of_four",
            "10:a_test_of_five",
        ]
    );
}
