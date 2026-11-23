// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a test says that its prepared tree holds, and the two trees that
//! every adapter is given.

use std::collections::BTreeMap;

use ports::{Carried, Changes, MemoryTree, Moved, Revision, TreeError, TreePath};

/// Names what a test put at one place of the tree that it prepared.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stands {
    /// A file of these bytes.
    File(Vec<u8>),
    /// A symbolic link to this target.
    Link(Vec<u8>),
    /// A nested tree, as a submodule is.
    Nested,
}

/// Holds what a test says that the tree it prepared holds: what stands at
/// each path, in the order of the paths.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Prepared {
    /// What stands at each path.
    stands: BTreeMap<Vec<u8>, Stands>,
}

impl Prepared {
    /// Returns a tree that holds nothing.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the tree with a file of `bytes` at `path`.
    #[must_use]
    pub fn file(mut self, path: impl AsRef<[u8]>, bytes: impl AsRef<[u8]>) -> Self {
        let stands = Stands::File(bytes.as_ref().to_vec());
        self.stands.insert(path.as_ref().to_vec(), stands);
        self
    }

    /// Returns the tree with a link to `target` at `path`.
    #[must_use]
    pub fn link(mut self, path: impl AsRef<[u8]>, target: impl AsRef<[u8]>) -> Self {
        let stands = Stands::Link(target.as_ref().to_vec());
        self.stands.insert(path.as_ref().to_vec(), stands);
        self
    }

    /// Returns the tree with a nested tree at `path`.
    #[must_use]
    pub fn nested(mut self, path: impl AsRef<[u8]>) -> Self {
        self.stands.insert(path.as_ref().to_vec(), Stands::Nested);
        self
    }

    /// Returns the tree without what stands at `path`.
    #[must_use]
    pub fn without(mut self, path: impl AsRef<[u8]>) -> Self {
        self.stands.remove(path.as_ref());
        self
    }

    /// Returns what stands at each path, in the order of the paths.
    pub fn stands(&self) -> impl Iterator<Item = (&[u8], &Stands)> {
        self.stands
            .iter()
            .map(|(path, stands)| (path.as_slice(), stands))
    }

    /// Returns the in-memory form of this tree, at `revision`.
    ///
    /// # Errors
    ///
    /// [`TreeError::Outside`], when a path of the tree names no place
    /// inside a tree.
    pub fn in_memory(&self, revision: Revision) -> Result<MemoryTree, TreeError> {
        let mut tree = MemoryTree::new(revision);
        for (path, stands) in &self.stands {
            let path = TreePath::new(path.clone())?;
            tree = match stands {
                Stands::File(bytes) => tree.with_file(path, bytes.clone()),
                Stands::Link(target) => tree.with_link(path, target.clone()),
                Stands::Nested => tree.with_nested(path),
            };
        }
        Ok(tree)
    }

    /// Returns the base that every adapter is given: ten files in four
    /// folders, one of them empty.
    #[must_use]
    pub fn base() -> Self {
        Self::new()
            .file("README.md", "one\n")
            .file("fold/inner.py", "inner = 1\n")
            .file("pkg/__init__.py", "")
            .file("pkg/before.py", "moved = 'whole'\n")
            .file("pkg/edited.py", "x = 1\n")
            .file("pkg/gone.py", "gone = True\n")
            .file("pkg/kept.py", "import os\n")
            .file("pkg/old_name.py", OLD_NAME)
            .file("shape", "a file\n")
    }

    /// Returns the head that every adapter is given, which is the base
    /// with one change of each kind: `pkg/added.py` added, `pkg/gone.py`
    /// removed, `pkg/edited.py` changed, `pkg/before.py` moved whole to
    /// `pkg/sub/after.py`, `pkg/old_name.py` moved to `pkg/new_name.py`
    /// with its last line changed, the file `shape` become a folder that
    /// holds `inside.py`, and the folder `fold` become a file.
    #[must_use]
    pub fn head() -> Self {
        Self::new()
            .file("README.md", "one\n")
            .file("fold", "a file now\n")
            .file("pkg/__init__.py", "")
            .file("pkg/added.py", "added = True\n")
            .file("pkg/edited.py", "x = 2\n")
            .file("pkg/kept.py", "import os\n")
            .file("pkg/new_name.py", NEW_NAME)
            .file("pkg/sub/after.py", "moved = 'whole'\n")
            .file("shape/inside.py", "inside = 1\n")
    }

    /// Returns what changed from [`Prepared::base`] to [`Prepared::head`]
    /// by the plain comparison, which tells a move only where the bytes
    /// are the same.
    ///
    /// # Errors
    ///
    /// Never: each path written here names a place inside a tree.
    pub fn plainly_changed() -> Result<Changes, TreeError> {
        let path = |text: &str| TreePath::new(text);
        Ok(Changes {
            added: vec![
                path("fold")?,
                path("pkg/added.py")?,
                path("pkg/new_name.py")?,
                path("shape/inside.py")?,
            ],
            removed: vec![
                path("fold/inner.py")?,
                path("pkg/gone.py")?,
                path("pkg/old_name.py")?,
                path("shape")?,
            ],
            changed: vec![path("pkg/edited.py")?],
            moved: vec![Moved {
                from: path("pkg/before.py")?,
                to: path("pkg/sub/after.py")?,
                carried: Carried::Whole,
            }],
        })
    }

    /// Returns what changed from [`Prepared::base`] to [`Prepared::head`]
    /// as an adapter tells it that also takes a file for moved by the
    /// likeness of its bytes: `pkg/old_name.py` is then moved to
    /// `pkg/new_name.py`, as a guess.
    ///
    /// # Errors
    ///
    /// Never: each path written here names a place inside a tree.
    pub fn changed_by_likeness() -> Result<Changes, TreeError> {
        let path = |text: &str| TreePath::new(text);
        Ok(Changes {
            added: vec![
                path("fold")?,
                path("pkg/added.py")?,
                path("shape/inside.py")?,
            ],
            removed: vec![path("fold/inner.py")?, path("pkg/gone.py")?, path("shape")?],
            changed: vec![path("pkg/edited.py")?],
            moved: vec![
                Moved {
                    from: path("pkg/before.py")?,
                    to: path("pkg/sub/after.py")?,
                    carried: Carried::Whole,
                },
                Moved {
                    from: path("pkg/old_name.py")?,
                    to: path("pkg/new_name.py")?,
                    carried: Carried::Alike,
                },
            ],
        })
    }
}

/// The bytes of `pkg/old_name.py` in the base: twelve lines.
const OLD_NAME: &str = "import os\nimport sys\n\n\ndef first():\n    return os.sep\n\n\ndef second():\n    return sys.path\n\nLAST = 1\n";

/// The bytes of `pkg/new_name.py` in the head: the same twelve lines, the
/// last one changed.
const NEW_NAME: &str = "import os\nimport sys\n\n\ndef first():\n    return os.sep\n\n\ndef second():\n    return sys.path\n\nLAST = 2\n";
