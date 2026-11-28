// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the tests of a repository's own folders prepare: a repository
//! whose index decides what it lists, a file moved out of the repository
//! with a link in its place, and how a working tree is refused.

use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use ordy_tree_git::Repository;
use ports::TreeError;
use ports_suite::tree::{Folder, Prepared};

use crate::git::{add, checkout, git};
use crate::room::room;

/// What opens the refusal of an index.
pub(super) const INDEX: &str = "The repository's index";

/// Why a file whose way leaves the repository's own folder refuses.
pub(super) const LEAVES: &str =
    "the way to it leaves the repository's own folder, and no file reached so is read";

/// Returns a repository named `name` whose index decides what it lists:
/// `.gitignore`, which names `*.log`, and `a.py` are recorded; `kept.log`
/// is tracked though the rule names it; and `new.py` and `noise.log` are
/// untracked. With its index it lists `.gitignore`, `a.py`, `kept.log`
/// and `new.py`, and with an index that tracks nothing all of those but
/// `kept.log`.
pub(crate) fn tracking(name: &str) -> Folder {
    let recorded = Prepared::new()
        .file(".gitignore", "*.log\n")
        .file("a.py", "a = 1\n");
    let folder = checkout(room(), name, &recorded);
    let unrecorded = Prepared::new()
        .file("kept.log", "kept\n")
        .file("new.py", "new = 1\n")
        .file("noise.log", "noise\n");
    add(folder.home(), &unrecorded, folder.path());
    let _ = git(
        folder.home(),
        folder.path(),
        &["add", "--force", "kept.log"],
    );
    folder
}

/// Moves the file at `file` to the folder `apart` of `home`, outside the
/// repository, under the name `named`, and returns where it then stands.
pub(super) fn moved_out(home: &Path, file: &Path, named: &str) -> std::io::Result<PathBuf> {
    let apart = home.join("apart");
    std::fs::create_dir_all(&apart)?;
    let stands = apart.join(named);
    std::fs::rename(file, &stands)?;
    Ok(stands)
}

/// Moves the file at `file` out of the repository, as [`moved_out`], and
/// puts in its place a link to it, written by its whole path.
pub(super) fn led_out(home: &Path, file: &Path, named: &str) -> std::io::Result<()> {
    symlink(moved_out(home, file, named)?, file)
}

/// Returns the refusal of the working tree at `top`, where it is refused
/// as unreadable when it is made: what opens the refusal, and why.
pub(super) fn refusal_at(top: &Path) -> Option<(String, String)> {
    match Repository::open(top).and_then(|repository| repository.working_tree()) {
        Err(TreeError::Unreadable { what, why }) => Some((what, why)),
        Ok(_) | Err(_) => None,
    }
}

/// Returns the refusal of a working tree that opens with `what`, for
/// `why`, as [`refusal_at`] gives one.
pub(super) fn refused(what: &str, why: &str) -> (String, String) {
    (what.to_owned(), why.to_owned())
}
