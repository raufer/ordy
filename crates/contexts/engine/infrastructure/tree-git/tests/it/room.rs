// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where the tests make their folders, and how they open a repository.

use std::path::Path;

use ordy_tree_git::{GitTree, Repository, User};
use ports::TreeError;
use ports_suite::tree::Folder;

/// Returns cargo's folder for the files of this crate's tests, which
/// stands under the build's own folder.
pub(crate) fn room() -> &'static Path {
    Path::new(env!("CARGO_TARGET_TMPDIR"))
}

/// Returns the repository at `folder`, opened as the user whose home
/// stands beside it: the user that the tests run `git` as.
pub(crate) fn opened(folder: &Folder) -> Result<Repository, TreeError> {
    Repository::open(folder.path(), &User::at(folder.home()))
}

/// Returns the working tree of the repository at `folder`, read as the
/// user whose home stands beside it.
pub(crate) fn working(folder: &Folder) -> Result<GitTree, TreeError> {
    opened(folder)?.working_tree()
}
