// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which state of the files a profile is of.

/// Names which state of the files a graph was read from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Revision {
    /// A revision that a history holds, by the id that the history gives it.
    Fixed(String),
    /// The files as they stand in a folder, which nothing names.
    Working,
}
