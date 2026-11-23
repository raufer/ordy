// SPDX-License-Identifier: MIT OR Apache-2.0
//! The differential against brute force: at each width, no drawn expression can be a string that its value does not admit, and the run drew what it is meant to draw.

use crate::census::{
    A_DRAWN_TEXT_PAST_ASCII, A_GRID, A_LEAF_S_KIN, A_POOL_TEXT_PAST_ASCII, A_SEPARATOR,
    A_SEPARATOR_PAST_ASCII, A_SLICE_OF_AN_OPEN_VALUE, A_TREE_S_KIN, AFTER_THE_START,
    AN_UNKNOWN_OF_NO_TEXT, AN_UNKNOWN_OF_ONE_TEXT, AN_UNKNOWN_OF_TWO_TEXTS, AT_AN_END,
    AT_THE_FIRST, AT_THE_LAST, AT_THE_LENGTH, AT_THE_WIDTH, BEFORE_THE_END, GIVES_THE_EMPTY,
    GIVES_THE_WHOLE, IN_THE_FAR_END, IN_THE_NEAR_END, KEEPS_AFTER, KEEPS_BEFORE, OF_AN_OPEN_VALUE,
    OVERLAPS_ITSELF, STRADDLES, TO_A_PREFIX, TO_A_SUFFIX, TO_ANYTHING,
};
use crate::domain::{Kept, width};
use crate::laws::a_value_admits_every_string_of_its_expression;

/// What the strategies draw whatever the width, each with its least
/// number: six tenths, rounded down to two digits, of what the run that
/// counts it least counts, as `census.rs` says. The rows are the seven
/// operations and the two operands that are none; an unknown operand that
/// is really no text, one text and two texts; a text past ASCII, drawn
/// character by character and from the pool; a join of kin literals from
/// the tree's own arm and from a leaf; each choice of a cut at a separator;
/// a separator that holds a character, one that overlaps itself, and one
/// past ASCII; and a mark after the start, before the end, and at an end.
const STRATEGY: [(&str, usize); 28] = [
    ("literal", 11_000),
    ("unknown", 720),
    (AN_UNKNOWN_OF_NO_TEXT, 250),
    (AN_UNKNOWN_OF_ONE_TEXT, 250),
    (AN_UNKNOWN_OF_TWO_TEXTS, 210),
    ("nothing", 150),
    ("join", 6_800),
    ("concat", 890),
    ("fill", 550),
    ("joined", 140),
    ("cut", 590),
    ("slice", 420),
    (A_DRAWN_TEXT_PAST_ASCII, 320),
    (A_POOL_TEXT_PAST_ASCII, 680),
    (A_TREE_S_KIN, 310),
    (A_LEAF_S_KIN, 130),
    (AT_THE_FIRST, 280),
    (AT_THE_LAST, 310),
    (KEEPS_BEFORE, 300),
    (KEEPS_AFTER, 290),
    (GIVES_THE_WHOLE, 290),
    (GIVES_THE_EMPTY, 300),
    (A_SEPARATOR, 540),
    (OVERLAPS_ITSELF, 130),
    (A_SEPARATOR_PAST_ASCII, 180),
    (AFTER_THE_START, 340),
    (BEFORE_THE_END, 360),
    (AT_AN_END, 140),
];

/// At a width of 1 string, a value admits every string that its expression can be.
///
/// Scenario: for each seed from 0 to 11,999 an expression is drawn by `random::drawn`, a tree of up to three operations one above the other over literals, joins of kin literals, unknown operands and the expression of no string, whose texts hold characters of 1, 2, 3 and 4 bytes and a combining mark; every string that it can be is enumerated, and its value at a width of 1 string of 1,000 characters is asked each.
///
/// Expected behavior:
/// - no expression can be a string that its value does not admit;
/// - each row of `STRATEGY` is drawn its least number of times or more;
/// - each row of the list below is counted its least number of times or more: a result of exactly 1 known string; a fall of known operands to a prefix, to a suffix alone and to anything; and a cut of an open value, within its near end, with a separator that may straddle that end, with a separator that its far end alone holds, and between two marks.
#[test]
fn at_a_width_of_1_string_a_value_admits_every_string_of_its_expression() {
    let run = a_value_admits_every_string_of_its_expression(&Kept(width(1, 1_000)), 0..12_000);

    assert_eq!(run.as_ref().err(), None);
    let census = run.unwrap();
    assert_eq!(census.short(&STRATEGY).first(), None, "{census:?}");
    let values = [
        (AT_THE_WIDTH, 15_000),
        (TO_A_PREFIX, 1_700),
        (TO_A_SUFFIX, 550),
        (TO_ANYTHING, 490),
        (OF_AN_OPEN_VALUE, 1_600),
        (IN_THE_NEAR_END, 160),
        (STRADDLES, 96),
        (IN_THE_FAR_END, 120),
        (A_SLICE_OF_AN_OPEN_VALUE, 1_700),
    ];
    assert_eq!(census.short(&values).first(), None, "{census:?}");
}

/// At a width of 2 strings, a value admits every string that its expression can be.
///
/// Scenario: for each seed from 0 to 11,999 an expression is drawn by `random::drawn`, a tree of up to three operations one above the other over literals, joins of kin literals, unknown operands and the expression of no string, whose texts hold characters of 1, 2, 3 and 4 bytes and a combining mark; every string that it can be is enumerated, and its value at a width of 2 strings of 1,000 characters is asked each.
///
/// Expected behavior:
/// - no expression can be a string that its value does not admit;
/// - each row of `STRATEGY` is drawn its least number of times or more;
/// - each row of the list below is counted its least number of times or more: a result of exactly 2 known strings; a fall of known operands to a prefix, to a suffix alone and to anything; and a cut of an open value, within its near end, with a separator that may straddle that end, with a separator that its far end alone holds, and between two marks.
#[test]
fn at_a_width_of_2_strings_a_value_admits_every_string_of_its_expression() {
    let run = a_value_admits_every_string_of_its_expression(&Kept(width(2, 1_000)), 0..12_000);

    assert_eq!(run.as_ref().err(), None);
    let census = run.unwrap();
    assert_eq!(census.short(&STRATEGY).first(), None, "{census:?}");
    let values = [
        (AT_THE_WIDTH, 3_000),
        (TO_A_PREFIX, 1_100),
        (TO_A_SUFFIX, 370),
        (TO_ANYTHING, 250),
        (OF_AN_OPEN_VALUE, 1_500),
        (IN_THE_NEAR_END, 150),
        (STRADDLES, 84),
        (IN_THE_FAR_END, 110),
        (A_SLICE_OF_AN_OPEN_VALUE, 1_600),
    ];
    assert_eq!(census.short(&values).first(), None, "{census:?}");
}

/// At the default width, a value admits every string that its expression can be.
///
/// Scenario: for each seed from 0 to 2,999 an expression is drawn by `random::drawn` for the default width, written out as 100 strings of 1,000 characters: once in three a grid of about 10 by 10 distinct pairs, alone, cut or joined with a leaf, whose left strings share a start or none and whose right strings share an end or none, and else a tree as at the other widths; every string that it can be is enumerated, and its value is asked each.
///
/// Expected behavior:
/// - no expression can be a string that its value does not admit;
/// - each row of `STRATEGY` is drawn its least number of times or more;
/// - each row of the list below is counted its least number of times or more: a grid; a result of exactly 100 known strings; a fall of known operands to a prefix, to a suffix alone and to anything; and a cut of an open value, within its near end, with a separator that may straddle that end, with a separator that its far end alone holds, and between two marks.
#[test]
fn at_the_default_width_a_value_admits_every_string_of_its_expression() {
    let run = a_value_admits_every_string_of_its_expression(&Kept(width(100, 1_000)), 0..3_000);

    assert_eq!(run.as_ref().err(), None);
    let census = run.unwrap();
    assert_eq!(census.short(&STRATEGY).first(), None, "{census:?}");
    let values = [
        (A_GRID, 590),
        (AT_THE_WIDTH, 100),
        (TO_A_PREFIX, 100),
        (TO_A_SUFFIX, 53),
        (TO_ANYTHING, 62),
        (OF_AN_OPEN_VALUE, 280),
        (IN_THE_NEAR_END, 21),
        (STRADDLES, 17),
        (IN_THE_FAR_END, 17),
        (A_SLICE_OF_AN_OPEN_VALUE, 210),
    ];
    assert_eq!(census.short(&values).first(), None, "{census:?}");
}

/// At a length of 3 characters, a value admits every string that its expression can be.
///
/// Scenario: for each seed from 0 to 11,999 an expression is drawn by `random::drawn`, whose literals hold up to 6 characters and whose concatenations more; every string that it can be is enumerated, and its value at a width of 2 strings of 3 characters is asked each.
///
/// Expected behavior:
/// - no expression can be a string that its value does not admit;
/// - each row of `STRATEGY` is drawn its least number of times or more;
/// - each row of the list below is counted its least number of times or more: a result of exactly 2 known strings, and one that holds a known string of exactly 3 characters; a fall of known operands to a prefix, to a suffix alone and to anything; and a cut of an open value, within its near end, with a separator that may straddle that end, with a separator that its far end alone holds, and between two marks.
#[test]
fn at_a_length_of_3_characters_a_value_admits_every_string_of_its_expression() {
    let run = a_value_admits_every_string_of_its_expression(&Kept(width(2, 3)), 0..12_000);

    assert_eq!(run.as_ref().err(), None);
    let census = run.unwrap();
    assert_eq!(census.short(&STRATEGY).first(), None, "{census:?}");
    let values = [
        (AT_THE_WIDTH, 1_800),
        (AT_THE_LENGTH, 4_100),
        (TO_A_PREFIX, 3_800),
        (TO_A_SUFFIX, 370),
        (TO_ANYTHING, 220),
        (OF_AN_OPEN_VALUE, 1_600),
        (IN_THE_NEAR_END, 160),
        (STRADDLES, 100),
        (IN_THE_FAR_END, 120),
        (A_SLICE_OF_AN_OPEN_VALUE, 1_700),
    ];
    assert_eq!(census.short(&values).first(), None, "{census:?}");
}
