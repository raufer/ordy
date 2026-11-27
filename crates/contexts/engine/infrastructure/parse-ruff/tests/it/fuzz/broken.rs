// SPDX-License-Identifier: MIT OR Apache-2.0
//! Texts made of pieces that are not well formed, the 40 that seed 4 draws,
//! read in seven parts, a test for each, so that no test reads them all.
//! The parts are cut where the time of reading falls, not by count: a few
//! texts of millions of bytes take most of it.

use std::ops::Range;

use super::drawn::{assert_answered, broken, broken_runs, covers};

/// The parts of the texts, by their places from 0 in the order drawn.
const PARTS: [Range<usize>; 7] = [0..7, 7..15, 15..17, 17..20, 20..25, 25..30, 30..40];

/// The places of the texts that hit no cap; every other text hits one.
/// Each place's text weighs at most 4,096, the bound, by the weights that
/// `tests/it/bounds/shapes.rs` states; a text that closes every bracket and
/// string it opens is counted by its tokens, each logical line a run of its
/// own:
/// - 16: 1,787 lines of `1e5if 1jelse `, closed, each a space deeper, a
///   block of 2, and each line's `if` 1 in its own run: 2 × 1,787 + 1 =
///   3,575;
/// - 22 and 33: 906 and 2,447 of `1e5if 1jelse ` on one line, its `if`s 1
///   each: 906 and 2,447;
/// - 34: 163 of `[),`, not well formed, each followed by a line end and a
///   backslash that continues it into an indentation one space deeper: 4
///   for each `[` and 2 for each indentation, 6 × 163 = 978;
/// - 36: 955 lines of `)`, each followed as 34's are, then 1,582 written at
///   the top: a closing bracket weighs nothing, an indentation 2: 2 × 955 =
///   1,910;
/// - 39: 59 lines of `f(],` and then 501 of `{),`, each a space deeper: 4
///   for each opening bracket, 4 × 560 = 2,240, and 2 for each of 501
///   indentations, the first run's 59 among the second's: 2,240 + 1,002 =
///   3,242.
///
/// Each of the other 34 holds one run that weighs more than 4,096 alone.
const NO_CAP: [usize; 6] = [16, 22, 33, 34, 36, 39];

/// Asserts that each text at `places` is answered, and that it hits a cap
/// unless its place is one of [`NO_CAP`].
fn assert_answered_part(places: Range<usize>) {
    let runs = broken_runs();
    for place in places {
        let text = broken(runs.get(place).map_or(&[], Vec::as_slice));
        let facts = assert_answered(text.as_bytes());
        assert_eq!(
            facts.header.caps.is_empty(),
            NO_CAP.contains(&place),
            "{place}"
        );
    }
}

/// The texts made of pieces that are not well formed are read in seven parts that cover them, and some of them hit no cap.
///
/// Scenario: the parts and the places of the texts that hit no cap are held against the 40 texts that seed 4 draws.
///
/// Expected behavior:
/// - seed 4 draws 40 texts, and the seven parts cover their places, each once, in their order: a text added is read by no test until a part holds it;
/// - the places that hit no cap are among the 40, and are some of them but not all, so that the texts reach both a cap and the reading of a whole file.
#[test]
fn the_texts_not_well_formed_are_read_in_seven_parts() {
    let drawn = broken_runs().len();
    assert_eq!(drawn, 40);
    assert!(covers(&PARTS, drawn));
    let capped = (0..drawn).filter(|place| !NO_CAP.contains(place)).count();
    assert!(NO_CAP.iter().all(|place| *place < drawn));
    assert!(capped > 0 && capped < drawn, "{capped}");
}

/// No text of the first part made of pieces that are not well formed ends the process, at any depth.
///
/// Scenario: the extractor is given the texts at places 0 to 6 of the 40 that seed 4 draws, each made of one to four runs, a run being one piece that is not well formed repeated up to 3,000 times: brackets that nothing closes or that another kind closes, fields of an f-string left open, a `lambda` whose parameters hold a closing bracket, operators, `async`, `yield`, a string left open, and `if` written against a number. A third of the runs end each repetition with a line end and one space more of indentation, after a form feed, after a backslash or after neither.
///
/// Expected behavior:
/// - the extractor answers every input, the same twice, with facts that encode and read back as written, and the process ends at none of them;
/// - the texts whose places are among those that hit no cap hit none, and the others hit a cap.
#[test]
fn no_text_of_the_first_part_not_well_formed_ends_the_process() {
    assert_answered_part(PARTS[0].clone());
}

/// No text of the second part made of pieces that are not well formed ends the process, at any depth.
///
/// Scenario: the extractor is given the texts at places 7 to 14 of the 40 that seed 4 draws, each made of one to four runs, a run being one piece that is not well formed repeated up to 3,000 times: brackets that nothing closes or that another kind closes, fields of an f-string left open, a `lambda` whose parameters hold a closing bracket, operators, `async`, `yield`, a string left open, and `if` written against a number. A third of the runs end each repetition with a line end and one space more of indentation, after a form feed, after a backslash or after neither.
///
/// Expected behavior:
/// - the extractor answers every input, the same twice, with facts that encode and read back as written, and the process ends at none of them;
/// - the texts whose places are among those that hit no cap hit none, and the others hit a cap.
#[test]
fn no_text_of_the_second_part_not_well_formed_ends_the_process() {
    assert_answered_part(PARTS[1].clone());
}

/// No text of the third part made of pieces that are not well formed ends the process, at any depth.
///
/// Scenario: the extractor is given the texts at places 15 to 16 of the 40 that seed 4 draws, each made of one to four runs, a run being one piece that is not well formed repeated up to 3,000 times: brackets that nothing closes or that another kind closes, fields of an f-string left open, a `lambda` whose parameters hold a closing bracket, operators, `async`, `yield`, a string left open, and `if` written against a number. A third of the runs end each repetition with a line end and one space more of indentation, after a form feed, after a backslash or after neither.
///
/// Expected behavior:
/// - the extractor answers every input, the same twice, with facts that encode and read back as written, and the process ends at none of them;
/// - the texts whose places are among those that hit no cap hit none, and the others hit a cap.
#[test]
fn no_text_of_the_third_part_not_well_formed_ends_the_process() {
    assert_answered_part(PARTS[2].clone());
}

/// No text of the fourth part made of pieces that are not well formed ends the process, at any depth.
///
/// Scenario: the extractor is given the texts at places 17 to 19 of the 40 that seed 4 draws, each made of one to four runs, a run being one piece that is not well formed repeated up to 3,000 times: brackets that nothing closes or that another kind closes, fields of an f-string left open, a `lambda` whose parameters hold a closing bracket, operators, `async`, `yield`, a string left open, and `if` written against a number. A third of the runs end each repetition with a line end and one space more of indentation, after a form feed, after a backslash or after neither.
///
/// Expected behavior:
/// - the extractor answers every input, the same twice, with facts that encode and read back as written, and the process ends at none of them;
/// - the texts whose places are among those that hit no cap hit none, and the others hit a cap.
#[test]
fn no_text_of_the_fourth_part_not_well_formed_ends_the_process() {
    assert_answered_part(PARTS[3].clone());
}

/// No text of the fifth part made of pieces that are not well formed ends the process, at any depth.
///
/// Scenario: the extractor is given the texts at places 20 to 24 of the 40 that seed 4 draws, each made of one to four runs, a run being one piece that is not well formed repeated up to 3,000 times: brackets that nothing closes or that another kind closes, fields of an f-string left open, a `lambda` whose parameters hold a closing bracket, operators, `async`, `yield`, a string left open, and `if` written against a number. A third of the runs end each repetition with a line end and one space more of indentation, after a form feed, after a backslash or after neither.
///
/// Expected behavior:
/// - the extractor answers every input, the same twice, with facts that encode and read back as written, and the process ends at none of them;
/// - the texts whose places are among those that hit no cap hit none, and the others hit a cap.
#[test]
fn no_text_of_the_fifth_part_not_well_formed_ends_the_process() {
    assert_answered_part(PARTS[4].clone());
}

/// No text of the sixth part made of pieces that are not well formed ends the process, at any depth.
///
/// Scenario: the extractor is given the texts at places 25 to 29 of the 40 that seed 4 draws, each made of one to four runs, a run being one piece that is not well formed repeated up to 3,000 times: brackets that nothing closes or that another kind closes, fields of an f-string left open, a `lambda` whose parameters hold a closing bracket, operators, `async`, `yield`, a string left open, and `if` written against a number. A third of the runs end each repetition with a line end and one space more of indentation, after a form feed, after a backslash or after neither.
///
/// Expected behavior:
/// - the extractor answers every input, the same twice, with facts that encode and read back as written, and the process ends at none of them;
/// - the texts whose places are among those that hit no cap hit none, and the others hit a cap.
#[test]
fn no_text_of_the_sixth_part_not_well_formed_ends_the_process() {
    assert_answered_part(PARTS[5].clone());
}

/// No text of the seventh part made of pieces that are not well formed ends the process, at any depth.
///
/// Scenario: the extractor is given the texts at places 30 to 39 of the 40 that seed 4 draws, each made of one to four runs, a run being one piece that is not well formed repeated up to 3,000 times: brackets that nothing closes or that another kind closes, fields of an f-string left open, a `lambda` whose parameters hold a closing bracket, operators, `async`, `yield`, a string left open, and `if` written against a number. A third of the runs end each repetition with a line end and one space more of indentation, after a form feed, after a backslash or after neither.
///
/// Expected behavior:
/// - the extractor answers every input, the same twice, with facts that encode and read back as written, and the process ends at none of them;
/// - the texts whose places are among those that hit no cap hit none, and the others hit a cap.
#[test]
fn no_text_of_the_seventh_part_not_well_formed_ends_the_process() {
    assert_answered_part(PARTS[6].clone());
}
