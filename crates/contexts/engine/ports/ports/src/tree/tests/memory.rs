// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the in-memory form holds and refuses of its own: the suite holds
//! the rest of it, in the crate's integration binary.

use super::given::{Put, files, path, tree};
use crate::tree::{Entry, MemoryTree, Revision, Stands, Tree, TreeError};

/// A tree in memory refuses what would stand beneath a file, a link or a nested tree.
///
/// Scenario: the members are five pairs, a tree that holds one thing and a second thing put into it: a file at `a`, then a file at `a/b`; a link at `a`, then a file at `a/b/c`; a nested tree at `v/n`, then a link at `v/n/x`; a file at `a/b`, then a file at `a`; and a file at `a/b/c`, then a nested tree at `a`.
///
/// Expected behavior:
/// - each second thing is refused, with the path that lies beneath and the path above it that is no folder: `a/b` beneath `a`, `a/b/c` beneath `a`, `v/n/x` beneath `v/n`, `a/b` beneath `a`, and `a/b/c` beneath `a`.
#[test]
fn a_tree_in_memory_refuses_what_would_stand_beneath_a_file_a_link_or_a_nested_tree() {
    let refused = |beneath: &str, above: &str| {
        Err(TreeError::Beneath {
            path: path(beneath),
            above: path(above),
        })
    };
    let cases: [(MemoryTree, Result<MemoryTree, TreeError>, _); 5] = [
        (
            files(&[("a", "one")]),
            files(&[("a", "one")]).with_file(path("a/b"), "two"),
            refused("a/b", "a"),
        ),
        (
            tree(&[("a", Put::Link("elsewhere"))]),
            tree(&[("a", Put::Link("elsewhere"))]).with_file(path("a/b/c"), "two"),
            refused("a/b/c", "a"),
        ),
        (
            tree(&[("v/n", Put::Nested)]),
            tree(&[("v/n", Put::Nested)]).with_link(path("v/n/x"), "elsewhere"),
            refused("v/n/x", "v/n"),
        ),
        (
            files(&[("a/b", "one")]),
            files(&[("a/b", "one")]).with_file(path("a"), "two"),
            refused("a/b", "a"),
        ),
        (
            files(&[("a/b/c", "one")]),
            files(&[("a/b/c", "one")]).with_nested(path("a")),
            refused("a/b/c", "a"),
        ),
    ];

    for (before, after, refusal) in cases {
        assert_eq!(after, refusal, "{:?}", before.entries());
    }
}

/// A tree in memory takes a name that only opens as a folder's does, and puts a thing in the place of another.
///
/// Scenario: a tree that holds a file at `ab/c` is given files at `a` and at `a-b`, whose names open the folder's name and stand above nothing, and then a link at `ab/c`, where its file stands.
///
/// Expected behavior:
/// - each is taken, and the tree holds `a` and `a-b` as files and `ab/c` as the link, in the order of their paths.
#[test]
fn a_tree_in_memory_takes_a_name_that_only_opens_as_a_folder_s_does_and_puts_a_thing_in_the_place_of_another()
 {
    let held = files(&[("ab/c", "one")])
        .with_file(path("a"), "two")
        .and_then(|tree| tree.with_file(path("a-b"), "three"))
        .and_then(|tree| tree.with_link(path("ab/c"), "elsewhere"));

    let entries = held.and_then(|tree| tree.entries());

    let entry = |at: &str, stands| Entry {
        path: path(at),
        stands,
    };
    assert_eq!(
        entries,
        Ok(vec![
            entry("a", Stands::File),
            entry("a-b", Stands::File),
            entry("ab/c", Stands::Link(b"elsewhere".to_vec())),
        ])
    );
}

/// The same tree is given as another revision.
///
/// Scenario: a tree at the working revision that holds one file is asked for as the fixed revision `r9`.
///
/// Expected behavior:
/// - the tree given says that it is the fixed revision `r9`;
/// - it holds the same file, with the same bytes.
#[test]
fn the_same_tree_is_given_as_another_revision() {
    let working = files(&[("kept.py", "kept")]);

    let fixed = working.clone().at(Revision::Fixed("r9".to_owned()));

    assert_eq!(fixed.revision(), Revision::Fixed("r9".to_owned()));
    assert_eq!(
        (fixed.entries(), fixed.bytes(&path("kept.py"))),
        (working.entries(), Ok(b"kept".to_vec()))
    );
}
