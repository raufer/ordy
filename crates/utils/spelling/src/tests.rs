// SPDX-License-Identifier: MIT OR Apache-2.0
//! The distance between two texts.

use crate::distance;

/// The distance between two texts counts insertions, removals and replacements of one character.
///
/// Scenario: pairs of texts whose distance is known by hand are measured.
///
/// Expected behavior:
/// - equal texts are `0` apart, and a text is its own length from the empty one;
/// - `descrbe` is `1` from `describe`, one insertion;
/// - `kitten` is `3` from `sitting`: two replacements and one insertion;
/// - `nope` is `7` from `describe`.
#[test]
fn the_distance_counts_insertions_removals_and_replacements() {
    assert_eq!(distance("describe", "describe"), 0);
    assert_eq!(distance("", "abc"), 3);
    assert_eq!(distance("abc", ""), 3);
    assert_eq!(distance("descrbe", "describe"), 1);
    assert_eq!(distance("kitten", "sitting"), 3);
    assert_eq!(distance("nope", "describe"), 7);
}
