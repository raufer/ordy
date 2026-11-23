// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the tests build their trees with.

use crate::tree::{MemoryTree, Revision, TreePath};

/// Returns the path that `text` spells.
pub(super) fn path(text: &str) -> TreePath {
    TreePath::new(text).expect("the path names a place inside a tree")
}

/// Names what a test puts at a path of a tree in memory.
#[derive(Clone, Copy)]
pub(super) enum Put {
    /// A file of this text.
    File(&'static str),
    /// A link to this target.
    Link(&'static str),
    /// A nested tree.
    Nested,
}

/// Returns a tree at the working revision that holds each of `put`, a path
/// and what stands there.
pub(super) fn tree(put: &[(&str, Put)]) -> MemoryTree {
    let mut tree = MemoryTree::new(Revision::Working);
    for (at, what) in put {
        let added = match *what {
            Put::File(text) => tree.with_file(path(at), text),
            Put::Link(target) => tree.with_link(path(at), target),
            Put::Nested => tree.with_nested(path(at)),
        };
        tree = added.expect("a tree can hold what the test puts in it");
    }
    tree
}

/// Returns a tree at the working revision that holds a file at each of
/// `files`, a path and its text.
pub(super) fn files(files: &[(&'static str, &'static str)]) -> MemoryTree {
    let put: Vec<(&str, Put)> = files
        .iter()
        .map(|(at, text)| (*at, Put::File(text)))
        .collect();
    tree(&put)
}
