// SPDX-License-Identifier: MIT OR Apache-2.0
//! Two trees recorded as two revisions of one repository, and the moves that `git` itself finds between them, with its defaults, no copy and no empty file.

use std::fmt::Write;

use ordy_tree_git::{FixedTree, GitTree};
use ports::{Carried, Changes, Revisions, Tree};
use ports_suite::tree::{Folder, Prepared};

use crate::git::{add, checkout, commit, git};
use crate::room::{opened, room, working};

/// Returns `count` lines, from the line numbered `from`, each of ten bytes:
/// `tag`, five letters, then the line's number.
pub(super) fn lines(tag: &str, from: usize, count: usize) -> String {
    let mut lines = String::new();
    for at in from..from + count {
        let _ = writeln!(lines, "{tag}{at:04}");
    }
    lines
}

/// A repository whose last revision holds the head and the one before it
/// the base, its working tree a clean checkout of the head.
pub(super) struct Recorded {
    /// The repository's folder.
    pub(super) folder: Folder,
    /// The tree at the base's revision.
    pub(super) base: FixedTree,
    /// The tree at the head's revision.
    pub(super) head: FixedTree,
    /// The working tree.
    pub(super) working: GitTree,
}

/// Returns a repository named `name` that records `base`, then `head` in
/// its place.
///
/// # Panics
///
/// Where a tree cannot be written or recorded, or opened again.
#[expect(
    clippy::unwrap_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
pub(super) fn recorded(name: &str, base: &Prepared, head: &Prepared) -> Recorded {
    let folder = checkout(room(), name, base);
    for entry in std::fs::read_dir(folder.path()).unwrap() {
        let path = entry.unwrap().path();
        if path.file_name().is_some_and(|name| name == ".git") {
            continue;
        }
        if path.is_dir() {
            std::fs::remove_dir_all(&path).unwrap();
        } else {
            std::fs::remove_file(&path).unwrap();
        }
    }
    add(folder.home(), head, folder.path());
    let _ = commit(folder.home(), folder.path(), "the head");
    let repository = opened(&folder).unwrap();
    let (base, head) = (
        repository.tree("HEAD~1").unwrap(),
        repository.tree("HEAD").unwrap(),
    );
    let working = working(&folder).unwrap();
    Recorded {
        folder,
        base,
        head,
        working,
    }
}

/// Returns each move of a file that `git` finds from the base's revision
/// to the head's in `recorded`, from a path to a path, with whether it
/// carried its bytes whole: what `git diff` names a rename, at its default
/// similarity and rename limit, with no copy and no empty file, less its
/// moves of a link or a nested tree, which never move here. A move is whole
/// where its two blobs are the same, git's own test, and not where git
/// scores it a hundred, as it scores a file whose lines are only reordered.
///
/// # Panics
///
/// Where `git` gives a rename with fewer than two paths.
#[expect(
    clippy::unwrap_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
pub(super) fn moves_by_git(recorded: &Recorded) -> Vec<(String, String, bool)> {
    let out = git(
        recorded.folder.home(),
        recorded.folder.path(),
        &[
            "diff",
            "--raw",
            "--no-abbrev",
            "-z",
            "--find-renames",
            "--no-rename-empty",
            "-l1000",
            "HEAD~1",
            "HEAD",
        ],
    );
    let words: Vec<String> = out
        .split(|byte| *byte == 0)
        .map(|word| String::from_utf8_lossy(word).into_owned())
        .collect();
    let mut moves = Vec::new();
    let mut rest = words.iter();
    while let Some(header) = rest.next() {
        let parts: Vec<&str> = header.trim_start_matches(':').split(' ').collect();
        let Some(status) = parts.get(4) else {
            continue;
        };
        let file = |mode: Option<&&str>| mode.is_some_and(|mode| mode.starts_with("100"));
        if status.starts_with('R') {
            let (from, to) = (rest.next().unwrap(), rest.next().unwrap());
            if file(parts.first()) && file(parts.get(1)) {
                let whole = parts.get(2).is_some_and(|blob| parts.get(3) == Some(blob));
                moves.push((from.clone(), to.clone(), whole));
            }
        } else {
            let _ = rest.next();
        }
    }
    moves.sort();
    moves
}

/// Returns each move of `changes`, from a path to a path, with whether it
/// carried its bytes whole.
pub(super) fn moves_of(changes: &Changes) -> Vec<(String, String, bool)> {
    changes
        .moved
        .iter()
        .map(|moved| {
            (
                moved.from.to_string(),
                moved.to.to_string(),
                moved.carried == Carried::Whole,
            )
        })
        .collect()
}

/// Asserts that, in `recorded`, the head's revision and the working tree
/// each tell the moves `expected` since the base's revision, and that
/// `git` finds the same. It checks that:
///
/// - the head's revision tells exactly the moves `expected`;
/// - the working tree tells the same changes as the head's revision;
/// - each, asked for its moves alone, gives the same moves;
/// - `git` finds exactly the moves `expected`.
///
/// # Panics
///
/// Where one of these fails.
#[expect(
    clippy::unwrap_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
pub(super) fn assert_moves(recorded: &Recorded, expected: &[(&str, &str, bool)]) {
    let expected: Vec<(String, String, bool)> = expected
        .iter()
        .map(|(from, to, whole)| ((*from).to_owned(), (*to).to_owned(), *whole))
        .collect();
    let by_revision = recorded.head.changed_since(&recorded.base).unwrap();
    let by_working = recorded.working.changed_since(&recorded.base).unwrap();
    assert_eq!(moves_of(&by_revision), expected, "the head's revision");
    assert_eq!(by_working, by_revision, "the working tree");
    let alone = (
        recorded.head.moved_since(&recorded.base).unwrap(),
        recorded.working.moved_since(&recorded.base).unwrap(),
    );
    assert_eq!(
        alone.0, by_revision.moved,
        "the head's revision, its moves alone"
    );
    assert_eq!(
        alone.1, by_revision.moved,
        "the working tree, its moves alone"
    );
    assert_eq!(moves_by_git(recorded), expected, "git");
}
