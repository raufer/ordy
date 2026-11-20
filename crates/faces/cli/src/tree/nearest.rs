// SPDX-License-Identifier: MIT OR Apache-2.0
//! The leaves nearest to what was asked, by spelling.

use crate::Tree;

/// How many of the nearest leaves a refusal offers, at most.
pub(crate) const NEAREST: usize = 3;

/// Returns how far `left` is from `right`: the fewest insertions, removals and replacements of one character that turn one into the other.
///
/// It keeps the row before the one it writes, and no more.
pub(crate) fn distance(left: &str, right: &str) -> usize {
    let right: Vec<char> = right.chars().collect();
    let mut before: Vec<usize> = (0..=right.len()).collect();
    for (row, here) in left.chars().enumerate() {
        let mut current = Vec::with_capacity(right.len() + 1);
        current.push(row + 1);
        for (column, there) in right.iter().enumerate() {
            let replace = before
                .get(column)
                .map_or(usize::MAX, |cell| cell + usize::from(here != *there));
            let remove = before.get(column + 1).map_or(usize::MAX, |cell| cell + 1);
            let insert = current.last().map_or(usize::MAX, |cell| cell + 1);
            current.push(replace.min(remove).min(insert));
        }
        before = current;
    }
    before.last().copied().unwrap_or(0)
}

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
