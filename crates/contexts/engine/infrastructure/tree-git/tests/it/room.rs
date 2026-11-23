// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where the tests make their folders, how they open a repository, and
//! how they make a folder that cannot be read.

use std::fs::Permissions;
use std::os::unix::fs::PermissionsExt as _;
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

/// Holds a folder at a mode that refuses its owner, such as `000`, at
/// which no user but the system's own lists or enters it, and gives it a
/// mode of its owner back when the value is dropped, so that the folder
/// can be removed whatever the test came to.
pub(crate) struct Locked<'folder>(&'folder Path);

impl<'folder> Locked<'folder> {
    /// Returns `folder`, set to the mode `mode`.
    pub(crate) fn at(folder: &'folder Path, mode: u32) -> std::io::Result<Self> {
        std::fs::set_permissions(folder, Permissions::from_mode(mode))?;
        Ok(Self(folder))
    }
}

impl Drop for Locked<'_> {
    fn drop(&mut self) {
        // A mode that cannot be given back leaves the folder for the next
        // run to fail on, by name.
        let _ = std::fs::set_permissions(self.0, Permissions::from_mode(0o755));
    }
}
