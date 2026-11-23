// SPDX-License-Identifier: MIT OR Apache-2.0
//! The kind of a file, and the byte that a snapshot keeps it in.

/// The kind of a file: a source file, or a test file.
///
/// The kind is given with the file: this crate reads no kind from a path.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    /// A source file: every file that is no test file.
    Source,
    /// A test file: one of the codebase's tests, or a file kept with them.
    Test,
}

impl Kind {
    /// Returns the byte that a snapshot keeps the kind in: 0 for a source
    /// file, 1 for a test file.
    pub(crate) const fn byte(self) -> u8 {
        match self {
            Self::Source => 0,
            Self::Test => 1,
        }
    }

    /// Returns the kind that `byte` keeps; none for any other byte.
    pub(crate) const fn of(byte: u8) -> Option<Self> {
        match byte {
            0 => Some(Self::Source),
            1 => Some(Self::Test),
            _ => None,
        }
    }
}
