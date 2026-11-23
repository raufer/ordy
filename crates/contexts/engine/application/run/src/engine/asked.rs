// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which graph a question is asked of, and why a question has no answer.

use std::fmt;

/// Names the graph that a question is asked of: the one of the files under a folder, with the roots that were given for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asked {
    folder: String,
    roots: Vec<String>,
}

impl Asked {
    /// The folder that a question which names none is asked of: the current one.
    pub const HERE: &'static str = ".";

    /// Returns the graph of the current folder, [`Asked::HERE`].
    #[must_use]
    pub fn here() -> Self {
        Self::at(Self::HERE)
    }

    /// Returns the graph of the files under `folder`, a path as the caller gave it, whole.
    #[must_use]
    pub fn at(folder: impl Into<String>) -> Self {
        Self {
            folder: folder.into(),
            roots: Vec::new(),
        }
    }

    /// Returns the same question, with `roots` as the roots given for its graph, in the order in which Python searches them, each the path of a folder from the folder's top.
    #[must_use]
    pub fn with_roots(self, roots: impl IntoIterator<Item = String>) -> Self {
        Self {
            roots: roots.into_iter().collect(),
            ..self
        }
    }

    /// Returns the folder whose graph is asked of.
    #[must_use]
    pub fn folder(&self) -> &str {
        &self.folder
    }

    /// Returns the roots given for the graph, in their order; none when none was given.
    #[must_use]
    pub fn roots(&self) -> &[String] {
        &self.roots
    }
}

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
    /// A root holds no file of the codebase.
    UnknownRoot {
        /// The root, by its path from the folder's top.
        root: String,
        /// Where the root comes from: `given`, or the path of the `pyproject.toml` that states it.
        source: String,
    },
    /// The graph of the files that were read could not be built.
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
            Self::InsideRepository { folder, top } => write!(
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
            Self::UnknownRoot { root, source } => write!(
                formatter,
                "The root `{root}`, {source}, holds no file of the codebase. Give roots under which its files stand."
            ),
            Self::Unbuilt { folder, why } => write!(
                formatter,
                "The graph of `{folder}` could not be built: {why}. Report it with what was asked."
            ),
        }
    }
}

impl std::error::Error for Unanswered {}
