// SPDX-License-Identifier: MIT OR Apache-2.0
//! The content ids that a kept table gives without reading a file, what is read for the others, and where the reading for the key ends: at the first file whose bytes are not its row's.

use std::collections::{BTreeSet, HashSet};
use std::num::NonZeroUsize;
use std::sync::Mutex;
use std::thread::{self, ThreadId};

use facts::ContentId;
use ports::{Entry, MemoryTree, Revision, SETTLED, Stamp, Token, Tree, TreeError, TreePath};

use super::super::key::{Found, asking, contents};
use super::super::record::{Record, Row};
use super::{at, record};
use crate::build::threads::Threads;

/// Holds a tree in memory, keeping the thread that each file's bytes were read on.
#[derive(Debug)]
struct OnThreads {
    /// The tree.
    tree: MemoryTree,
    /// The threads that files' bytes were read on.
    on: Mutex<HashSet<ThreadId>>,
}

impl Tree for OnThreads {
    fn revision(&self) -> Revision {
        self.tree.revision()
    }

    fn entries(&self) -> Result<Vec<Entry>, TreeError> {
        self.tree.entries()
    }

    fn tokens(&self, paths: &[TreePath]) -> Result<Vec<Token>, TreeError> {
        self.tree.tokens(paths)
    }

    fn bytes(&self, path: &TreePath) -> Result<Vec<u8>, TreeError> {
        self.on.lock().unwrap().insert(thread::current().id());
        self.tree.bytes(path)
    }

    fn stamp(&self, path: &TreePath) -> Option<Stamp> {
        self.tree.stamp(path)
    }
}

/// What content ids were found, and each file read for them, by its path, with whether it kept its bytes.
type Given = (Option<Vec<[u8; 32]>>, Vec<(String, bool)>);

/// The files of the tree that the content ids are asked of, each holding its own name as its bytes.
const NAMES: [&str; 6] = ["a.py", "b.py", "c.py", "d.py", "e.py", "pyproject.toml"];

/// When the content ids are asked: 3 s after the stamps' time.
const NOW: i128 = SETTLED + 1_000_000_000;

/// Returns the content id of the bytes `name`.
fn own(name: &str) -> [u8; 32] {
    *ContentId::of(name.as_bytes()).bytes()
}

/// Returns the tree of `NAMES`, each holding its name as its bytes.
fn named() -> MemoryTree {
    let mut tree = MemoryTree::new(Revision::Working);
    for name in NAMES {
        tree = tree.with_file(at(name), name.as_bytes()).unwrap();
    }
    tree
}

/// Returns a record of `tree` kept by a run that began at `begun`: `a.py` and `b.py` with the stamp that the tree gives them and a content id that no bytes give; `c.py` with a stamp of another size and the content id of its own bytes; `d.py` with no stamp and a content id that no bytes give; `pyproject.toml` with a stamp of another size and the content id of its bytes; and no row of `e.py`.
fn kept_at(tree: &MemoryTree, begun: i128) -> Record {
    let row = |name: &str, content: [u8; 32], stamp: Option<Stamp>| Row {
        path: name.as_bytes().to_vec(),
        content,
        stamp,
    };
    let other = |name: &str| {
        let mut other = tree.stamp(&at(name)).unwrap();
        other.size += 1;
        Some(other)
    };
    Record {
        begun,
        table: vec![
            row("a.py", [7; 32], tree.stamp(&at("a.py"))),
            row("b.py", [7; 32], tree.stamp(&at("b.py"))),
            row("c.py", own("c.py"), other("c.py")),
            row("d.py", [7; 32], None),
            row(
                "pyproject.toml",
                own("pyproject.toml"),
                other("pyproject.toml"),
            ),
        ],
        ..record()
    }
}

/// Returns what `found` found: its content ids, and each file read, with whether it kept its bytes, each read file's content id held to be that of its bytes.
fn given(found: &Found<'_>) -> Given {
    let contents = found.contents.as_ref();
    let read = found.read.iter().map(|(path, hashed)| {
        assert_eq!(hashed.content.bytes(), &own(&path.to_string()));
        (path.to_string(), hashed.bytes.is_some())
    });
    (
        contents.map(|found| found.iter().map(|(_, content)| *content).collect()),
        read.collect(),
    )
}

/// What the record `kept_at` kept at `SETTLED` gives on `named`, read on one thread: no content ids, for `d.py`'s bytes are not its row's, and two files read, `c.py`, whose bytes are its row's and are not kept, and `d.py`, which keeps them; `e.py` and `pyproject.toml` are left to the build.
fn differs_expected() -> Given {
    (
        None,
        vec![("c.py".to_owned(), false), ("d.py".to_owned(), true)],
    )
}

/// Returns a record of `tree` kept by a run that began at `begun` whose every row holds the content id of its file's bytes: `a.py` and `b.py` with the stamp that the tree gives them; `c.py` and `pyproject.toml` with a stamp of another size; and `d.py` and `e.py` with no stamp.
fn same_at(tree: &MemoryTree, begun: i128) -> Record {
    let row = |name: &str, stamp: Option<Stamp>| Row {
        path: name.as_bytes().to_vec(),
        content: own(name),
        stamp,
    };
    let other = |name: &str| {
        let mut other = tree.stamp(&at(name)).unwrap();
        other.size += 1;
        Some(other)
    };
    Record {
        begun,
        table: vec![
            row("a.py", tree.stamp(&at("a.py"))),
            row("b.py", tree.stamp(&at("b.py"))),
            row("c.py", other("c.py")),
            row("d.py", None),
            row("e.py", None),
            row("pyproject.toml", other("pyproject.toml")),
        ],
        ..record()
    }
}

/// What the record `same_at` kept at `SETTLED` gives on `named`: each file's own content id, and four files read, `c.py`, `d.py`, `e.py` and `pyproject.toml`, of which only the project's file keeps its bytes.
fn same_expected() -> Given {
    let read = [
        ("c.py", false),
        ("d.py", false),
        ("e.py", false),
        ("pyproject.toml", true),
    ];
    (
        Some(NAMES.iter().map(|name| own(name)).collect()),
        read.iter()
            .map(|(name, bytes)| ((*name).to_owned(), *bytes))
            .collect(),
    )
}

/// A row whose stamp is the tree's, settled, gives its content id without the file's bytes; any other path is read once, and keeps its bytes only where a run that links anew needs them; and the first file whose bytes are not its row's ends the reading, the key being settled to differ.
///
/// Scenario: the tree `named` holds `a.py`, `b.py`, `c.py`, `d.py`, `e.py` and `pyproject.toml`, each with bytes of its own, `pyproject.toml` a project's file. Their content ids are asked as of `NOW`, 3 s after the stamps' time, on one thread: with the record `same_at`, whose every row holds its file's content id, kept at 2 s; with the record `kept_at`, whose rows of `a.py`, `b.py` and `d.py` hold a content id that no bytes give and which holds no row of `e.py`, kept at 2 s, and kept at 1 s, within `SETTLED` of the stamps; then `f.py`, which the tree does not hold, is asked.
///
/// Expected behavior:
/// - with `same_at`, each file gives its own content id, `a.py` and `b.py` unread; four files are read, and only `pyproject.toml`, a project's file, keeps its bytes;
/// - with `kept_at` kept at 2 s, no content ids: `c.py` is read and keeps no bytes, `d.py` is read and keeps them, its bytes not its row's, and `e.py` and `pyproject.toml` are not read;
/// - with `kept_at` kept at 1 s, no content ids, and `a.py` alone read, keeping its bytes;
/// - a path whose bytes cannot be read gives no content ids, and nothing read.
#[test]
fn a_row_whose_stamp_is_the_tree_s_and_settled_gives_its_content_without_the_bytes() {
    let tree = named();
    let paths: Vec<TreePath> = NAMES.iter().map(|name| at(name)).collect();
    let needed: Vec<&TreePath> = paths.iter().collect();
    let (project, missing) = (at("pyproject.toml"), at("f.py"));
    let projects: BTreeSet<&TreePath> = [&project].into_iter().collect();
    let one = Threads::ONE;

    let same = contents(
        &tree,
        &same_at(&tree, SETTLED),
        &needed,
        &projects,
        NOW,
        one,
    );
    let differs = contents(
        &tree,
        &kept_at(&tree, SETTLED),
        &needed,
        &projects,
        NOW,
        one,
    );
    let unsettled = contents(&tree, &kept_at(&tree, 1), &needed, &projects, NOW, one);
    let unread = contents(
        &tree,
        &kept_at(&tree, SETTLED),
        &[&missing],
        &projects,
        NOW,
        one,
    );

    assert_eq!(given(&same), same_expected());
    assert_eq!(given(&differs), differs_expected());
    assert_eq!(given(&unsettled), (None, vec![("a.py".to_owned(), true)]));
    assert_eq!(given(&unread), (None, Vec::new()));
}

/// The files read for a kept graph's key on four threads are read on the threads asked of the system, and give what one thread gives.
///
/// Scenario: the content ids of the tree `named` are asked as of `NOW`, with the record `same_at` kept at 2 s, whose every row holds its file's content id, so that no file ends the reading, on four threads, through a seam that keeps the thread that each file's bytes are read on.
///
/// Expected behavior:
/// - what is found is what one thread finds: each file's own content id, and four files read, of which only `pyproject.toml` keeps its bytes;
/// - the files are read on threads asked of the system, and none on the thread that asked.
#[test]
fn the_files_read_for_the_key_on_four_threads_are_read_on_the_threads_asked() {
    let tree = named();
    let paths: Vec<TreePath> = NAMES.iter().map(|name| at(name)).collect();
    let needed: Vec<&TreePath> = paths.iter().collect();
    let project = at("pyproject.toml");
    let projects: BTreeSet<&TreePath> = [&project].into_iter().collect();
    let seam = OnThreads {
        tree: tree.clone(),
        on: Mutex::default(),
    };
    let four = Threads::new(NonZeroUsize::new(4).unwrap());

    let found = contents(
        &seam,
        &same_at(&tree, SETTLED),
        &needed,
        &projects,
        NOW,
        four,
    );

    assert_eq!(given(&found), same_expected());
    let on = seam.on.into_inner().unwrap();
    assert!(!on.is_empty() && !on.contains(&thread::current().id()));
}

/// A file that the record holds no row for ends the reading for the key, as one whose bytes differ from its row does.
///
/// Scenario: the tree `named` holds `a.py`, `b.py`, `c.py`, `d.py`, `e.py` and `pyproject.toml`; the record `same_at`, kept at 2 s, holds every row but that of `e.py`, each with its file's content id; the content ids are asked as of `NOW`, on one thread.
///
/// Expected behavior:
/// - no content ids: `e.py` has no row;
/// - `c.py` and `d.py` are read and keep no bytes, `e.py` is read and keeps them, and `pyproject.toml` is not read.
#[test]
fn a_file_with_no_row_ends_the_reading_for_the_key() {
    let tree = named();
    let paths: Vec<TreePath> = NAMES.iter().map(|name| at(name)).collect();
    let needed: Vec<&TreePath> = paths.iter().collect();
    let project = at("pyproject.toml");
    let projects: BTreeSet<&TreePath> = [&project].into_iter().collect();
    let mut record = same_at(&tree, SETTLED);
    record.table.retain(|row| row.path != b"e.py");

    let found = contents(&tree, &record, &needed, &projects, NOW, Threads::ONE);

    assert_eq!(
        given(&found),
        (
            None,
            vec![
                ("c.py".to_owned(), false),
                ("d.py".to_owned(), false),
                ("e.py".to_owned(), true),
            ]
        )
    );
}

/// The stamps of the files that linking reads are asked on two of a run's threads at most.
///
/// Scenario: the threads that the stamps are asked on are asked of runs that read on one, two, four and sixty-four threads.
///
/// Expected behavior:
/// - a run of one thread asks them on one, and a run of two on two;
/// - a run of four, or of sixty-four, asks them on two.
#[test]
fn the_stamps_for_the_key_are_asked_on_two_threads_at_most() {
    let on = |count: usize| asking(Threads::new(NonZeroUsize::new(count).unwrap())).get();

    assert_eq!((on(1), on(2)), (1, 2));
    assert_eq!((on(4), on(64)), (2, 2));
}
