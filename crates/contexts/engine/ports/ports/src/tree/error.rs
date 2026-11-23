// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each request of a tree that cannot be answered, named for its condition.

use std::fmt;

use super::path::TreePath;

/// Names why a request of a tree, or for a tree, was not answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TreeError {
    /// No revision of this name is there.
    NoSuchRevision {
        /// The name that was asked for.
        revision: String,
    },
    /// The clone is shallow, and holds no revision of this name: its
    /// history is cut, and the revision may stand before the cut.
    Shallow {
        /// The name that was asked for.
        revision: String,
    },
    /// The bytes name no place inside a tree: they are empty, hold a NUL
    /// byte, or hold a part that is empty, `.` or `..`.
    Outside {
        /// The bytes that were given as a path.
        path: Vec<u8>,
    },
    /// The tree holds nothing at the path, or a folder.
    NoSuchFile {
        /// The path that was asked for.
        path: TreePath,
    },
    /// The path names a link or a nested tree, which have no bytes to give:
    /// neither is followed.
    NotAFile {
        /// The path that was asked for.
        path: TreePath,
    },
    /// The folder is in no repository, or is not there.
    NoRepository {
        /// The folder that was given.
        folder: String,
    },
    /// The store or the folder behind the tree could not be read.
    Unreadable {
        /// What was being read.
        what: String,
        /// Why it was not read, in the words of whatever refused.
        why: String,
    },
}

impl fmt::Display for TreeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSuchRevision { revision } => write!(
                formatter,
                "No revision `{revision}` is there. Name a revision that the repository holds."
            ),
            Self::Shallow { revision } => write!(
                formatter,
                "The clone is shallow and holds no revision `{revision}`, which may stand before the cut of its history. Fetch more of the history, or name a revision that the clone holds."
            ),
            Self::Outside { path } => write!(
                formatter,
                "`{}` names no place inside a tree. Give a path from the tree's top, with `/` between its parts and no part that is empty, `.` or `..`.",
                path.escape_ascii()
            ),
            Self::NoSuchFile { path } => write!(
                formatter,
                "The tree holds no file at `{path}`. Ask for a path that the tree lists as a file."
            ),
            Self::NotAFile { path } => write!(
                formatter,
                "`{path}` is a link or a nested tree, and neither is followed. Ask for a path that the tree lists as a file."
            ),
            Self::NoRepository { folder } => write!(
                formatter,
                "`{folder}` is in no repository. Give a folder of a repository."
            ),
            Self::Unreadable { what, why } => write!(
                formatter,
                "{what} could not be read: {why}. Mend what refused, and ask again."
            ),
        }
    }
}

impl std::error::Error for TreeError {}
