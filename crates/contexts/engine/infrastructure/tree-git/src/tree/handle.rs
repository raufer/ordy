// SPDX-License-Identifier: MIT OR Apache-2.0
//! The type of a repository's tree.

use std::cell::{RefCell, RefMut};
use std::path::PathBuf;

use ports::{Entry, Revision, Token, Tree, TreeError, TreePath};

use super::disk::Disk;
use super::failure::unreadable;
use super::working;

/// Is the working tree of a repository, read from its index and the disk.
///
/// A tree is one reading of the disk's names: which names a folder lists
/// is remembered from the tree's first look at that folder, so that a
/// caller that lists the tree and then reads its files one by one lists
/// no folder twice. The index, what stands at a path and a file's bytes
/// are read when they are asked for. A name that reached a folder after
/// the tree looked there is found by the next tree, which
/// [`Repository::working_tree`](super::Repository::working_tree) gives.
///
/// A file's token is the id that git gives its bytes as they stand on
/// disk, with no filter applied, which costs one read of the file. Such a
/// token is as strong as git's own ids of its objects, and decides only
/// whether a file changed: what is known of a file is kept under the
/// content id of its bytes. What changed since another working tree is
/// the plain comparison of the two.
pub struct GitTree {
    /// The library's handle of the repository.
    repository: gix::Repository,
    /// What the tree remembers of the disk's folders.
    disk: RefCell<Disk>,
}

impl GitTree {
    /// Returns the working tree of `repository`, which stands in the
    /// folder `top`.
    pub(super) const fn working(repository: gix::Repository, top: PathBuf) -> Self {
        Self {
            repository,
            disk: RefCell::new(Disk::under(top)),
        }
    }

    /// Returns the tree's memory of the disk, for one request.
    fn disk(&self) -> Result<RefMut<'_, Disk>, TreeError> {
        self.disk
            .try_borrow_mut()
            .map_err(|error| unreadable("The working tree", &error))
    }
}

impl Tree for GitTree {
    fn revision(&self) -> Revision {
        Revision::Working
    }

    fn entries(&self) -> Result<Vec<Entry>, TreeError> {
        working::entries(&self.repository, &mut *self.disk()?)
    }

    fn tokens(&self, paths: &[TreePath]) -> Result<Vec<Token>, TreeError> {
        working::tokens(&self.repository, &mut *self.disk()?, paths)
    }

    fn bytes(&self, path: &TreePath) -> Result<Vec<u8>, TreeError> {
        working::bytes(&self.repository, &mut *self.disk()?, path)
    }
}
