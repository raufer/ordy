// SPDX-License-Identifier: MIT OR Apache-2.0
//! The copy of a text that ast-grep reads in place of a file of the tree.
//!
//! A comment that holds ast-grep's own word makes it disregard the matches
//! of that line and the next, and no option switches that off. So the word
//! is spelt otherwise in a copy, at the same length: every line and every
//! byte stays where it was, and what a match says is read from the text as
//! the tree spells it, at the place where ast-grep found it in the copy.

/// The words in a comment that tell ast-grep to disregard its matches.
const DISREGARD: &str = "ast-grep-ignore";

/// The same words, spelt so that ast-grep does not know them.
const DEFUSED: &str = "ast-grep-ign0re";

/// Returns `text` as ast-grep is given it: the words that tell it to
/// disregard its matches spelt otherwise, at the same length.
#[must_use]
pub fn defused(text: &str) -> String {
    text.replace(DISREGARD, DEFUSED)
}

/// Returns the text of `source` from byte `start` to byte `end`, as the tree
/// spells it; the empty text when the place is not in it.
#[must_use]
pub fn slice(source: &str, start: u64, end: u64) -> &str {
    let at = |byte: u64| usize::try_from(byte).unwrap_or(usize::MAX);
    source.get(at(start)..at(end)).unwrap_or_default()
}
