// SPDX-License-Identifier: MIT OR Apache-2.0
//! One cycle: two files or more, each of which reaches every other.

use std::collections::BTreeSet;

/// Holds one cycle of a graph: the paths of its files, two or more, each once and in the order of their paths.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cycle {
    files: Vec<String>,
}

impl Cycle {
    /// Returns the cycle of `files`, each path once and in the order of the paths, whatever order they are given in; `None` for fewer than two files, since a file alone is no cycle.
    #[must_use]
    pub fn of(files: impl IntoIterator<Item = String>) -> Option<Self> {
        let files: Vec<String> = files
            .into_iter()
            .collect::<BTreeSet<String>>()
            .into_iter()
            .collect();
        (files.len() >= 2).then_some(Self { files })
    }

    /// Returns the paths of the cycle's files, in their order.
    #[must_use]
    pub fn files(&self) -> &[String] {
        &self.files
    }

    /// Returns the cycle's size: how many files it holds.
    #[must_use]
    pub const fn size(&self) -> usize {
        self.files.len()
    }
}
