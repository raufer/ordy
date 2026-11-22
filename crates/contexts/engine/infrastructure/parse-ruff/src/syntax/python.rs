// SPDX-License-Identifier: MIT OR Apache-2.0
//! A version of Python, by its two numbers.

/// Names a version of Python by its major and minor numbers: the grammar
/// that a file is read under.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Python {
    /// The major number, `3` of Python 3.15.
    major: u8,
    /// The minor number, `15` of Python 3.15.
    minor: u8,
}

impl Python {
    /// Returns the version `major.minor`.
    #[must_use]
    pub const fn new(major: u8, minor: u8) -> Self {
        Self { major, minor }
    }

    /// Returns the major and the minor number.
    pub(crate) const fn numbers(self) -> (u8, u8) {
        (self.major, self.minor)
    }
}
