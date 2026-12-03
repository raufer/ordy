// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a codebase leaves out where links stand: a link at a path under a link that is read through, with the reading's own why for that path, and a nested tree by its path as the tree writes one (1.14, 1.49, 1.64, 1.70 and 1.72 of `docs/spec/graph.md`; 5.8 and 5.10 of `docs/spec/profile.md`).

use ports::{MemoryParser, MemoryProjects, MemoryTree, Revision};

use super::{NO_CACHE, at, blank};
use crate::build::{Threads, read};
use crate::profile::NotThrough;

/// A link is left out at each path at which it stands, its own and one under a link that is read through, with the why of that path: as leading outside, or as a loop.
///
/// Scenario: a tree holds `lib/kit.py`, and the links `lib/out`, to `/opt/env`, outside the tree, `lib/self`, to `../lib`, the folder in which the tree lists it, and `mirror`, to the folder `lib`.
///
/// Expected behavior:
/// - the links left out are `lib/out`, as leading outside, `lib/self`, as a loop, `mirror/out`, as leading outside, and `mirror/self`, as a loop, in that order, and `mirror`, which is read through, is not among them;
/// - the codebase's files are `lib/kit.py` and `mirror/kit.py`.
#[test]
fn a_link_is_left_out_at_a_path_under_a_link_that_is_read_through_with_the_why_of_that_path() {
    let tree = MemoryTree::new(Revision::Working)
        .with_file(at(b"lib/kit.py"), "x = 1\n")
        .and_then(|tree| tree.with_link(at(b"lib/out"), "/opt/env"))
        .and_then(|tree| tree.with_link(at(b"lib/self"), "../lib"))
        .and_then(|tree| tree.with_link(at(b"mirror"), "lib"))
        .unwrap();

    let read = read(
        &tree,
        &MemoryParser::new(blank()),
        &MemoryProjects::new(),
        Threads::ONE,
        NO_CACHE,
    )
    .unwrap();

    assert_eq!(
        read.left_out.links(),
        [
            ("lib/out".to_owned(), NotThrough::Outside),
            ("lib/self".to_owned(), NotThrough::Loop),
            ("mirror/out".to_owned(), NotThrough::Outside),
            ("mirror/self".to_owned(), NotThrough::Loop)
        ]
    );
    let files: Vec<&str> = read.files.iter().map(|(path, _)| path.as_str()).collect();
    assert_eq!(files, ["lib/kit.py", "mirror/kit.py"]);
}

/// A nested tree is left out by its path as the tree writes one: a backslash as two, and a byte that is no UTF-8 as `\x` and its two digits.
///
/// Scenario: a tree holds `app.py` and one nested tree, in the folder `ven\dor`, whose name holds a backslash, under the name `li\xffb`, which holds a byte that is no UTF-8.
///
/// Expected behavior:
/// - the one nested tree left out is written `ven\\dor/li\xffb`.
#[test]
fn a_nested_tree_is_left_out_by_its_path_as_the_tree_writes_one() {
    let tree = MemoryTree::new(Revision::Working)
        .with_file(at(b"app.py"), "x = 1\n")
        .and_then(|tree| tree.with_nested(at(b"ven\\dor/li\xffb")))
        .unwrap();

    let read = read(
        &tree,
        &MemoryParser::new(blank()),
        &MemoryProjects::new(),
        Threads::ONE,
        NO_CACHE,
    )
    .unwrap();

    assert_eq!(read.left_out.nested(), ["ven\\\\dor/li\\xffb"]);
}
