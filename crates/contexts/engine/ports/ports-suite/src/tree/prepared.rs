// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a test says that its prepared tree holds, and the two trees that
//! every adapter is given.

use std::collections::BTreeMap;

use ports::{Carried, Changes, MemoryTree, Moved, Revision, TreeError, TreePath};

/// Names what a test placed at one path of the tree that it prepared.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Placed {
    /// A file of these bytes.
    File(Vec<u8>),
    /// A symbolic link to this target.
    Link(Vec<u8>),
    /// A nested tree, as a submodule is.
    Nested,
}

/// Holds what a test says that the tree it prepared holds: what it placed
/// at each path, in the order of the paths.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Prepared {
    /// What was placed at each path.
    placed: BTreeMap<Vec<u8>, Placed>,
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
        let placed = Placed::File(bytes.as_ref().to_vec());
        self.placed.insert(path.as_ref().to_vec(), placed);
        self
    }

    /// Returns the tree with a link to `target` at `path`.
    #[must_use]
    pub fn link(mut self, path: impl AsRef<[u8]>, target: impl AsRef<[u8]>) -> Self {
        let placed = Placed::Link(target.as_ref().to_vec());
        self.placed.insert(path.as_ref().to_vec(), placed);
        self
    }

    /// Returns the tree with a nested tree at `path`.
    #[must_use]
    pub fn nested(mut self, path: impl AsRef<[u8]>) -> Self {
        self.placed.insert(path.as_ref().to_vec(), Placed::Nested);
        self
    }

    /// Returns the tree without what was placed at `path`.
    #[must_use]
    pub fn without(mut self, path: impl AsRef<[u8]>) -> Self {
        self.placed.remove(path.as_ref());
        self
    }

    /// Returns what was placed at each path, in the order of the paths.
    pub fn placed(&self) -> impl Iterator<Item = (&[u8], &Placed)> {
        self.placed
            .iter()
            .map(|(path, placed)| (path.as_slice(), placed))
    }

    /// Returns the in-memory form of this tree, at `revision`.
    ///
    /// # Errors
    ///
    /// [`TreeError::Outside`], when a path of the tree names no place
    /// inside a tree; [`TreeError::Beneath`], when one of its paths lies
    /// beneath another that is no folder.
    pub fn in_memory(&self, revision: Revision) -> Result<MemoryTree, TreeError> {
        let mut tree = MemoryTree::new(revision);
        for (path, placed) in &self.placed {
            let path = TreePath::new(path.clone())?;
            tree = match placed {
                Placed::File(bytes) => tree.with_file(path, bytes.clone())?,
                Placed::Link(target) => tree.with_link(path, target.clone())?,
                Placed::Nested => tree.with_nested(path)?,
            };
        }
        Ok(tree)
    }

    /// Returns the base that every adapter is given: twenty files,
    /// seventeen links and two nested trees, placed so that each check
    /// has what it asks.
    ///
    /// `a-b.py`, `a.py` and `a/x.py` stand in that order byte by byte, and
    /// in another folder by folder. `pkg/twin_a.py` and `pkg/twin_b.py`
    /// hold the same bytes, and `pkg/__init__.py` none. `pkg/café.py` is
    /// named with a composed letter, and `pkg/cafz.py` stands before it
    /// byte by byte, and after it by a signed byte or by the letter
    /// decomposed. `links/escape` points out of the
    /// tree, `links/folder` at the folder `pkg`, and `links/moving` at a
    /// file. `vendor/kept` and `vendor/old` are nested trees. The other
    /// links are one of each kind that a reading through meets, and
    /// `links.rs` says where each leads.
    #[must_use]
    pub fn base() -> Self {
        Self::unchanged()
            .file("fold/inner.py", "inner = 1\n")
            .link("links/moving", "../pkg/kept.py")
            .file("links/was_file.py", "soon = 'a link'\n")
            .file("pkg/before.py", "moved = 'whole'\n")
            .file("pkg/edited.py", "x = 1\n")
            .file("pkg/gone.py", "gone = True\n")
            .file("pkg/old_empty.py", "")
            .file("pkg/old_name.py", OLD_NAME)
            .file("shape", "a file\n")
            .nested("vendor/old")
    }

    /// Returns the head that every adapter is given, which is the base
    /// with these changes: `pkg/added.py` added; `pkg/gone.py` removed;
    /// `pkg/edited.py` changed; `pkg/before.py` moved whole to
    /// `pkg/sub/after.py`; the empty `pkg/old_empty.py` removed and an
    /// empty `pkg/sub/new_empty.py` added, which is no move, since an
    /// empty file never moves; `pkg/old_name.py` moved to `pkg/new_name.py`
    /// with its last line changed; `pkg/copy.py` added with the bytes of
    /// `pkg/kept.py`, which stays; the file `shape` become a folder that
    /// holds `inside.py`, and the folder `fold` become a file; the link
    /// `links/moving` pointing at another file, and the file
    /// `links/was_file.py` become a link; the nested tree `vendor/old`
    /// removed, and `vendor/new` added.
    #[must_use]
    pub fn head() -> Self {
        Self::unchanged()
            .file("fold", "a file now\n")
            .link("links/moving", "../pkg/edited.py")
            .link("links/was_file.py", "../pkg/kept.py")
            .file("pkg/added.py", "added = True\n")
            .file("pkg/copy.py", "import os\n")
            .file("pkg/edited.py", "x = 2\n")
            .file("pkg/new_name.py", NEW_NAME)
            .file("pkg/sub/after.py", "moved = 'whole'\n")
            .file("pkg/sub/new_empty.py", "")
            .file("shape/inside.py", "inside = 1\n")
            .nested("vendor/new")
    }

    /// Returns what the base and the head both hold, unchanged: twelve
    /// files, sixteen links and one nested tree.
    ///
    /// After `links/escape`, `links/folder` and `links/moving`, which the
    /// two trees hold from the first, each link is one kind that a reading
    /// through meets, and stands after `links/escape` in the order of the
    /// paths, so that this one stays the first that is no file.
    fn unchanged() -> Self {
        Self::new()
            .file("README.md", "one\n")
            .file("a-b.py", "sibling = '-'\n")
            .file("a.py", "sibling = '.'\n")
            .file("a/x.py", "inside = 'a'\n")
            .link("links/escape", "../../outside.txt")
            .link("links/folder", "../pkg")
            .link("links/letter", b"../pkg/caf\xe9.py")
            .link("links/more", "moving")
            .link("links/nothing", "../pkg/absent.py")
            .link("links/one", "two")
            .link("links/othercase", "../PKG/kept.py")
            .link("links/slash", "../a/")
            .link("links/through.py", "folder/kept.py")
            .link("links/two", "one")
            .link("links/under", "../vendor/kept/inside.py")
            .link("links/up", "..")
            .link("links/vendored", "../vendor/kept")
            .link("links/whole", "/outside/whole.txt")
            .file("round/left/one.py", "one = 1\n")
            .link("round/left/to_right", "../right")
            .link("round/right/to_left", "../left")
            .file("round/right/two.py", "two = 2\n")
            .file("pkg/__init__.py", "")
            .file("pkg/caf\u{e9}.py", "accent = True\n")
            .file("pkg/cafz.py", "sibling = 'z'\n")
            .file("pkg/kept.py", "import os\n")
            .file("pkg/twin_a.py", "twin = True\n")
            .file("pkg/twin_b.py", "twin = True\n")
            .nested("vendor/kept")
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
                path("pkg/copy.py")?,
                path("pkg/new_name.py")?,
                path("pkg/sub/new_empty.py")?,
                path("shape/inside.py")?,
                path("vendor/new")?,
            ],
            removed: vec![
                path("fold/inner.py")?,
                path("pkg/gone.py")?,
                path("pkg/old_empty.py")?,
                path("pkg/old_name.py")?,
                path("shape")?,
                path("vendor/old")?,
            ],
            changed: vec![
                path("links/moving")?,
                path("links/was_file.py")?,
                path("pkg/edited.py")?,
            ],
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
    /// `pkg/new_name.py`, as a guess, where the plain comparison removes
    /// the one and adds the other.
    ///
    /// # Errors
    ///
    /// Never: each path written here names a place inside a tree.
    pub fn changed_by_likeness() -> Result<Changes, TreeError> {
        let mut changes = Self::plainly_changed()?;
        let from = TreePath::new("pkg/old_name.py")?;
        let to = TreePath::new("pkg/new_name.py")?;
        changes.removed.retain(|path| *path != from);
        changes.added.retain(|path| *path != to);
        changes.moved.push(Moved {
            from,
            to,
            carried: Carried::Alike,
        });
        Ok(changes.sorted())
    }
}

/// Returns the place inside a tree that a link at the path `link` names by
/// its `target`, read by its parts alone; nothing where the target is not
/// relative, or climbs out of the tree, or names the tree's top.
pub(super) fn reached(link: &[u8], target: &[u8]) -> Option<Vec<u8>> {
    if target.first() == Some(&b'/') {
        return None;
    }
    let mut parts: Vec<&[u8]> = link.split(|byte| *byte == b'/').collect();
    parts.pop();
    for part in target.split(|byte| *byte == b'/') {
        match part {
            b"" | b"." => {}
            b".." => {
                parts.pop()?;
            }
            name => parts.push(name),
        }
    }
    (!parts.is_empty()).then(|| parts.join(&b'/'))
}

/// The bytes of `pkg/old_name.py` in the base: twelve lines.
const OLD_NAME: &str = "import os\nimport sys\n\n\ndef first():\n    return os.sep\n\n\ndef second():\n    return sys.path\n\nLAST = 1\n";

/// The bytes of `pkg/new_name.py` in the head: the same twelve lines, the
/// last one changed.
const NEW_NAME: &str = "import os\nimport sys\n\n\ndef first():\n    return os.sep\n\n\ndef second():\n    return sys.path\n\nLAST = 2\n";
