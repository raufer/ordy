// SPDX-License-Identifier: MIT OR Apache-2.0
//! A codebase read with its tree's cache: the same codebase as with none, cold, warm, after an edit and whatever a cache gives, and a warm one read without a file's bytes.

use facts::{ContentId, Extractor, Facts};
use ports::{
    Cache, Caches, GraphKey, Kept, MemoryCaches, MemoryTree, Place, Stamp, Stored, Tree, TreePath,
};

use super::threads::{Refusing, drawn_tree, threads};
use super::{NO_CACHE, blank};
use crate::build::{Threads, read};

/// Returns the place at which the tests' trees stand.
fn here() -> Place {
    Place {
        repository: "/repository".into(),
        tree: "/repository".into(),
    }
}

/// A codebase read with its cache, cold or warm, is the one read with none, and a warm one reads no file's bytes but its project's file's.
///
/// Scenario: trees of 0, 1, 7, 64 and 300 files, two of each size drawn from seeds of their own and standing at one place, are read with no cache; then on four threads with the cache of their place in fresh caches in memory, which is written; then, warm, through a tree that keeps which bytes were asked, with the cache of the same place.
///
/// Expected behavior:
/// - the cold read is the codebase read with no cache;
/// - the cold run writes its cache where the tree holds a file of the codebase, and writes nothing where it holds none;
/// - the warm read is that codebase too, and asks the bytes of no file but the project's file, which the reader of projects' files reads.
#[test]
fn a_codebase_read_with_its_cache_cold_or_warm_is_the_one_read_with_none() {
    for count in [0, 1, 7, 64, 300] {
        for seed in 0..2 {
            let (tree, parser, projects) = drawn_tree(seed, count);
            let tree = tree.standing_at(here());
            let alone = read(&tree, &parser, &projects, Threads::ONE, NO_CACHE).unwrap();
            let caches = MemoryCaches::new();
            let cold = caches.at(&here(), blank().header.extractor).unwrap();

            let first = read(&tree, &parser, &projects, threads(4), Some(&cold)).unwrap();
            let stored = cold.write();
            let asking = Refusing::of(tree, &[]);
            let warm = caches.at(&here(), blank().header.extractor).unwrap();
            let second = read(&asking, &parser, &projects, threads(4), Some(&warm)).unwrap();

            assert_eq!(first, alone, "{count} files, seed {seed}: cold");
            let expected = if count == 0 {
                Stored::Unchanged
            } else {
                Stored::Written
            };
            assert_eq!(stored, expected, "{count} files, seed {seed}: written");
            assert_eq!(second, alone, "{count} files, seed {seed}: warm");
            assert_eq!(
                asking.asked().0,
                ["pkg1/pyproject.toml"],
                "{count} files, seed {seed}: no bytes asked but the project's file's"
            );
        }
    }
}

/// A codebase read warm after an edit is the one read with no cache.
///
/// Scenario: a tree of 64 files drawn from a seed, standing at one place, is read with the cache of its place, which is written; then each of its files is given bytes of its own, `x = 1` and its path, with what the parser reads in them, and the tree is read with no cache and with the cache of the same place.
///
/// Expected behavior:
/// - the warm read of the edited tree is the codebase read of it with no cache;
/// - it differs from the codebase read before the edit.
#[test]
fn a_codebase_read_warm_after_an_edit_is_the_one_read_with_none() {
    let (tree, parser, projects) = drawn_tree(7, 64);
    let tree = tree.standing_at(here());
    let caches = MemoryCaches::new();
    let cold = caches.at(&here(), blank().header.extractor).unwrap();
    let before = read(&tree, &parser, &projects, threads(4), Some(&cold)).unwrap();
    let _ = cold.write();
    let mut edited = tree.clone();
    for entry in tree
        .entries()
        .unwrap()
        .iter()
        .filter(|entry| entry.path.as_bytes().ends_with(b".py"))
    {
        if tree.bytes(&entry.path).is_ok() {
            edited = edited
                .with_file(entry.path.clone(), format!("x = 1  # {}\n", entry.path))
                .unwrap();
        }
    }

    let alone = read(&edited, &parser, &projects, Threads::ONE, NO_CACHE).unwrap();
    let warm = caches.at(&here(), blank().header.extractor).unwrap();
    let after = read(&edited, &parser, &projects, threads(4), Some(&warm)).unwrap();

    assert_eq!(after, alone, "the warm read of the edited tree");
    assert_ne!(after, before, "it differs from the read before the edit");
}

/// Names what a cache that lies gives, whatever it is asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Gives {
    /// Bytes that are no facts, for every stamp.
    NoFactsByStamp,
    /// Facts of another extractor, for every stamp.
    AnotherExtractorByStamp,
    /// Bytes that are no facts, for every content id.
    NoFactsByContent,
    /// Facts of the extractor, of another content id, for every content id.
    AnotherContentByContent,
}

/// A cache that lies as it is named, and is never written.
#[derive(Debug)]
struct Lying {
    /// What it gives.
    gives: Gives,
    /// The bytes that it gives.
    bytes: Vec<u8>,
}

/// Returns the bytes of facts that say nothing, of `extractor` and of the content `content`.
fn facts_of(extractor: Extractor, content: &[u8]) -> Vec<u8> {
    let mut facts: Facts = blank();
    facts.header.extractor = extractor;
    facts.header.content = ContentId::of(content);
    facts.encode().unwrap_or_default()
}

impl Caches for Lying {
    type Cache = Self;

    fn at(&self, _: &Place, _: Extractor) -> Option<Self> {
        Some(Self {
            gives: self.gives,
            bytes: self.bytes.clone(),
        })
    }

    fn begun(&self) -> i128 {
        0
    }

    fn graph(&self, _: &Place, _: &GraphKey) -> Option<Vec<u8>> {
        None
    }

    fn keep_graph(&self, _: &Place, _: &GraphKey, _: &[u8]) -> Stored {
        Stored::NotWritten("it is never written".to_owned())
    }
}

impl Cache for Lying {
    fn by_stamp(&self, _: &TreePath, _: &Stamp) -> Option<&[u8]> {
        matches!(
            self.gives,
            Gives::NoFactsByStamp | Gives::AnotherExtractorByStamp
        )
        .then_some(self.bytes.as_slice())
    }

    fn by_content(&self, _: &ContentId) -> Option<&[u8]> {
        matches!(
            self.gives,
            Gives::NoFactsByContent | Gives::AnotherContentByContent
        )
        .then_some(self.bytes.as_slice())
    }

    fn keep(&self, _: &TreePath, _: Option<Stamp>, _: ContentId, _: Kept) {}

    fn write(self) -> Stored {
        Stored::NotWritten("it is never written".to_owned())
    }
}

/// A codebase read with a cache that gives what is not the parser's is the one read with none.
///
/// Scenario: a tree of 64 files drawn from a seed, standing at one place, is read with no cache; then with the cache of a cache that gives bytes that are no facts for every stamp; facts of another extractor for every stamp; bytes that are no facts for every content id; and facts of the parser's extractor of another file's bytes for every content id; each of which says that it was not written.
///
/// Expected behavior:
/// - with each cache that lies, the codebase is the one read with none;
/// - each says that it was not written.
#[test]
fn a_codebase_read_with_a_cache_that_gives_what_is_not_the_parser_s_is_the_one_read_with_none() {
    let (tree, parser, projects) = drawn_tree(3, 64);
    let tree: MemoryTree = tree.standing_at(here());
    let extractor = blank().header.extractor;
    let alone = read(&tree, &parser, &projects, Threads::ONE, NO_CACHE).unwrap();
    let lies = [
        (Gives::NoFactsByStamp, b"no facts".to_vec()),
        (
            Gives::AnotherExtractorByStamp,
            facts_of(Extractor::new(extractor.number() + 1), b"x"),
        ),
        (Gives::NoFactsByContent, b"no facts".to_vec()),
        (
            Gives::AnotherContentByContent,
            facts_of(extractor, b"another file's bytes"),
        ),
    ];

    for (gives, bytes) in lies {
        let cache = Lying { gives, bytes }.at(&here(), extractor).unwrap();
        let read = read(&tree, &parser, &projects, threads(4), Some(&cache)).unwrap();

        assert_eq!(read, alone, "{gives:?}");
        assert!(
            matches!(cache.write(), Stored::NotWritten(_)),
            "{gives:?}: not written"
        );
    }
}
