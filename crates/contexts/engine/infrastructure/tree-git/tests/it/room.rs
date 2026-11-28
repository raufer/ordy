// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where the tests make their folders, how they make a repository that
//! holds files, in its own folder or with that folder apart, and open
//! or ask one, how they make a folder that cannot be read, and the
//! bounds that the tests build up to: the system's two, and the most
//! that one file of rules holds.

use std::ffi::OsStr;
use std::fs::Permissions;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;

use ordy_tree_git::{GitTree, Repository};
use ports::TreeError;
use ports_suite::tree::{Folder, Prepared};

use crate::git::{add, git, repository};

/// How long a path the system reads, in bytes, its end among them: 1,024
/// on a Mac, and 4,096 elsewhere.
pub(crate) const LIMIT: usize = if cfg!(target_os = "macos") {
    1024
} else {
    4096
};

/// How many links the system follows on one path: 32 on a Mac, and 40
/// elsewhere.
pub(crate) const FOLLOWED: usize = if cfg!(target_os = "macos") { 32 } else { 40 };

/// How many bytes one file of rules holds at most: 4 MiB.
pub(crate) const MOST: usize = 4_194_304;

/// Returns cargo's folder for the files of this crate's tests, which
/// stands under the build's own folder.
pub(crate) fn room() -> &'static Path {
    Path::new(env!("CARGO_TARGET_TMPDIR"))
}

/// Returns a repository named `name`, with a home beside it, that holds
/// `files`, none recorded, and whose own files ignore nothing.
pub(crate) fn holding(name: &str, files: &Prepared) -> Folder {
    let folder = Folder::fresh(room(), name);
    repository(folder.home(), folder.path());
    add(folder.home(), files, folder.path());
    folder
}

/// Returns a repository named `name`, with a home beside it, that holds
/// `main.py`, not recorded.
pub(crate) fn of_one_file(name: &str) -> Folder {
    holding(name, &Prepared::new().file("main.py", "main = 1\n"))
}

/// Returns a repository named `name` whose own folder stands apart from
/// its working tree, in the folder `own` of its home, and which holds
/// `files`, none recorded.
pub(crate) fn apart(name: &str, files: &Prepared) -> Folder {
    let folder = Folder::fresh(room(), name);
    let own = folder.home().join("own");
    let made = ["init", "--quiet", "--separate-git-dir"].map(OsStr::new);
    let words = [&made[..], &[own.as_os_str()]].concat();
    let _ = git(folder.home(), folder.path(), &words);
    add(folder.home(), files, folder.path());
    folder
}

/// Returns how the folder `folder` is answered where it is asked as a
/// repository: as it is, or how it is refused.
pub(crate) fn asked(folder: &Path) -> Result<(), TreeError> {
    Repository::open(folder).map(|_| ())
}

/// Returns the repository at `folder`, opened.
pub(crate) fn opened(folder: &Folder) -> Result<Repository, TreeError> {
    Repository::open(folder.path())
}

/// Returns the working tree of the repository at `folder`.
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
