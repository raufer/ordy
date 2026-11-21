// SPDX-License-Identifier: MIT OR Apache-2.0
//! The known word nearest to one that is not known, by spelling, so that a
//! finding about a mistyped key or name says which one was meant.

/// Returns how far `left` is from `right`: the fewest insertions, removals
/// and replacements of one character that turn one into the other.
#[must_use]
pub fn distance(left: &str, right: &str) -> usize {
    let right: Vec<char> = right.chars().collect();
    let mut before: Vec<usize> = (0..=right.len()).collect();
    for (row, here) in left.chars().enumerate() {
        let mut current = vec![row + 1];
        for (there, pair) in right.iter().zip(before.windows(2)) {
            let (replace, remove) = match pair {
                [replace, remove] => (*replace + usize::from(here != *there), *remove + 1),
                _ => (usize::MAX, usize::MAX),
            };
            let insert = current.last().map_or(usize::MAX, |cell| cell + 1);
            current.push(replace.min(remove).min(insert));
        }
        before = current;
    }
    before.last().copied().unwrap_or(0)
}

/// Returns the word of `known` nearest to `word`; of words equally near, the
/// first in the order of `known`; none when `known` is empty.
#[must_use]
pub fn nearest<'k>(word: &str, known: &[&'k str]) -> Option<&'k str> {
    known
        .iter()
        .copied()
        .min_by_key(|candidate| distance(word, candidate))
}

#[cfg(test)]
mod tests {
    use super::{distance, nearest};

    /// The distance between two words counts an insertion, a removal and a
    /// replacement of one character as one each.
    ///
    /// Scenario: `kind` is measured against itself, against `knd`, `kinds`
    /// and `kimd`, against `text`, and against the empty word in both
    /// directions; the empty word is measured against itself.
    ///
    /// Expected behavior:
    /// - `kind` is 0 from itself;
    /// - `knd`, `kinds` and `kimd` are each 1 from `kind`;
    /// - `text` is 4 from `kind`, every character replaced;
    /// - the empty word is 4 from `kind` in both directions, and 0 from
    ///   itself.
    #[test]
    fn the_distance_counts_an_insertion_a_removal_and_a_replacement_as_one_each() {
        assert_eq!(distance("kind", "kind"), 0);
        assert_eq!(distance("knd", "kind"), 1);
        assert_eq!(distance("kinds", "kind"), 1);
        assert_eq!(distance("kimd", "kind"), 1);
        assert_eq!(distance("text", "kind"), 4);
        assert_eq!(distance("", "kind"), 4);
        assert_eq!(distance("kind", ""), 4);
        assert_eq!(distance("", ""), 0);
    }

    /// The nearest known word is the one the fewest changes away, and the
    /// first of those equally near.
    ///
    /// Scenario: `txt` and `break` are sought among `kind`, `breaks`,
    /// `surfaces` and `text`; `aaaa`, which is as far from `kind` as from
    /// `text`, is sought among the two in each order; a word is sought among
    /// none.
    ///
    /// Expected behavior:
    /// - `txt` is nearest to `text`, and `break` to `breaks`;
    /// - of two words equally near, the first of the list is given;
    /// - with no known word, none is given.
    #[test]
    fn the_nearest_known_word_is_the_fewest_changes_away_and_the_first_of_equals() {
        let keys = ["kind", "breaks", "surfaces", "text"];

        assert_eq!(nearest("txt", &keys), Some("text"));
        assert_eq!(nearest("break", &keys), Some("breaks"));
        assert_eq!(nearest("aaaa", &["kind", "text"]), Some("kind"));
        assert_eq!(nearest("aaaa", &["text", "kind"]), Some("text"));
        assert_eq!(nearest("kind", &[]), None);
    }
}
