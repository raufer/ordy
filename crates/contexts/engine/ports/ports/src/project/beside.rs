// SPDX-License-Identifier: MIT OR Apache-2.0
//! What stands beside a project's file, as a reading is given it.

/// Names one entry that stands beside a project's file, in the project's own folder: a file or a link, by its name.
///
/// A reading is given each of them so that it can tell whether another
/// file describes the project too. A link arrives as a link, which no
/// reading reads through: whether a link of some name counts as the file
/// of that name is the reader's own to say.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Beside {
    /// A file of this name.
    File(String),
    /// A link of this name.
    Link(String),
}
