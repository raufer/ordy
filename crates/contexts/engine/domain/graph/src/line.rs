// SPDX-License-Identifier: MIT OR Apache-2.0
//! The line that an edge, an edge into an external package and a missing import keep, and the number that a snapshot keeps one in.

use std::num::NonZeroU32;

/// Returns the number that a snapshot keeps `line` in: the line itself,
/// or 0, which is no line of a file, for none.
pub(crate) fn word(line: Option<NonZeroU32>) -> u32 {
    line.map_or(0, NonZeroU32::get)
}

/// Returns the line that `word` keeps; none for 0.
pub(crate) const fn of(word: u32) -> Option<NonZeroU32> {
    NonZeroU32::new(word)
}

/// Returns the line `number` of a file, as a builder takes one from a
/// test that writes its lines as numbers; none for 0.
#[cfg(test)]
pub(crate) const fn numbered(number: u32) -> Option<NonZeroU32> {
    NonZeroU32::new(number)
}

/// Returns the place of the line that `word` keeps among the lines given
/// for one thing: a line before every later one, and each before none.
pub(crate) const fn rank(word: u32) -> u32 {
    word.wrapping_sub(1)
}
