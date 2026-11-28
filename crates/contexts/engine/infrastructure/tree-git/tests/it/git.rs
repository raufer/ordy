// SPDX-License-Identifier: MIT OR Apache-2.0
//! The `git` program, the tests' oracle: what makes a repository, records
//! what stands in it, and says what git itself lists there.
//!
//! The program is run with an environment of its own: no variable of the
//! caller but `PATH`, a home that the test made, or the variables of a user
//! that the test names, so that the only global configuration is what the
//! test put there, no system configuration, a fixed identity and fixed
//! dates. A home in which the test wrote nothing is that of a user whose
//! own files ignore nothing: what git lists as that user is what the
//! repository's own rules leave, which is what the adapter lists where
//! the repository's configuration states no file outside the repository
//! and includes none. A repository made here states its identity itself,
//! and switches hooks and signing off. Only tests run it: the adapter
//! starts no program.

use std::ffi::OsStr;
use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Output, Stdio};

use ports_suite::tree::{Folder, Prepared};

/// The reason that each function here gives for a panic.
const WHY: &str = "what prepares a test fails as an assertion does";

/// Runs `git` with `words` in `folder`, as the user whose home is `home`
/// and in an environment of its own, and returns what it wrote to standard
/// output.
///
/// # Panics
///
/// Where `git` cannot be started or exits with a failure, with what it
/// wrote to standard error.
pub(crate) fn git<W: AsRef<OsStr>>(home: &Path, folder: &Path, words: &[W]) -> Vec<u8> {
    git_as(&[("HOME", home.as_os_str())], folder, words)
}

/// Runs `git` with `words` in `folder`, in an environment of its own that
/// holds `variables` and, of the user's, nothing else, and returns what it
/// wrote to standard output.
///
/// # Panics
///
/// As [`git`].
pub(crate) fn git_as<W: AsRef<OsStr>>(
    variables: &[(&str, &OsStr)],
    folder: &Path,
    words: &[W],
) -> Vec<u8> {
    let ran = ran(variables, folder, words);
    let words: Vec<&OsStr> = words.iter().map(AsRef::as_ref).collect();
    assert!(
        ran.status.success(),
        "git {words:?} failed: {}",
        String::from_utf8_lossy(&ran.stderr)
    );
    ran.stdout
}

/// Returns what `git` says as it stops, where it is asked, in `folder`
/// and as the user whose home is `home`, for the untracked paths that its
/// exclude rules leave; and nothing where it does not stop.
///
/// # Panics
///
/// As [`stopped_as`].
pub(crate) fn stopped_at_its_rules(home: &Path, folder: &Path) -> Option<String> {
    let words = ["ls-files", "--others", "--exclude-standard"];
    stopped_as(&[("HOME", home.as_os_str())], folder, &words)
}

/// Returns what `git` writes to standard error as it stops with a
/// failure, where it is run with `words` in `folder`, in an environment
/// of its own that holds `variables`; and nothing where it does not stop.
///
/// # Panics
///
/// Where `git` cannot be started.
pub(crate) fn stopped_as<W: AsRef<OsStr>>(
    variables: &[(&str, &OsStr)],
    folder: &Path,
    words: &[W],
) -> Option<String> {
    let ran = ran(variables, folder, words);
    (!ran.status.success()).then(|| String::from_utf8_lossy(&ran.stderr).into_owned())
}

/// Runs `git` with `words` in `folder`, in the environment that
/// [`git_as`] says, and returns how it ended and what it wrote.
///
/// # Panics
///
/// Where `git` cannot be started.
#[expect(
    clippy::expect_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn ran<W: AsRef<OsStr>>(variables: &[(&str, &OsStr)], folder: &Path, words: &[W]) -> Output {
    let mut command = Command::new("git");
    command.current_dir(folder).args(words).env_clear();
    if let Some(path) = std::env::var_os("PATH") {
        command.env("PATH", path);
    }
    command
        .envs(variables.iter().copied())
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_AUTHOR_NAME", "A Test")
        .env("GIT_AUTHOR_EMAIL", "test@example.invalid")
        .env("GIT_AUTHOR_DATE", "2026-01-01T00:00:00Z")
        .env("GIT_COMMITTER_NAME", "A Test")
        .env("GIT_COMMITTER_EMAIL", "test@example.invalid")
        .env("GIT_COMMITTER_DATE", "2026-01-01T00:00:00Z")
        .output()
        .expect(WHY)
}

/// Runs `git` with `words` in `folder`, as the user whose home is `home`,
/// with `fed` on its standard input, and returns what it wrote to
/// standard output.
///
/// # Panics
///
/// Where `git` cannot be started, cannot be fed, or exits with a failure.
#[expect(
    clippy::expect_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
pub(crate) fn git_fed(home: &Path, folder: &Path, words: &[&str], fed: &str) -> Vec<u8> {
    let mut command = Command::new("git");
    command.current_dir(folder).args(words).env_clear();
    if let Some(path) = std::env::var_os("PATH") {
        command.env("PATH", path);
    }
    let mut started = command
        .env("HOME", home)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect(WHY);
    started
        .stdin
        .take()
        .expect(WHY)
        .write_all(fed.as_bytes())
        .expect(WHY);
    let ran = started.wait_with_output().expect(WHY);
    assert!(ran.status.success(), "git {words:?} failed");
    ran.stdout
}

/// The settings that each repository made here states itself: its
/// identity, no signing, no hook, no change of a line end, and clones
/// from a folder allowed.
pub(crate) const SETTINGS: &str = "[user]\n\tname = A Test\n\temail = test@example.invalid\n[commit]\n\tgpgsign = false\n[tag]\n\tgpgsign = false\n[core]\n\thooksPath = .git/no-hooks\n\tautocrlf = false\n[protocol \"file\"]\n\tallow = always\n";

/// Makes `folder` a repository on the branch `main`, which states its own
/// identity, runs no hook, signs nothing and changes no line end.
///
/// # Panics
///
/// As [`git`], and where the repository's configuration cannot be written.
pub(crate) fn repository(home: &Path, folder: &Path) {
    let _ = git(
        home,
        folder,
        &["init", "--quiet", "--initial-branch", "main"],
    );
    states(folder, SETTINGS);
}

/// Writes `settings` after what the repository at `folder` states in its
/// own configuration, so that each is the repository's last word.
///
/// # Panics
///
/// Where the repository's configuration cannot be read or written.
#[expect(
    clippy::expect_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
pub(crate) fn states(folder: &Path, settings: &str) {
    let own = folder.join(".git").join("config");
    let stated = std::fs::read_to_string(&own).expect(WHY);
    std::fs::write(own, stated + settings).expect(WHY);
}

/// Records everything that stands in `folder` as one revision of its
/// repository, and returns the id that git gives it.
///
/// # Panics
///
/// As [`git`].
pub(crate) fn commit(home: &Path, folder: &Path, message: &str) -> String {
    let _ = git(home, folder, &["add", "--all"]);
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

/// Makes the folder `place` a repository of its own, as the user whose
/// home is `home`, with one file, `inside.py`, recorded in it: what makes
/// a nested tree of a prepared tree.
///
/// # Panics
///
/// As [`git`], and where the file cannot be written.
#[expect(
    clippy::expect_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
pub(crate) fn nested(home: &Path, place: &Path) {
    repository(home, place);
    std::fs::write(place.join("inside.py"), "inside = 'the nested tree'\n").expect(WHY);
    let _ = commit(home, place, "the nested tree");
}

/// Makes each file, each link and each nested tree of `prepared` under
/// `folder`, beside whatever stands there, a nested tree as [`nested`]
/// makes one.
///
/// # Panics
///
/// As the suite's `add`, and as [`nested`].
pub(crate) fn add(home: &Path, prepared: &Prepared, folder: &Path) {
    ports_suite::tree::add(prepared, folder, &|place| nested(home, place));
}

/// Returns the paths that git itself lists in the working tree of
/// `folder`, as the user whose home is `home`, as [`listed_by_git_as`]
/// gives them.
///
/// # Panics
///
/// As [`git`].
pub(crate) fn listed_by_git(home: &Path, folder: &Path) -> Vec<Vec<u8>> {
    listed_by_git_as(&[("HOME", home.as_os_str())], folder)
}

/// Returns the paths that git itself lists in the working tree of
/// `folder`, in their order, as the user that `variables` name: the paths
/// of its index together with the untracked paths that its excludes do not
/// ignore, those of that user's own exclude file among them, less the
/// tracked files that stand on disk no longer. A nested repository that
/// git lists as a folder, with a `/` at its end, is given without it.
///
/// # Panics
///
/// As [`git`].
pub(crate) fn listed_by_git_as(variables: &[(&str, &OsStr)], folder: &Path) -> Vec<Vec<u8>> {
    let split = |out: Vec<u8>| -> Vec<Vec<u8>> {
        out.split(|byte| *byte == 0)
            .filter(|path| !path.is_empty())
            .map(|path| path.strip_suffix(b"/").unwrap_or(path).to_vec())
            .collect()
    };
    let gone = split(git_as(variables, folder, &["ls-files", "-z", "--deleted"]));
    let mut listed = split(git_as(
        variables,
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
/// As the suite's `Folder::fresh` and `write`, and as [`git`].
pub(crate) fn checkout(parent: &Path, name: &str, prepared: &Prepared) -> Folder {
    let folder = Folder::fresh(parent, name);
    let home = folder.home();
    ports_suite::tree::write(prepared, folder.path(), &|place| nested(home, place));
    repository(home, folder.path());
    let _ = commit(home, folder.path(), "what was prepared");
    folder
}
