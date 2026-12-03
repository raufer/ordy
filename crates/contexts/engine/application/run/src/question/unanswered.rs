// SPDX-License-Identifier: MIT OR Apache-2.0
//! Why a question has no answer: what the folder asked of, its working tree or its graph gives.

use std::fmt;

/// Names why a question has no answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unanswered {
    /// The folder asked of is not there, or is no folder.
    NoSuchFolder {
        /// The folder that was asked of, as it was given.
        folder: String,
    },
    /// The folder asked of is in no repository.
    NoRepository {
        /// The folder that was asked of, as it was given.
        folder: String,
    },
    /// The folder asked of lies inside a repository and is not its top.
    InsideRepository {
        /// The folder that was asked of, as it was given.
        folder: String,
        /// The top folder of the repository.
        top: String,
        /// Whether `top` is the folder as the system gives it, every link
        /// resolved; where the system could not resolve it, it is the
        /// folder as it was found, which may hold the words by which the
        /// caller reached it.
        resolved: bool,
    },
    /// The folder asked of is a repository with no working tree, or lies inside one.
    BareRepository {
        /// The folder that was asked of, as it was given.
        folder: String,
    },
    /// The folder asked of, or what it holds, could not be read.
    Unreadable {
        /// The folder that was asked of, as it was given.
        folder: String,
        /// Why it could not be read, in the words of what refused.
        why: String,
    },
    /// The entries that the tree at the folder asked of lists are no tree's.
    NotATree {
        /// The folder that was asked of, as it was given.
        folder: String,
        /// The first path, in the order of paths, that is listed twice or beneath a path at which an entry stands, as the tree writes a path.
        path: String,
        /// Whether the path is listed twice; where it is not, it is listed beneath a path at which an entry stands.
        twice: bool,
    },
    /// The graph of the files that were read could not be built, or their roots could not be found: a fault of the engine's own, and none of the files.
    Unbuilt {
        /// The folder that was asked of, as it was given.
        folder: String,
        /// What made no graph.
        why: String,
    },
}

impl fmt::Display for Unanswered {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSuchFolder { folder } => write!(
                formatter,
                "`{folder}` names no folder. Ask of a folder that is there."
            ),
            Self::NoRepository { folder } => write!(
                formatter,
                "`{folder}` is in no repository. Ask of the top of a repository's working tree."
            ),
            Self::InsideRepository { folder, top, .. } => write!(
                formatter,
                "`{folder}` lies inside the repository whose top is `{top}`. Ask of that top."
            ),
            Self::BareRepository { folder } => write!(
                formatter,
                "`{folder}` is a repository with no working tree, or lies inside one. Ask of the top of a working tree."
            ),
            Self::Unreadable { folder, why } => write!(
                formatter,
                "`{folder}`, or what it holds, could not be read: {why}. Mend what refused, and ask again."
            ),
            Self::NotATree {
                folder,
                path,
                twice,
            } => write!(
                formatter,
                "The tree at `{folder}` lists `{path}` {}. Mend what lists it, and ask again.",
                if *twice {
                    "twice"
                } else {
                    "beneath a file, a link or a nested tree"
                }
            ),
            Self::Unbuilt { folder, why } => write!(
                formatter,
                "The graph of `{folder}` could not be built. {why} Report it with what was asked."
            ),
        }
    }
}

impl std::error::Error for Unanswered {}
