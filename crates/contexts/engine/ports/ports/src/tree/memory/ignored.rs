// SPDX-License-Identifier: MIT OR Apache-2.0
//! The ignore rules that a test states of a tree in memory: which rule ignores each path that one ignores.

use std::num::NonZeroU32;

use super::super::ignoring::Ignoring;
use super::super::path::TreePath;
use super::MemoryTree;

impl MemoryTree {
    /// Returns the same tree, whose repository's own rules ignore `path`
    /// by the rule on line `line` of the file `file`, as
    /// [`Tree::ignored`](super::super::port::Tree::ignored) then gives it:
    /// a test states what a repository's rules would ignore, and the tree
    /// in memory reads no file of rules.
    #[must_use]
    pub fn ignoring(mut self, path: TreePath, file: &str, line: NonZeroU32) -> Self {
        let file = file.to_owned();
        self.ignoring.insert(path, Ignoring { file, line });
        self
    }
}
