// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the tests of a repository's own folders prepare: a repository
//! whose index decides what it lists, a file moved out of the repository
//! with a link in its place, and how a working tree is refused.

use std::ffi::OsStr;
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

/// What opens the refusal of the shared index of a split index.
pub(super) const SHARED: &str = "The shared index that the repository's index names";

/// Why a file that the library's reader fails on refuses.
pub(super) const UNREAD: &str = "the git library does not read it";

/// Why a file that holds no index refuses.
pub(super) const NO_INDEX: &str = "what it holds is no index in git's form";

/// How the refusal of a working tree that a file states elsewhere ends.
pub(super) const ELSEWHERE: &str = "states a working tree elsewhere, and a repository is read at the top of its working tree alone";

/// What a configuration states for git to keep a split index.
pub(super) const SPLIT: &str = "[core]\n\tsplitIndex = true\n";

/// Has git split the index of the working tree at `top`, whose
/// repository states [`SPLIT`], and returns where the one shared index
/// that git wrote stands in `own`, that working tree's own folder; and
/// nothing where the folder holds another number of them.
pub(super) fn split(home: &Path, top: &Path, own: &Path) -> Option<PathBuf> {
    let _ = git(home, top, &["update-index", "--split-index"]);
    let mut shared = std::fs::read_dir(own)
        .ok()?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .is_some_and(|name| name.to_string_lossy().starts_with("sharedindex."))
        });
    let one = shared.next()?;
    shared.next().is_none().then_some(one)
}

/// Adds a working tree to the repository `of`, in the folder `linked` of
/// its home, outside its main working tree, with what the repository
/// recorded checked out, and returns the tree's top and its own folder,
/// which stands in the repository's.
pub(super) fn linked(of: &Folder) -> (PathBuf, PathBuf) {
    let tree = of.home().join("linked");
    let adding = ["worktree", "add", "--quiet", "--detach"].map(OsStr::new);
    let words = [&adding[..], &[tree.as_os_str()]].concat();
    let _ = git(of.home(), of.path(), &words);
    (tree, of.path().join(".git/worktrees/linked"))
}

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
