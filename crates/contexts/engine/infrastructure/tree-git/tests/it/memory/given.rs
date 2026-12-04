// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the tests of a tree's memory make and compare: the tree that they
//! change, the memory that it keeps, and what a tree given it lists beside
//! a tree given none and git.

use ports::{Entry, Tree, TreeError};
use ports_suite::tree::{Folder, Prepared};

use crate::git::listed_by_git;
use crate::room::working;

/// When the run that keeps a memory began, and when the next began: far
/// past every time that a test's folders hold, so that each stamp kept is
/// settled.
pub(super) const LATER: i128 = i128::MAX / 4;

/// Returns the tree that these tests change: a project whose `.gitignore`
/// ignores `*.log`, a package `pkg` with two files, a link to one of them
/// and a folder `sub` with a file, and a folder `docs`.
pub(super) fn shape() -> Prepared {
    Prepared::new()
        .file(".gitignore", "*.log\n")
        .file("pkg/__init__.py", "\n")
        .file("pkg/a.py", "import pkg.sub.b\n")
        .file("pkg/sub/b.py", "b = 1\n")
        .link("pkg/l", "a.py")
        .file("docs/guide.md", "# guide\n")
}

/// Returns the memory that a tree of `folder` keeps once listed, by a run
/// that began at `begun`: none where it lists nothing or keeps none.
pub(super) fn kept(folder: &Folder, begun: i128) -> Option<Vec<u8>> {
    let tree = working(folder).ok()?;
    tree.entries().ok()?;
    tree.memory(begun)
}

/// Holds what a tree of a folder gave, given a memory, beside a tree given
/// none: each listing, and the memory that the first kept.
pub(super) struct Listings {
    /// What the tree given the memory listed.
    pub(super) recalled: Result<Vec<Entry>, TreeError>,
    /// The memory that it kept: none where it read no folder anew.
    pub(super) memory: Option<Vec<u8>>,
    /// What a tree given no memory listed.
    pub(super) fresh: Result<Vec<Entry>, TreeError>,
}

/// Returns what a tree of `folder` lists given `memory` at `begun`, and
/// what a tree given none lists.
///
/// # Errors
///
/// Where the repository gives no working tree.
pub(super) fn listings(folder: &Folder, memory: &[u8], begun: i128) -> Result<Listings, TreeError> {
    let tree = working(folder)?;
    tree.recall(memory, begun);
    let recalled = tree.entries();
    let memory = tree.memory(begun);
    let fresh = working(folder)?.entries();
    Ok(Listings {
        recalled,
        memory,
        fresh,
    })
}

/// Returns the paths of `entries`.
pub(super) fn paths(entries: &[Entry]) -> Vec<Vec<u8>> {
    entries
        .iter()
        .map(|entry| entry.path.as_bytes().to_vec())
        .collect()
}

/// Holds what a tree given a memory gave beside a tree given none and git.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Outcome {
    /// Whether it listed what a tree given none lists.
    pub(super) as_fresh: bool,
    /// Whether a tree given none listed the paths that git lists: not so
    /// where a tree given none departs from git's listing, as it does of a
    /// tracked file renamed in another case, made a folder, or beneath a
    /// folder made a link.
    pub(super) as_git: bool,
    /// Whether it kept a memory anew.
    pub(super) kept: bool,
}

/// Returns what the tree of `folder`, given `memory` at `begun` after a
/// change, lists beside a tree given none and git, and whether it kept a
/// memory anew.
///
/// # Errors
///
/// Where the repository gives no working tree.
pub(super) fn outcome(folder: &Folder, memory: &[u8], begun: i128) -> Result<Outcome, TreeError> {
    let listed = listings(folder, memory, begun)?;
    let by_git = listed_by_git(folder.home(), folder.path());
    Ok(Outcome {
        as_fresh: listed.recalled.is_ok() && listed.recalled == listed.fresh,
        as_git: listed
            .fresh
            .as_ref()
            .is_ok_and(|entries| paths(entries) == by_git),
        kept: listed.memory.is_some(),
    })
}

/// Returns what the tree of `folder` lists at the run after the one given
/// `memory` at `begun`, given the memory that that run kept, beside a tree
/// given none and git; nothing where that run kept none.
///
/// # Errors
///
/// Where the repository gives no working tree.
pub(super) fn next(
    folder: &Folder,
    memory: &[u8],
    begun: i128,
) -> Result<Option<Outcome>, TreeError> {
    let Some(again) = listings(folder, memory, begun)?.memory else {
        return Ok(None);
    };
    outcome(folder, &again, begun).map(Some)
}

/// Returns `memory` with the name `a.py` of the folder that lists it made
/// `q.py`, a name that no folder holds, and its bytes sealed anew, as only
/// one who writes the memory can: a tree that takes the folder from it
/// lists `q.py`, and one that reads the folder does not.
pub(super) fn forged(memory: &[u8]) -> Option<Vec<u8>> {
    let (major, body) = (memory.get(..4)?, memory.get(12..)?);
    let mut body = body.to_vec();
    let named = b"\x04\x00\x00\x00\x00\x00\x00\x00a.py";
    let at = body.windows(named.len()).position(|run| run == named)?;
    *body.get_mut(at + 8)? = b'q';
    let mut forged = major.to_vec();
    forged.extend(facts::seal(&[major, &body]));
    forged.extend(body);
    Some(forged)
}

/// Returns whether a tree of `folder` given `memory` at `begun` lists
/// `pkg/q.py`: whether it took the folder `pkg` from a memory that
/// [`forged`] made.
///
/// # Errors
///
/// Where the repository gives no working tree, or it is not listed.
pub(super) fn took(folder: &Folder, memory: &[u8], begun: i128) -> Result<bool, TreeError> {
    let tree = working(folder)?;
    tree.recall(memory, begun);
    let listed = paths(&tree.entries()?);
    Ok(listed.contains(&b"pkg/q.py".to_vec()))
}
