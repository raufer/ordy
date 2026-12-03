// SPDX-License-Identifier: MIT OR Apache-2.0
//! The distance between two texts.

/// Returns how far `left` is from `right`: the fewest insertions, removals and replacements of one character that turn one into the other.
///
/// It keeps the row before the one it writes, and no more.
#[must_use]
pub fn distance(left: &str, right: &str) -> usize {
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
