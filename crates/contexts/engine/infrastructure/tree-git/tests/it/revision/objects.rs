// SPDX-License-Identifier: MIT OR Apache-2.0
//! The objects that `git` itself would not write, written as given, and
//! the revisions that record them.

use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};

/// The reason that each function here gives for a panic.
const WHY: &str = "what prepares a test fails as an assertion does";

/// Writes `bytes` into the repository at `folder` as an object of the
/// kind `kind`, as given, with no check of what it holds, and returns
/// its id in hexadecimal.
///
/// # Panics
///
/// Where `git` cannot be started, cannot be fed, or exits with a failure.
#[expect(
    clippy::expect_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
pub(crate) fn written(home: &Path, folder: &Path, kind: &str, bytes: &[u8]) -> String {
    let mut command = Command::new("git");
    command.current_dir(folder).env_clear();
    if let Some(path) = std::env::var_os("PATH") {
        command.env("PATH", path);
    }
    let words = ["hash-object", "-t", kind, "--literally", "-w", "--stdin"];
    let mut started = command
        .args(words)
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
        .write_all(bytes)
        .expect(WHY);
    let ran = started.wait_with_output().expect(WHY);
    assert!(ran.status.success(), "git {words:?} failed");
    String::from_utf8_lossy(&ran.stdout).trim().to_owned()
}

/// Returns the bytes of a tree object whose entries are `entries`, each
/// a mode as git writes it, a name and the object's id in hexadecimal,
/// in the order given.
///
/// # Panics
///
/// Where an id is not hexadecimal.
#[expect(
    clippy::expect_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
pub(crate) fn tree_of(entries: &[(&str, &[u8], &str)]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for (mode, name, id) in entries {
        bytes.extend(mode.as_bytes());
        bytes.push(b' ');
        bytes.extend(*name);
        bytes.push(0);
        let digits = id.as_bytes();
        for pair in digits.chunks(2) {
            let pair = std::str::from_utf8(pair).expect(WHY);
            bytes.push(u8::from_str_radix(pair, 16).expect(WHY));
        }
    }
    bytes
}

/// Records the tree object `tree` as a revision of the repository at
/// `folder`, with no parent, and returns its id in hexadecimal.
///
/// # Panics
///
/// As [`crate::git::git`].
pub(crate) fn recorded(home: &Path, folder: &Path, tree: &str) -> String {
    let id = crate::git::git(home, folder, &["commit-tree", tree, "-m", "made by hand"]);
    String::from_utf8_lossy(&id).trim().to_owned()
}
