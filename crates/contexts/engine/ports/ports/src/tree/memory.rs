// SPDX-License-Identifier: MIT OR Apache-2.0
//! The in-memory form of a tree and of the revisions that give one: what
//! stands for the outside world in tests.

use std::collections::{BTreeMap, BTreeSet};

use super::entry::{Entry, Kind, Token};
use super::error::TreeError;
use super::path::TreePath;
use super::port::{Revisions, Tree};
use super::revision::Revision;

/// Holds a tree in memory: what a test states that the outside holds.
///
/// A file's token is its bytes themselves, so two files carry equal tokens
/// exactly where their bytes are equal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MemoryTree {
    /// Which revision the tree is.
    revision: Revision,
    /// What stands at each path.
    held: BTreeMap<TreePath, Held>,
}

/// What stands at a path of a tree in memory.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Held {
    /// A file's bytes.
    File(Vec<u8>),
    /// A link's target.
    Link(Vec<u8>),
    /// A nested tree.
    Nested,
}

impl MemoryTree {
    /// Returns a tree at `revision` that holds nothing.
    #[must_use]
    pub const fn new(revision: Revision) -> Self {
        Self {
            revision,
            held: BTreeMap::new(),
        }
    }

    /// Returns the tree with a file of `bytes` at `path`, in place of what
    /// stood there.
    #[must_use]
    pub fn with_file(mut self, path: TreePath, bytes: impl Into<Vec<u8>>) -> Self {
        self.held.insert(path, Held::File(bytes.into()));
        self
    }

    /// Returns the tree with a link to `target` at `path`, in place of what
    /// stood there.
    #[must_use]
    pub fn with_link(mut self, path: TreePath, target: impl Into<Vec<u8>>) -> Self {
        self.held.insert(path, Held::Link(target.into()));
        self
    }

    /// Returns the tree with a nested tree at `path`, in place of what
    /// stood there.
    #[must_use]
    pub fn with_nested(mut self, path: TreePath) -> Self {
        self.held.insert(path, Held::Nested);
        self
    }

    /// Returns the bytes of the file at `path`, or why there is none.
    fn file(&self, path: &TreePath) -> Result<&Vec<u8>, TreeError> {
        match self.held.get(path) {
            Some(Held::File(bytes)) => Ok(bytes),
            Some(Held::Link(_) | Held::Nested) => Err(TreeError::NotAFile { path: path.clone() }),
            None => Err(TreeError::NoSuchFile { path: path.clone() }),
        }
    }
}

impl Tree for MemoryTree {
    fn revision(&self) -> Revision {
        self.revision.clone()
    }

    fn entries(&self) -> Result<Vec<Entry>, TreeError> {
        Ok(self
            .held
            .iter()
            .map(|(path, held)| Entry {
                path: path.clone(),
                kind: match held {
                    Held::File(_) => Kind::File,
                    Held::Link(target) => Kind::Link(target.clone()),
                    Held::Nested => Kind::Nested,
                },
            })
            .collect())
    }

    fn tokens(&self, paths: &[TreePath]) -> Result<Vec<Token>, TreeError> {
        paths
            .iter()
            .map(|path| self.file(path).map(|bytes| Token::new(bytes.clone())))
            .collect()
    }

    fn bytes(&self, path: &TreePath) -> Result<Vec<u8>, TreeError> {
        self.file(path).cloned()
    }
}

/// Holds trees in memory, each under the name of its revision: what a test
/// states that a history holds.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MemoryRevisions {
    /// The tree that each name gives.
    trees: BTreeMap<String, MemoryTree>,
    /// The names that stand before the cut of a shallow clone.
    cut: BTreeSet<String>,
}

impl MemoryRevisions {
    /// Returns revisions that hold no tree.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the revisions with `tree` under `name`.
    #[must_use]
    pub fn with(mut self, name: &str, tree: MemoryTree) -> Self {
        self.trees.insert(name.to_owned(), tree);
        self
    }

    /// Returns the revisions as a shallow clone whose cut `name` stands
    /// before: asking for it is refused as a shallow clone refuses.
    #[must_use]
    pub fn cut_before(mut self, name: &str) -> Self {
        self.cut.insert(name.to_owned());
        self
    }
}

impl Revisions for MemoryRevisions {
    type Tree = MemoryTree;

    fn tree(&self, name: &str) -> Result<MemoryTree, TreeError> {
        let revision = name.to_owned();
        if self.cut.contains(name) {
            return Err(TreeError::Shallow { revision });
        }
        self.trees
            .get(name)
            .cloned()
            .ok_or(TreeError::NoSuchRevision { revision })
    }
}
