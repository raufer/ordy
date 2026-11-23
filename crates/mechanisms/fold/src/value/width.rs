// SPDX-License-Identifier: MIT OR Apache-2.0
//! The width: how much a value keeps.

/// Holds how much a value keeps: the most known strings, and the most
/// characters of each.
///
/// A value of more known strings than `strings`, or with a known string of
/// more characters than `length`, is open: it keeps the prefix and the
/// suffix that its strings share, each of at most `length` characters. A
/// length is needed beside the number of strings, since a string
/// concatenated with itself doubles, and a few such steps in a row would
/// hold more than a machine does. So an operation's cost is bounded by its
/// width: a concatenation makes at most `strings` times `strings` texts of
/// at most twice `length` characters.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Width {
    /// The most known strings.
    strings: usize,
    /// The most characters of a known string, of a prefix and of a suffix.
    length: usize,
}

impl Width {
    /// The width where none is chosen: 100 known strings, of 1,000
    /// characters each.
    pub const DEFAULT: Self = Self::new(100, 1_000);

    /// Returns the width of `strings` known strings, of `length` characters
    /// each.
    #[must_use]
    pub const fn new(strings: usize, length: usize) -> Self {
        Self { strings, length }
    }

    /// Returns the most known strings that a value of this width holds.
    #[must_use]
    pub const fn strings(self) -> usize {
        self.strings
    }

    /// Returns the most characters of a known string, of a prefix and of a
    /// suffix of this width.
    #[must_use]
    pub const fn length(self) -> usize {
        self.length
    }
}

impl Default for Width {
    fn default() -> Self {
        Self::DEFAULT
    }
}
