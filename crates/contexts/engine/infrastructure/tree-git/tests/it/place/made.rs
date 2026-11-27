// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the tests of a file's place prepare and ask: a repository with a
//! file of rules in it, a stated exclude file, what stands in place of
//! the repository's own `info/exclude`, how a working tree is refused,
//! and a repository whose own path passes the system's limit.

use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use ordy_tree_git::Repository;
use ports::TreeError;
use ports_suite::tree::{Folder, Prepared};

use crate::git::git;
use crate::room::{LIMIT, holding};

/// What opens the refusal of a stated exclude file.
pub(super) const STATED: &str = "The exclude file that the repository's own configuration states";

/// What opens the refusal of the repository's own `info/exclude`.
pub(super) const KEPT: &str = "The repository's own `info/exclude`";

/// Returns a repository named `name`, with a home beside it, that holds
/// `draft.bak`, `main.py` and `policy/hidden`, which names `*.bak`, none
/// recorded, and whose own files ignore nothing.
pub(super) fn drafted(name: &str) -> Folder {
    let files = Prepared::new()
        .file("draft.bak", "a draft\n")
        .file("main.py", "main = 1\n")
        .file("policy/hidden", "*.bak\n");
    holding(name, &files)
}

/// States `path` as the exclude file of the repository at `top`, in the
/// repository's own configuration.
pub(super) fn state(home: &Path, top: &Path, path: &str) {
    let _ = git(home, top, &["config", "--local", "core.excludesFile", path]);
}

/// Returns the refusal of the working tree at `top`, where it is refused
/// as unreadable when it is made: what opens the refusal, and why.
pub(super) fn refusal_at(top: &Path) -> Option<(String, String)> {
    match Repository::open(top).and_then(|repository| repository.working_tree()) {
        Err(TreeError::Unreadable { what, why }) => Some((what, why)),
        Ok(_) | Err(_) => None,
    }
}

/// Puts `stands` in place of the `info/exclude` of the repository at
/// `top`, whatever stands there, and returns its path.
pub(super) fn in_place_of_the_kept(top: &Path, stands: &dyn Fn(&Path)) -> PathBuf {
    let kept = top.join(".git/info/exclude");
    let _ = std::fs::remove_file(&kept);
    stands(&kept);
    kept
}

/// Moves the folder `top` to the end of a chain of folders under `room`,
/// each named with 250 letters and standing in the one before, until the
/// path that the system would resolve passes its limit; returns the short
/// path by which the folder is then reached, through a link `j` in each
/// folder of the chain, which leads to the next. The process's own folder
/// is not moved.
pub(super) fn past_the_limit(room: &Path, top: &Path) -> std::io::Result<PathBuf> {
    let letters = "b".repeat(250);
    let mut resolved = std::fs::canonicalize(room)?.as_os_str().len();
    let mut reached = room.to_path_buf();
    while resolved <= LIMIT {
        std::fs::create_dir(reached.join(&letters))?;
        symlink(&letters, reached.join("j"))?;
        reached.push("j");
        resolved += letters.len() + 1;
    }
    let moved = reached.join("r");
    std::fs::rename(top, &moved)?;
    Ok(moved)
}
