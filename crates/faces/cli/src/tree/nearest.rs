// SPDX-License-Identifier: MIT OR Apache-2.0
//! The leaves nearest to what was asked, by spelling.

use spelling::distance;

use crate::Tree;

/// How many of the nearest leaves a refusal offers, at most.
pub(crate) const NEAREST: usize = 3;

impl Tree {
    /// Returns the paths of the leaves nearest to `asked`, at most three, the nearest first; leaves equally near keep the order of the tree.
    #[must_use]
    pub fn nearest(&self, asked: &str) -> Vec<&str> {
        let mut measured: Vec<(usize, &str)> = self
            .commands()
            .iter()
            .map(|command| {
                let path = command.leaf().path.as_str();
                (distance(asked, path), path)
            })
            .collect();
        measured.sort_by_key(|(far, _)| *far);
        measured
            .into_iter()
            .take(NEAREST)
            .map(|(_, path)| path)
            .collect()
    }
}
