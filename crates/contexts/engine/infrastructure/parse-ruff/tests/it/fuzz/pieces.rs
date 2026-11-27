// SPDX-License-Identifier: MIT OR Apache-2.0
//! Texts made of pieces of Python, the 1,500 that seed 2 draws, read in two
//! halves, a test for each, so that no test reads them all.

use std::ops::Range;

use super::drawn::{Census, assert_answered, covers, pieces_of_python};

/// The halves of the texts, by their places in the order drawn, each with
/// the fewest imports and the fewest definitions its answers may hold.
const HALVES: [(Range<usize>, usize, usize); 2] = [(0..750, 55, 50), (750..1_500, 45, 50)];

/// Asserts that the texts of `half` are answered, that some are valid and
/// some refused by the grammar, and that their answers hold the imports
/// and the definitions it names.
fn assert_answered_half(half: &(Range<usize>, usize, usize)) {
    let (places, imports, definitions) = half;
    let mut census = Census::default();
    for text in pieces_of_python().get(places.clone()).unwrap_or_default() {
        census.count(&assert_answered(text.as_bytes()));
    }

    assert!(
        census.valid > 0 && census.invalid > 0,
        "{} {}",
        census.valid,
        census.invalid
    );
    assert!(
        census.imports >= *imports && census.definitions >= *definitions,
        "{} {}",
        census.imports,
        census.definitions
    );
}

/// The texts made of pieces of Python are read in two halves that cover them, and hold together what the whole held.
///
/// Scenario: the halves are held against the 1,500 texts that seed 2 draws.
///
/// Expected behavior:
/// - seed 2 draws 1,500 texts, and the two halves cover their places, each once, in their order: a text added is read by no test until a half holds it;
/// - the fewest imports of the halves add up to a hundred, and so do their fewest definitions, as the 1,500 texts were held to a hundred of each.
#[test]
fn the_texts_made_of_pieces_of_python_are_read_in_two_halves() {
    let drawn = pieces_of_python().len();
    assert_eq!(drawn, 1_500);
    let places: Vec<Range<usize>> = HALVES.iter().map(|half| half.0.clone()).collect();
    assert!(covers(&places, drawn));
    assert_eq!(HALVES.iter().map(|half| half.1).sum::<usize>(), 100);
    assert_eq!(HALVES.iter().map(|half| half.2).sum::<usize>(), 100);
}

/// No text of the first half made of pieces of Python makes the extractor panic, and those texts reach its reading of statements.
///
/// Scenario: the extractor is given the first 750 of the 1,500 texts that seed 2 draws, each made of up to 40 pieces of Python in a drawn order: keywords, names, brackets, operators, strings, line ends and indentation.
///
/// Expected behavior:
/// - the extractor answers every input, the same twice, with facts that encode and read back as written;
/// - some texts are valid and some are refused by the grammar;
/// - the answers hold the fewest imports and definitions that the half names, or more, so that the texts reach what reads them.
#[test]
fn no_text_of_the_first_half_of_pieces_of_python_makes_the_extractor_panic() {
    assert_answered_half(&HALVES[0]);
}

/// No text of the second half made of pieces of Python makes the extractor panic, and those texts reach its reading of statements.
///
/// Scenario: the extractor is given the second 750 of the 1,500 texts that seed 2 draws, each made of up to 40 pieces of Python in a drawn order: keywords, names, brackets, operators, strings, line ends and indentation.
///
/// Expected behavior:
/// - the extractor answers every input, the same twice, with facts that encode and read back as written;
/// - some texts are valid and some are refused by the grammar;
/// - the answers hold the fewest imports and definitions that the half names, or more, so that the texts reach what reads them.
#[test]
fn no_text_of_the_second_half_of_pieces_of_python_makes_the_extractor_panic() {
    assert_answered_half(&HALVES[1]);
}
