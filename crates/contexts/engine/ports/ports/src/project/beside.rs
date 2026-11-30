// SPDX-License-Identifier: MIT OR Apache-2.0
//! What stands beside a project's file, as a reading is given it.

/// Names one entry that stands beside a project's file, in the project's own folder: a file or a link, by its name.
///
/// A reading is given each of them so that it can tell whether another
/// file describes the project too, as they stand once the tree is read
/// through its links (1.78 of `docs/spec/graph.md`): a link that is read
/// through to a file arrives as the file that stands there, and a link
/// that is left out as a link, which no reading reads through. Whether a
/// link of some name counts as the file of that name is the reader's own
/// to say.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Beside {
    /// A file of this name.
    File(String),
    /// A link of this name, which is left out at its path.
    Link(String),
}
