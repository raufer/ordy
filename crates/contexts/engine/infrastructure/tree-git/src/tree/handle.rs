// SPDX-License-Identifier: MIT OR Apache-2.0
//! The type of a repository's tree.

use std::cell::{RefCell, RefMut};
use std::path::{Path, PathBuf};

use ports::{Entry, Revision, Token, Tree, TreeError, TreePath};

use super::disk::{Disk, Links};
use super::failure::unreadable;
use super::fold::Fold;
use super::index;
use super::rules::{self, Excludes};
use super::working;

/// Is the working tree of a repository, read from its index and the disk.
///
/// A tree is one reading. The index is read when the tree is made, from
/// the place that `index.rs` judges, with
/// the exclude rules that stand outside the working tree's folders, and
/// which names a folder lists is remembered from the tree's first look at
/// that folder, with whether it was then a nested repository, so that a
/// caller that lists the tree and then reads its files one by one lists
/// no folder twice. Every path that the tree lists
/// or reads is found through those names: a path that the tree lists is
/// one that it reads, and a name that reached a folder after the tree
/// looked there is no path of it, in a second listing as in a read. The
/// next tree, which
/// [`Repository::working_tree`](super::Repository::working_tree) gives,
/// finds it. A folder's own exclude rules are read at each listing from
/// the file that the folder listed as its `.gitignore` when the tree
/// first looked: rules written to a folder after that are the next
/// tree's. What stands at a name is looked at when it is asked for, and
/// so are the folders above it and a file's bytes: a file that changed
/// since the tree was made is read as it stands, one that is gone is
/// listed no longer, and a folder that became a link is passed no longer.
///
/// So two working trees of one repository give the same bytes for a path,
/// whenever each was made: a file that was edited between the two is told
/// as changed by neither, and they differ only by a name that reached or
/// left a folder after the first had looked there. What changed in a
/// folder since an earlier run is told by the tokens that the run
/// recorded, and not by a comparison of two working trees; the working
/// trees of two repositories are compared as any two trees are.
///
/// A file's token is the id that git gives its bytes as they stand on
/// disk, with no filter applied, which costs one read of the file. Such a
/// token is as strong as git's own ids of its objects, and decides only
/// whether a file changed: what is known of a file is kept under the
/// content id of its bytes.
pub struct GitTree {
    /// The library's handle of the repository.
    repository: gix::Repository,
    /// The repository's index, as it stood when the tree was made.
    index: gix::index::File,
    /// The exclude rules that stand outside the working tree's folders,
    /// as they stood when the tree was made.
    rules: gix::ignore::Search,
    /// Which spellings of a name the repository holds to be one.
    fold: Fold,
    /// What the tree remembers of the disk's folders.
    disk: RefCell<Disk>,
}

impl GitTree {
    /// Returns the working tree of `repository`, which stands in the
    /// folder `top`, folds names as `fold` says, and ignores what the file
    /// `stated` names, a path from the top, where the way to it stays
    /// under the top, beside what its own files name, and in which a
    /// link stands as `links` says.
    pub(super) fn working(
        repository: gix::Repository,
        top: PathBuf,
        fold: Fold,
        stated: Option<&Path>,
        links: Links,
    ) -> Result<Self, TreeError> {
        let index = index::judged(&repository)?;
        let rules = rules::outside(&repository, &top, stated)?;
        let disk = RefCell::new(Disk::under(top, fold, &index, links));
        Ok(Self {
            repository,
            index,
            rules,
            fold,
            disk,
        })
    }

    /// Returns the tree's memory of the disk, for one request.
    fn disk(&self) -> Result<RefMut<'_, Disk>, TreeError> {
        let mut disk = self
            .disk
            .try_borrow_mut()
            .map_err(|error| unreadable("The working tree", &error))?;
        disk.afresh();
        Ok(disk)
    }
}

impl Tree for GitTree {
    fn revision(&self) -> Revision {
        Revision::Working
    }

    fn entries(&self) -> Result<Vec<Entry>, TreeError> {
        let left_off = |file: &[u8]| rules::left_off(&self.repository, &self.index, file);
        let mut rules = Excludes::over(&left_off, &self.rules, self.fold);
        working::entries(&self.index, &mut rules, &mut *self.disk()?)
    }

    fn tokens(&self, paths: &[TreePath]) -> Result<Vec<Token>, TreeError> {
        working::tokens(&self.repository, &mut *self.disk()?, paths)
    }

    fn bytes(&self, path: &TreePath) -> Result<Vec<u8>, TreeError> {
        working::bytes(&mut *self.disk()?, path)
    }
}
