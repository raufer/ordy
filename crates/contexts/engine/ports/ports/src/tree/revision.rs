// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which state of the files a tree is.

use std::fmt;

/// Names which state of the files a tree is.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Revision {
    /// A state that a history holds, by the id that the history gives it:
    /// the files of a fixed revision never change, so two trees of one
    /// history with the same id hold the same files.
    Fixed(String),
    /// The files as they stand in a folder, with work that no history
    /// holds: nothing names this state, and a later reading may differ.
    Working,
}

impl fmt::Display for Revision {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Fixed(id) => formatter.write_str(id),
            Self::Working => formatter.write_str("the working tree"),
        }
    }
}
