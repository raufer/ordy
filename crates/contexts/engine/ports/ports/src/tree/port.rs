// SPDX-License-Identifier: MIT OR Apache-2.0
//! The two traits of a tree: [`Tree`], a tree of files at a revision, and
//! [`Revisions`], which gives the tree at a revision that a caller names.

use super::changes::Changes;
use super::entry::{Entry, Token};
use super::error::TreeError;
use super::path::TreePath;
use super::revision::Revision;

/// Is a tree of files at a revision: what stands in it, each file's token
/// and bytes, and what changed in it since another tree.
///
/// An adapter follows no link and enters no nested tree, so nothing that it
/// answers comes from outside the tree. A caller that asks for paths alone
/// pays for no token: [`Tree::entries`] reads no file's bytes.
pub trait Tree {
    /// Returns which revision the tree is.
    fn revision(&self) -> Revision;

    /// Returns every entry of the tree, in the order of their paths, each
    /// path once.
    ///
    /// # Errors
    ///
    /// [`TreeError::Unreadable`], when what holds the tree cannot be read,
    /// and [`TreeError::Outside`], when it holds a name that would leave
    /// the tree.
    fn entries(&self) -> Result<Vec<Entry>, TreeError>;

    /// Returns the token of the file at each of `paths`, in their order.
    ///
    /// The paths are asked together, so that an adapter may read them as it
    /// reads fastest, and may answer for a file that it knows to be as it
    /// was without reading it.
    ///
    /// # Errors
    ///
    /// [`TreeError::NoSuchFile`] and [`TreeError::NotAFile`], for the first
    /// path that is no file of the tree; [`TreeError::Unreadable`], when a
    /// file cannot be read.
    fn tokens(&self, paths: &[TreePath]) -> Result<Vec<Token>, TreeError>;

    /// Returns the bytes of the file at `path`.
    ///
    /// # Errors
    ///
    /// [`TreeError::NoSuchFile`], when the tree holds nothing there, or a
    /// folder; [`TreeError::NotAFile`], for a link or a nested tree;
    /// [`TreeError::Unreadable`], when it cannot be read.
    fn bytes(&self, path: &TreePath) -> Result<Vec<u8>, TreeError>;

    /// Returns what changed from `base` to this tree: what was added,
    /// removed, changed and moved.
    ///
    /// A move is the adapter's best knowledge, and each says how it is
    /// known ([`Carried`](super::changes::Carried)): the same bytes at
    /// another path, or other bytes that the adapter takes for the same
    /// file's, which is a guess. [`Changes::with_no_move`] gives the same
    /// changes with no such knowledge in them. Unless an adapter knows
    /// better, the answer is the plain comparison of the two trees, entry
    /// by entry and token by token ([`Changes::between`]).
    ///
    /// # Errors
    ///
    /// As [`Tree::entries`] and [`Tree::tokens`], of either tree.
    fn changed_since(&self, base: &Self) -> Result<Changes, TreeError>
    where
        Self: Sized,
    {
        Changes::between(base, self)
    }
}

/// Gives the tree at a revision that a caller names.
pub trait Revisions {
    /// The tree that these revisions are given as.
    type Tree: Tree;

    /// Returns the tree at the revision that `name` names, in whatever form
    /// the history behind this value names its revisions.
    ///
    /// # Errors
    ///
    /// [`TreeError::NoSuchRevision`], when no revision of that name is
    /// there; [`TreeError::Shallow`], when none is there and the clone is
    /// shallow, so that it may stand before the cut;
    /// [`TreeError::Unreadable`], when the history cannot be read.
    fn tree(&self, name: &str) -> Result<Self::Tree, TreeError>;
}
