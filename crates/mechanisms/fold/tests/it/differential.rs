// SPDX-License-Identifier: MIT OR Apache-2.0
//! The differential against brute force: at each width, no drawn expression can be a string that its value does not admit, and the run drew what it is meant to draw.

use importa_fold::Width;

use crate::census::{AT_THE_WIDTH, Census, TO_A_PREFIX, TO_ANYTHING};
use crate::domain::Kept;
use crate::laws::a_value_admits_every_string_of_its_expression;

/// What stands in a drawn tree: the seven operations, and the two operands
/// that are no operation.
const DRAWN: [&str; 9] = [
    "literal", "unknown", "nothing", "join", "concat", "fill", "joined", "cut", "slice",
];

/// Returns the fewest times that any of [`DRAWN`] was counted.
fn rarest(census: &Census) -> usize {
    DRAWN.iter().map(|name| census.of(name)).min().unwrap_or(0)
}

/// At a width of 1 string, a value admits every string that its expression can be.
///
/// Scenario: for each seed from 0 to 3,999 an expression is drawn by `random::drawn`, a tree of up to three operations one above the other over literals, joins of kin literals, unknown operands and the expression of no string; every string that it can be is enumerated, and its value at a width of 1 string of 1,000 characters is asked each.
///
/// Expected behavior:
/// - no expression can be a string that its value does not admit;
/// - each of the seven operations and the two other operands is drawn 400 times or more;
/// - 1,000 results or more hold exactly 1 known string, the width;
/// - 300 results or more of known operands are a prefix, and 150 or more are anything.
#[test]
fn at_a_width_of_1_string_a_value_admits_every_string_of_its_expression() {
    let run = a_value_admits_every_string_of_its_expression(&Kept(Width::new(1, 1_000)), 0..4_000);

    assert_eq!(run.as_ref().err(), None);
    let census = run.unwrap();
    assert!(rarest(&census) >= 400, "{census:?}");
    assert!(census.of(AT_THE_WIDTH) >= 1_000, "{census:?}");
    assert!(
        census.of(TO_A_PREFIX) >= 300 && census.of(TO_ANYTHING) >= 150,
        "{census:?}"
    );
}

/// At a width of 2 strings, a value admits every string that its expression can be.
///
/// Scenario: for each seed from 0 to 3,999 an expression is drawn by `random::drawn`, a tree of up to three operations one above the other over literals, joins of kin literals, unknown operands and the expression of no string; every string that it can be is enumerated, and its value at a width of 2 strings of 1,000 characters is asked each.
///
/// Expected behavior:
/// - no expression can be a string that its value does not admit;
/// - each of the seven operations and the two other operands is drawn 400 times or more;
/// - 300 results or more hold exactly 2 known strings, the width;
/// - 100 results or more of known operands are a prefix, and 50 or more are anything.
#[test]
fn at_a_width_of_2_strings_a_value_admits_every_string_of_its_expression() {
    let run = a_value_admits_every_string_of_its_expression(&Kept(Width::new(2, 1_000)), 0..4_000);

    assert_eq!(run.as_ref().err(), None);
    let census = run.unwrap();
    assert!(rarest(&census) >= 400, "{census:?}");
    assert!(census.of(AT_THE_WIDTH) >= 300, "{census:?}");
    assert!(
        census.of(TO_A_PREFIX) >= 100 && census.of(TO_ANYTHING) >= 50,
        "{census:?}"
    );
}

/// At the default width, a value admits every string that its expression can be.
///
/// Scenario: for each seed from 0 to 2,999 an expression is drawn by `random::drawn` for the default width, written out as 100 strings of 1,000 characters: once in three a grid of about 10 by 10 distinct pairs, alone, cut or joined with a leaf, and else a tree as at the other widths; every string that it can be is enumerated, and its value is asked each.
///
/// Expected behavior:
/// - no expression can be a string that its value does not admit;
/// - each of the seven operations and the two other operands is drawn 100 times or more;
/// - 30 results or more hold exactly 100 known strings, the width;
/// - 50 results or more of known operands are a prefix, and 50 or more are anything.
#[test]
fn at_the_default_width_a_value_admits_every_string_of_its_expression() {
    let run =
        a_value_admits_every_string_of_its_expression(&Kept(Width::new(100, 1_000)), 0..3_000);

    assert_eq!(run.as_ref().err(), None);
    let census = run.unwrap();
    assert!(rarest(&census) >= 100, "{census:?}");
    assert!(census.of(AT_THE_WIDTH) >= 30, "{census:?}");
    assert!(
        census.of(TO_A_PREFIX) >= 50 && census.of(TO_ANYTHING) >= 50,
        "{census:?}"
    );
}

/// At a length of 3 characters, a value admits every string that its expression can be.
///
/// Scenario: for each seed from 0 to 3,999 an expression is drawn by `random::drawn`, whose literals hold up to 4 characters and whose concatenations more; every string that it can be is enumerated, and its value at a width of 2 strings of 3 characters is asked each.
///
/// Expected behavior:
/// - no expression can be a string that its value does not admit;
/// - each of the seven operations and the two other operands is drawn 400 times or more;
/// - 300 results or more of known operands are a prefix, and 50 or more are anything.
#[test]
fn at_a_length_of_3_characters_a_value_admits_every_string_of_its_expression() {
    let run = a_value_admits_every_string_of_its_expression(&Kept(Width::new(2, 3)), 0..4_000);

    assert_eq!(run.as_ref().err(), None);
    let census = run.unwrap();
    assert!(rarest(&census) >= 400, "{census:?}");
    assert!(
        census.of(TO_A_PREFIX) >= 300 && census.of(TO_ANYTHING) >= 50,
        "{census:?}"
    );
}
