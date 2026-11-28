// SPDX-License-Identifier: MIT OR Apache-2.0
//! A stated root that is a link: read as a root that holds no file of the codebase, though a build reads through it (1.32 and section 5 of `docs/spec/graph.md`).

use ports::{MemoryParser, MemoryProjects, MemoryTree, Reading, Revision, StatedRoot};

use super::{at, blank, profile_of};
use crate::build::read;
use crate::profile::{Dropped, Root, Source};

/// A folder of `where` that is a link to a folder of Python files is dropped as one that holds no file of the codebase, the link is left out, and the folder it leads to is read where it stands.
///
/// Scenario: a tree holds `lib/shop/__init__.py`, `vendor/plugins/extra/__init__.py`, the link `plugins` to `vendor/plugins`, and the top's `pyproject.toml`, which the reader of projects' files reads as stating `lib` and then `plugins`.
///
/// Expected behavior:
/// - the one root is `lib`, stated by `pyproject.toml`;
/// - `plugins` is dropped, stated by `pyproject.toml`, and no project is passed over;
/// - the link `plugins` is left out, and the codebase's files are `lib/shop/__init__.py` and `vendor/plugins/extra/__init__.py`.
#[test]
fn a_stated_root_that_is_a_link_is_dropped_as_one_that_holds_no_file() {
    let tree = MemoryTree::new(Revision::Working)
        .with_file(at(b"pyproject.toml"), "[project]\n")
        .and_then(|tree| tree.with_file(at(b"lib/shop/__init__.py"), "x = 1\n"))
        .and_then(|tree| tree.with_file(at(b"vendor/plugins/extra/__init__.py"), "y = 2\n"))
        .and_then(|tree| tree.with_link(at(b"plugins"), "vendor/plugins"))
        .unwrap();
    let stated = Reading::Roots(vec![
        StatedRoot::itself("lib"),
        StatedRoot::itself("plugins"),
    ]);
    let projects = MemoryProjects::new().with(b"[project]\n", stated);

    let read = read(&tree, &MemoryParser::new(blank()), &projects).unwrap();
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
    assert_eq!(read.left_out.links(), ["plugins"]);
    let files: Vec<&str> = read.files.iter().map(|(path, _)| path.as_str()).collect();
    assert_eq!(
        files,
        ["lib/shop/__init__.py", "vendor/plugins/extra/__init__.py"]
    );
}
