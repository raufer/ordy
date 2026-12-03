// SPDX-License-Identifier: MIT OR Apache-2.0
//! A stated root whose folder is the path of a link: judged as any root where the link is read through there, and dropped as one that holds no file where it is left out (1.32, 1.78 and section 5 of `docs/spec/graph.md`).

use ports::{MemoryParser, MemoryProjects, MemoryTree, Reading, Revision, StatedRoot};

use super::{NO_CACHE, at, blank, profile_of};
use crate::build::{Threads, read};
use crate::profile::{Dropped, NotThrough, Root, Source};

/// Returns the tree of a project whose file states `lib` and then `plugins`: `lib/shop/__init__.py`, `vendor/plugins/extra/__init__.py`, and the link `plugins`, to `target`; with the reader of its file.
fn stating_a_link(target: &str) -> (MemoryTree, MemoryProjects) {
    let tree = MemoryTree::new(Revision::Working)
        .with_file(at(b"pyproject.toml"), "[project]\n")
        .and_then(|tree| tree.with_file(at(b"lib/shop/__init__.py"), "x = 1\n"))
        .and_then(|tree| tree.with_file(at(b"vendor/plugins/extra/__init__.py"), "y = 2\n"))
        .and_then(|tree| tree.with_link(at(b"plugins"), target))
        .unwrap();
    let stated = Reading::Roots(vec![
        StatedRoot::itself("lib"),
        StatedRoot::itself("plugins"),
    ]);
    (tree, MemoryProjects::new().with(b"[project]\n", stated))
}

/// A folder of `where` that is a link left out at its path is dropped as one that holds no file of the codebase, the link is left out with why, and the folder that a system would follow it to is no part of the codebase.
///
/// Scenario: a tree holds `lib/shop/__init__.py`, `vendor/plugins/extra/__init__.py`, the link `plugins` to `/opt/plugins`, outside the tree, and the top's `pyproject.toml`, which the reader of projects' files reads as stating `lib` and then `plugins`.
///
/// Expected behavior:
/// - the one root is `lib`, stated by `pyproject.toml`;
/// - `plugins` is dropped, stated by `pyproject.toml`, and no project is passed over;
/// - the link `plugins` is left out, as leading outside, and the codebase's files are `lib/shop/__init__.py` and `vendor/plugins/extra/__init__.py`.
#[test]
fn a_stated_root_at_a_link_that_is_left_out_is_dropped_as_one_that_holds_no_file() {
    let (tree, projects) = stating_a_link("/opt/plugins");

    let read = read(
        &tree,
        &MemoryParser::new(blank()),
        &projects,
        Threads::ONE,
        NO_CACHE,
    )
    .unwrap();
    let profile = profile_of(&read, &[]).unwrap();

    let file = || "pyproject.toml".to_owned();
    assert_eq!(
        profile.roots().used(),
        [Root {
            folder: "lib".to_owned(),
            source: Source::Stated(file()),
        }]
    );
    assert_eq!(
        profile.roots().dropped(),
        [Dropped {
            folder: "plugins".to_owned(),
            file: file(),
            judged: None,
        }]
    );
    assert_eq!(profile.roots().passed(), []);
    assert_eq!(
        read.left_out.links(),
        [("plugins".to_owned(), NotThrough::Outside)]
    );
    let files: Vec<&str> = read.files.iter().map(|(path, _)| path.as_str()).collect();
    assert_eq!(
        files,
        ["lib/shop/__init__.py", "vendor/plugins/extra/__init__.py"]
    );
}

/// A folder of `where` that is a link read through at its path is judged as any root: it holds the files that stand under it, and is a root of the codebase.
///
/// Scenario: a tree holds `lib/shop/__init__.py`, `vendor/plugins/extra/__init__.py`, the link `plugins` to the folder `vendor/plugins`, and the top's `pyproject.toml`, which the reader of projects' files reads as stating `lib` and then `plugins`.
///
/// Expected behavior:
/// - the roots are `lib` and `plugins`, in the order stated, each stated by `pyproject.toml`, and no root is dropped;
/// - no link is left out, and the codebase's files are `lib/shop/__init__.py`, `plugins/extra/__init__.py`, at a path through the link, and `vendor/plugins/extra/__init__.py`.
#[test]
fn a_stated_root_at_a_link_that_is_read_through_is_a_root() {
    let (tree, projects) = stating_a_link("vendor/plugins");

    let read = read(
        &tree,
        &MemoryParser::new(blank()),
        &projects,
        Threads::ONE,
        NO_CACHE,
    )
    .unwrap();
    let profile = profile_of(&read, &[]).unwrap();

    let stated = |folder: &str| Root {
        folder: folder.to_owned(),
        source: Source::Stated("pyproject.toml".to_owned()),
    };
    assert_eq!(profile.roots().used(), [stated("lib"), stated("plugins")]);
    assert_eq!(profile.roots().dropped(), []);
    assert_eq!(read.left_out.links(), []);
    let files: Vec<&str> = read.files.iter().map(|(path, _)| path.as_str()).collect();
    assert_eq!(
        files,
        [
            "lib/shop/__init__.py",
            "plugins/extra/__init__.py",
            "vendor/plugins/extra/__init__.py"
        ]
    );
}
