// SPDX-License-Identifier: MIT OR Apache-2.0
//! The width: how much a value keeps.

use std::num::NonZeroUsize;

/// Holds how much a value keeps: the most known strings, one or more, and
/// the most characters of each.
///
/// A value of more known strings than `strings`, or with a known string of
/// more characters than `length`, is open: it keeps the prefix and the
/// suffix that its strings share, each of at most `length` characters. A
/// length is needed beside the number of strings, since a string
/// concatenated with itself doubles, and a few such steps in a row would
/// hold more than a machine does. So an operation costs no more than its
/// width allows: a concatenation makes at most `strings` times `strings`
/// texts of at most twice `length` characters.
///
/// A width holds at least one string, by its type: an open value that is
/// cut within its prefix is one known string, which every width holds. Its
/// length may be 0, at which the one known string is the empty text.
///
/// Each operation that takes a width fits its result to that width,
/// whatever widths its operands were made within; [`Value::cut`] and
/// [`Value::slice`] take none, and their result stands within the width
/// that their operand stands within.
///
/// [`Value::cut`]: crate::Value::cut
/// [`Value::slice`]: crate::Value::slice
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Width {
    /// The most known strings.
    strings: NonZeroUsize,
    /// The most characters of a known string, of a prefix and of a suffix.
    length: usize,
}

/// The known strings of the default width.
const HUNDRED: NonZeroUsize = match NonZeroUsize::new(100) {
    Some(strings) => strings,
    None => NonZeroUsize::MIN,
};

impl Width {
    /// The width where none is chosen: 100 known strings, of 1,000
    /// characters each.
    pub const DEFAULT: Self = Self::new(HUNDRED, 1_000);

    /// Returns the width of `strings` known strings, of `length` characters
    /// each.
    #[must_use]
    pub const fn new(strings: NonZeroUsize, length: usize) -> Self {
        Self { strings, length }
    }

    /// Returns the most known strings that a value of this width holds: one
    /// or more.
    #[must_use]
    pub const fn strings(self) -> usize {
        self.strings.get()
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
