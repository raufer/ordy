// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a profile keeps for the next run: each file's facts, in the cache of the tree's place, for the parser's extractor.

use std::path::PathBuf;

use facts::{ContentId, Extractor};
use ports::{
    Cache, Caches, MemoryCaches, MemoryFolders, MemoryParser, MemoryProjects, MemoryTree, Place,
    Reading, Revision, StatedRoot, TreePath,
};

use super::importing;
use crate::build::Threads;
use crate::engine::{Asked, Building, Engine, Outside};

/// The two files of the tree, as their bytes.
const FILES: [(&str, &str); 2] = [
    ("src/app.py", "import os\n"),
    ("src/jobs.py", "import json\n"),
];

/// Returns the place `shop` stands at.
fn shop() -> Place {
    Place {
        repository: PathBuf::from("/shop/.git"),
        tree: PathBuf::from("/shop"),
    }
}

/// Returns a tree of a project that states the root `src` and the two files.
fn tree() -> MemoryTree {
    let mut tree = MemoryTree::new(Revision::Working)
        .with_file(TreePath::new("pyproject.toml").unwrap(), "[project]\n")
        .unwrap();
    for (path, bytes) in FILES {
        tree = tree.with_file(TreePath::new(path).unwrap(), bytes).unwrap();
    }
    tree
}

/// Returns, for each file, whether the cache of `place` for `extractor` in `caches` gives facts for its bytes.
fn kept(caches: &MemoryCaches, place: &Place, extractor: Extractor) -> Vec<bool> {
    let cache = caches.at(place, extractor).unwrap();
    FILES
        .iter()
        .map(|(_, bytes)| cache.by_content(&ContentId::of(bytes.as_bytes())).is_some())
        .collect()
}

/// The engine keeps what a profile read in the cache of the tree's place, for the parser's extractor.
///
/// Scenario: at `shop`, a tree that stands at a place holds a project that states the root `src` and two files under it; at `loose`, the same tree, standing nowhere. The engine, with caches in memory that hold nothing, is asked the profile of `loose`, and then of `shop`.
///
/// Expected behavior:
/// - the profile of each is the same;
/// - after the profile of `loose`, the cache of `shop`'s place gives facts for neither file;
/// - after the profile of `shop`, it gives facts for the bytes of each file, for the parser's extractor;
/// - the cache of that place for another extractor gives none.
#[test]
fn the_engine_keeps_each_file_read_in_the_cache_of_the_tree_s_place_for_the_parser_s_extractor() {
    let parser = MemoryParser::new(importing(&[]));
    let extractor = importing(&[]).header.extractor;
    let caches = MemoryCaches::new();
    let outside = Outside {
        trees: MemoryFolders::new()
            .with("shop", tree().standing_at(shop()))
            .with("loose", tree()),
        parser,
        projects: MemoryProjects::new().with(
            b"[project]\n",
            Reading::Roots(vec![StatedRoot::itself("src")]),
        ),
        threads: Threads::ONE,
        caches: caches.clone(),
    };
    let building = Building::new(outside);

    let loose = building.profile(&Asked::at("loose")).unwrap();
    let before = kept(&caches, &shop(), extractor);
    let placed = building.profile(&Asked::at("shop")).unwrap();

    assert_eq!(placed, loose, "the profile is the same");
    assert_eq!(
        before,
        [false, false],
        "nothing kept before the tree's own profile"
    );
    assert_eq!(
        kept(&caches, &shop(), extractor),
        [true, true],
        "kept at the place"
    );
    assert_eq!(
        kept(
            &caches,
            &shop(),
            Extractor::new(extractor.number().wrapping_add(1))
        ),
        [false, false],
        "nothing for another extractor"
    );
}
