// SPDX-License-Identifier: MIT OR Apache-2.0
//! A codebase read with its tree's cache: the same codebase as with none, cold, warm, after an edit and whatever a cache gives, and a warm one read without a file's bytes; and the same answer whatever graph a cache gives.

use facts::{ContentId, Extractor, Facts};
use ports::{
    Cache, Caches, GraphKey, Kept, MemoryCaches, MemoryFolders, MemoryParser, MemoryProjects,
    MemoryTree, Place, Projects, Stamp, Stored, Tree, TreePath,
};

use super::threads::{Refusing, drawn_tree, threads};
use super::{NO_CACHE, blank};
use crate::build::{Threads, context, read};
use crate::engine::{Asked, Building, Engine, Outside};
use crate::profile::Profile;
use crate::question::{Members, Question, Unasked};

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

/// A cache that lies as it is named, and is never written; and that gives the graph that it holds for every place and key.
#[derive(Debug)]
struct Lying {
    /// What it gives.
    gives: Gives,
    /// The bytes that it gives.
    bytes: Vec<u8>,
    /// The bytes that it gives as a tree's graph, for every place and key.
    graph: Option<Vec<u8>>,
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
            graph: self.graph.clone(),
        })
    }

    fn begun(&self) -> i128 {
        0
    }

    fn graph(&self, _: &Place, _: &GraphKey) -> Option<Vec<u8>> {
        self.graph.clone()
    }

    fn keep_graph(&self, _: &Place, _: &GraphKey, _: &[u8]) -> Stored {
        Stored::NotWritten("it is never written".to_owned())
    }

    fn folders(&self, _: &Place, _: Extractor) -> Option<Vec<u8>> {
        None
    }

    fn keep_folders(&self, _: &Place, _: Extractor, _: &[u8]) -> Stored {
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
        let lying = Lying {
            gives,
            bytes,
            graph: None,
        };
        let cache = lying.at(&here(), extractor).unwrap();
        let read = read(&tree, &parser, &projects, threads(4), Some(&cache)).unwrap();

        assert_eq!(read, alone, "{gives:?}");
        assert!(
            matches!(cache.write(), Stored::NotWritten(_)),
            "{gives:?}: not written"
        );
    }
}

/// What an engine answers of a tree: the profile, and the reach of its first file.
type Answers = (
    Result<Profile, crate::engine::Unanswered>,
    Result<Members, Unasked>,
);

/// Returns what the engine over `tree`, `parser`, `projects` and `caches` answers: the profile of the tree at `/repository`, and the reach of `asked`.
fn answered(
    tree: &MemoryTree,
    parser: &MemoryParser,
    projects: &MemoryProjects,
    caches: impl Caches + Send + Sync,
    asked: &str,
) -> Answers {
    let building = Building::new(Outside {
        trees: MemoryFolders::new().with("/repository", tree.clone()),
        parser: parser.clone(),
        projects: projects.clone(),
        caches,
        threads: threads(4),
    });
    let at = Asked::at("/repository");
    let question = Question {
        asked: asked.to_owned(),
        ..Question::default()
    };
    (building.profile(&at), building.reach(&at, &question))
}

/// The answer is the same whatever graph a cache gives: bytes that are no record, the graph that another tree kept, this tree's graph with its snapshot damaged, or one kept under other roots.
///
/// Scenario: a tree of 64 files drawn from a seed, standing at one place, is answered, its profile and the reach of its first file of the codebase, with caches that hold nothing. Then caches in memory are primed by a run of the tree with a file `added.py` more, and the record kept is taken; again by a run of the tree under the root `.`; and again by a run of the tree itself, whose record's last byte, one of its snapshot's, is changed. The tree is answered with a cache that gives no facts and, for every place and key, each of: bytes that are no record; the record of the tree with the file more; the record kept under other roots; and the damaged record.
///
/// Expected behavior:
/// - each record was kept;
/// - with each lying cache, the answer is the one given with caches that hold nothing, and that answer is a profile and a reach.
#[test]
fn the_answer_is_the_same_whatever_graph_a_cache_gives() {
    let (tree, parser, projects) = drawn_tree(3, 64);
    let tree = tree.standing_at(here());
    let entries = tree.entries().unwrap();
    let first = entries
        .iter()
        .find(|entry| entry.path.as_bytes().ends_with(b".py"))
        .unwrap()
        .path
        .to_string();
    let extractor = blank().header.extractor;
    let none = answered(&tree, &parser, &projects, MemoryCaches::new(), &first);
    let kept = |tree: &MemoryTree, roots: &[String]| -> Option<Vec<u8>> {
        let caches = MemoryCaches::new();
        let building = Building::new(Outside {
            trees: MemoryFolders::new().with("/repository", tree.clone()),
            parser: parser.clone(),
            projects: projects.clone(),
            caches: caches.clone(),
            threads: Threads::ONE,
        });
        let _ = building.profile(&Asked::at("/repository").with_roots(roots.to_vec()));
        caches.graph(&here(), &context(extractor, projects.reader(), roots))
    };
    let added = tree
        .clone()
        .with_file(TreePath::new("added.py").unwrap(), "x = 1\n")
        .unwrap();
    let roots = [".".to_owned()];
    let another_tree = kept(&added, &[]);
    let other_roots = kept(&tree, &roots);
    let damaged = kept(&tree, &[]).map(|mut bytes| {
        if let Some(last) = bytes.last_mut() {
            *last ^= 1;
        }
        bytes
    });
    let lies = [
        ("no record", Some(b"no record".to_vec())),
        ("another tree", another_tree),
        ("other roots", other_roots),
        ("damaged", damaged),
    ];

    assert!(none.0.is_ok() && none.1.is_ok());
    for (lie, graph) in lies {
        assert!(graph.is_some(), "{lie}: kept");
        let lying = Lying {
            gives: Gives::NoFactsByContent,
            bytes: b"no facts".to_vec(),
            graph,
        };

        assert_eq!(
            answered(&tree, &parser, &projects, lying, &first),
            none,
            "{lie}"
        );
    }
}
