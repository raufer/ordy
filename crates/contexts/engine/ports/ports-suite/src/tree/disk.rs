// SPDX-License-Identifier: MIT OR Apache-2.0
//! What prepares a folder and a repository on disk for a test, and asks
//! git, the oracle, what it lists there.
//!
//! The `git` program is run with an environment of its own: no variable of
//! the caller but `PATH`, a home that the test made, so that the only
//! global configuration is what the test put there, no system
//! configuration, a fixed identity and fixed dates. A repository made here
//! states its identity itself, and switches hooks and signing off. Only
//! tests run it: no adapter starts a program.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::prepared::{Placed, Prepared};

/// The reason that each function here gives for a panic.
const WHY: &str = "what prepares a test fails as an assertion does";

/// Holds a folder made for one test and, beside it, the home of the user
/// that the test stands for; both are removed when the value is dropped.
#[derive(Debug)]
pub struct Folder {
    /// Where the folder stands.
    path: PathBuf,
    /// Where the user's home stands: the folder's name, and `.home`.
    home: PathBuf,
}

impl Folder {
    /// Returns a folder named `name` under `parent`, with a home beside
    /// it, both made empty: what a run left behind is removed first.
    ///
    /// # Panics
    ///
    /// Where a folder cannot be removed or made.
    #[expect(
        clippy::expect_used,
        reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
    )]
    #[must_use]
    pub fn fresh(parent: &Path, name: &str) -> Self {
        let made = Self {
            path: parent.join(name),
            home: parent.join(format!("{name}.home")),
        };
        for folder in [&made.path, &made.home] {
            if folder.exists() {
                std::fs::remove_dir_all(folder).expect(WHY);
            }
            std::fs::create_dir_all(folder).expect(WHY);
        }
        made
    }

    /// Returns where the folder stands.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Returns where the home of the test's user stands, which holds
    /// nothing until the test writes to it.
    #[must_use]
    pub fn home(&self) -> &Path {
        &self.home
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        // A folder that cannot be removed is left for the next run, which
        // removes it before it makes its own.
        let _ = std::fs::remove_dir_all(&self.path);
        let _ = std::fs::remove_dir_all(&self.home);
    }
}

/// Returns the path on disk that `bytes`, a path of a tree, name under
/// `folder`.
///
/// # Panics
///
/// Where the bytes are not UTF-8 on a system whose names are text.
#[must_use]
pub fn on_disk(folder: &Path, bytes: &[u8]) -> PathBuf {
    folder.join(named(bytes))
}

/// Returns the name on disk that `bytes` spell, which on Unix are a name
/// whatever they are.
#[cfg(unix)]
fn named(bytes: &[u8]) -> PathBuf {
    use std::os::unix::ffi::OsStrExt as _;
    PathBuf::from(OsStr::from_bytes(bytes))
}

/// Returns the name on disk that `bytes` spell, which are text.
#[cfg(not(unix))]
#[expect(
    clippy::expect_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn named(bytes: &[u8]) -> PathBuf {
    PathBuf::from(std::str::from_utf8(bytes).expect(WHY))
}

/// Makes `folder` hold exactly what `prepared` says, beside a `.git` that
/// stands in it: everything else is removed first, then each file, each
/// link and each nested tree is made, as [`add`] makes them.
///
/// # Panics
///
/// Where the folder cannot be read or written, and as [`add`].
#[expect(
    clippy::expect_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
pub fn write(home: &Path, prepared: &Prepared, folder: &Path) {
    for entry in std::fs::read_dir(folder).expect(WHY) {
        let entry = entry.expect(WHY);
        if entry.file_name() == ".git" {
            continue;
        }
        if entry.file_type().expect(WHY).is_dir() {
            std::fs::remove_dir_all(entry.path()).expect(WHY);
        } else {
            std::fs::remove_file(entry.path()).expect(WHY);
        }
    }
    add(home, prepared, folder);
}

/// Makes each file, each link and each nested tree of `prepared` under
/// `folder`, beside whatever stands there. A nested tree is a repository
/// of its own, made as the user whose home is `home`, with one file,
/// `inside.py`, recorded in it.
///
/// # Panics
///
/// Where the folder cannot be written, as [`git`], and for a link on a
/// system that this function makes no link on.
#[expect(
    clippy::expect_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
pub fn add(home: &Path, prepared: &Prepared, folder: &Path) {
    for (bytes, placed) in prepared.placed() {
        let place = on_disk(folder, bytes);
        if let Some(parent) = place.parent() {
            std::fs::create_dir_all(parent).expect(WHY);
        }
        match placed {
            Placed::File(content) => std::fs::write(&place, content).expect(WHY),
            Placed::Link(target) => link(&named(target), &place),
            Placed::Nested => {
                std::fs::create_dir_all(&place).expect(WHY);
                repository(home, &place);
                std::fs::write(place.join("inside.py"), "inside = 'the nested tree'\n").expect(WHY);
                let _ = commit(home, &place, "the nested tree");
            }
        }
    }
}

/// Makes a symbolic link at `place` to `target`.
#[cfg(unix)]
#[expect(
    clippy::expect_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn link(target: &Path, place: &Path) {
    std::os::unix::fs::symlink(target, place).expect(WHY);
}

/// Makes no link: the tests that prepare one run on Unix alone.
#[cfg(not(unix))]
#[expect(
    clippy::panic,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn link(_target: &Path, place: &Path) {
    panic!("no link is made at {} on this system", place.display());
}

/// Runs `git` with `words` in `folder`, as the user whose home is `home`
/// and in an environment of its own, and returns what it wrote to standard
/// output.
///
/// # Panics
///
/// Where `git` cannot be started or exits with a failure, with what it
/// wrote to standard error.
#[expect(
    clippy::expect_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
#[must_use]
pub fn git<W: AsRef<OsStr>>(home: &Path, folder: &Path, words: &[W]) -> Vec<u8> {
    let mut command = Command::new("git");
    command.current_dir(folder).args(words).env_clear();
    if let Some(path) = std::env::var_os("PATH") {
        command.env("PATH", path);
    }
    let ran = command
        .env("HOME", home)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_AUTHOR_NAME", "A Test")
        .env("GIT_AUTHOR_EMAIL", "test@example.invalid")
        .env("GIT_AUTHOR_DATE", "2026-01-01T00:00:00Z")
        .env("GIT_COMMITTER_NAME", "A Test")
        .env("GIT_COMMITTER_EMAIL", "test@example.invalid")
        .env("GIT_COMMITTER_DATE", "2026-01-01T00:00:00Z")
        .output()
        .expect(WHY);
    let words: Vec<&OsStr> = words.iter().map(AsRef::as_ref).collect();
    assert!(
        ran.status.success(),
        "git {words:?} failed: {}",
        String::from_utf8_lossy(&ran.stderr)
    );
    ran.stdout
}

/// The settings that each repository made here states itself: its
/// identity, no signing, no hook, no change of a line end, and clones
/// from a folder allowed.
const SETTINGS: &str = "[user]\n\tname = A Test\n\temail = test@example.invalid\n[commit]\n\tgpgsign = false\n[tag]\n\tgpgsign = false\n[core]\n\thooksPath = .git/no-hooks\n\tautocrlf = false\n[protocol \"file\"]\n\tallow = always\n";

/// Makes `folder` a repository on the branch `main`, which states its own
/// identity, runs no hook, signs nothing and changes no line end: the
/// settings are written after what git itself wrote to the repository's
/// own configuration.
///
/// # Panics
///
/// As [`git`], and where the repository's configuration cannot be written.
#[expect(
    clippy::expect_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
pub fn repository(home: &Path, folder: &Path) {
    let _ = git(
        home,
        folder,
        &["init", "--quiet", "--initial-branch", "main"],
    );
    let own = folder.join(".git").join("config");
    let stated = std::fs::read_to_string(&own).expect(WHY);
    std::fs::write(own, stated + SETTINGS).expect(WHY);
}

/// Records everything that stands in `folder` as one revision of its
/// repository, and returns the id that git gives it.
///
/// # Panics
///
/// As [`git`].
#[must_use]
pub fn commit(home: &Path, folder: &Path, message: &str) -> String {
    let _ = git(home, folder, &["add", "--all"]);
    recorded(home, folder, message)
}

/// Records what the index of `folder` holds as one revision of its
/// repository, and returns the id that git gives it.
///
/// # Panics
///
/// As [`git`].
#[must_use]
pub fn recorded(home: &Path, folder: &Path, message: &str) -> String {
    let _ = git(
        home,
        folder,
        &[
            "commit",
            "--quiet",
            "--allow-empty",
            "--no-verify",
            "--message",
            message,
        ],
    );
    let id = git(home, folder, &["rev-parse", "HEAD"]);
    String::from_utf8_lossy(&id).trim().to_owned()
}

/// Returns the paths that git itself lists in the working tree of
/// `folder`, in their order: the paths of its index together with the
/// untracked paths that its excludes do not ignore, the user's own exclude
/// file among them, less the tracked files that stand on disk no longer.
/// A nested repository that git lists as a folder, with a `/` at its end,
/// is given without it.
///
/// # Panics
///
/// As [`git`].
#[must_use]
pub fn listed_by_git(home: &Path, folder: &Path) -> Vec<Vec<u8>> {
    let split = |out: Vec<u8>| -> Vec<Vec<u8>> {
        out.split(|byte| *byte == 0)
            .filter(|path| !path.is_empty())
            .map(|path| path.strip_suffix(b"/").unwrap_or(path).to_vec())
            .collect()
    };
    let gone = split(git(home, folder, &["ls-files", "-z", "--deleted"]));
    let mut listed = split(git(
        home,
        folder,
        &[
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ],
    ));
    listed.retain(|path| !gone.contains(path));
    listed.sort();
    listed.dedup();
    listed
}

/// Returns a repository named `name` under `parent`, with a home beside
/// it, in which what `prepared` says is recorded as one revision: its
/// working tree is a clean checkout of it.
///
/// # Panics
///
/// As [`Folder::fresh`], [`write()`] and [`git`].
#[must_use]
pub fn checkout(parent: &Path, name: &str, prepared: &Prepared) -> Folder {
    let folder = Folder::fresh(parent, name);
    repository(folder.home(), folder.path());
    write(folder.home(), prepared, folder.path());
    let _ = commit(folder.home(), folder.path(), "what was prepared");
    folder
}
