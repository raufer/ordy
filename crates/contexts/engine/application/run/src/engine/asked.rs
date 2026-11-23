// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which graph a question is asked of, and why a question has no answer.

use std::fmt;

/// Names the graph that a question is asked of: the one of the files under a folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asked {
    folder: String,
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
        }
    }

    /// Returns the folder whose graph is asked of.
    #[must_use]
    pub fn folder(&self) -> &str {
        &self.folder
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
}

impl fmt::Display for Unanswered {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSuchFolder { folder } => write!(
                formatter,
                "`{folder}` names no folder. Ask of a folder that is there."
            ),
        }
    }
}

impl std::error::Error for Unanswered {}
