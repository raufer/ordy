// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which graph a question is asked of.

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

    /// Returns the same question, with `roots` as the roots given for its graph, in their order, which is then the one order that is allowed for every file, each the path of a folder from the folder's top.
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
