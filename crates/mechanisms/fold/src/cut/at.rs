// SPDX-License-Identifier: MIT OR Apache-2.0
//! The cut at a separator: the text before or after its first or its last occurrence.

use std::collections::BTreeSet;

use crate::value::{Shape, Value, first, last, length, mirrored};

/// Names the occurrence of the separator that a text is cut at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum At {
    /// The first occurrence, from the start.
    First,
    /// The last occurrence, from the start.
    Last,
}

/// Names the side of the separator that is kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keep {
    /// The text before the separator.
    Before,
    /// The text after the separator.
    After,
}

/// Names what a text that does not hold the separator gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Absent {
    /// The whole text.
    Whole,
    /// The empty text.
    Empty,
}

impl Keep {
    /// Returns the other side: what a side is in a text turned around.
    const fn across(self) -> Self {
        match self {
            Self::Before => Self::After,
            Self::After => Self::Before,
        }
    }
}

impl Value {
    /// Returns the value of each string cut at an occurrence of
    /// `separator`: the side that `keep` names of the occurrence that `at`
    /// names, and what `absent` names for a string that does not hold it.
    ///
    /// The empty separator occurs first before a text's first character,
    /// and last after its last. A known string is cut exactly. An open
    /// value is cut exactly where the separator stands in the end that the
    /// cut starts from, its prefix for the first occurrence and its suffix
    /// for the last. Where it does not, the side towards that end keeps
    /// what of the end no occurrence can reach; and the other side keeps
    /// what stands past the separator in the far end, where that end holds
    /// it, and is any string where it does not.
    #[must_use]
    pub fn cut(&self, separator: &str, at: At, keep: Keep, absent: Absent) -> Self {
        match at {
            At::First => self.cut_first(separator, keep, absent),
            At::Last => self
                .mirrored()
                .cut_first(&mirrored(separator), keep.across(), absent)
                .mirrored(),
        }
    }

    /// Returns the value of each string cut at the first occurrence of
    /// `separator`.
    fn cut_first(&self, separator: &str, keep: Keep, absent: Absent) -> Self {
        match &self.shape {
            Shape::Known(strings) => Self::known(
                strings
                    .iter()
                    .map(|text| text_cut(text, separator, keep, absent).to_owned())
                    .collect(),
            ),
            Shape::Open { prefix, suffix } => open_cut(prefix, suffix, separator, keep, absent),
        }
    }
}

/// Returns one text cut at the first occurrence of `separator`.
fn text_cut<'a>(text: &'a str, separator: &str, keep: Keep, absent: Absent) -> &'a str {
    let Some((before, after)) = text.split_once(separator) else {
        return match absent {
            Absent::Whole => text,
            Absent::Empty => "",
        };
    };
    match keep {
        Keep::Before => before,
        Keep::After => after,
    }
}

/// Returns the open value of `prefix` and `suffix` cut at the first
/// occurrence of `separator`.
fn open_cut(prefix: &str, suffix: &str, separator: &str, keep: Keep, absent: Absent) -> Value {
    if let Some((before, after)) = prefix.split_once(separator) {
        // The first occurrence in the prefix is the first in every string:
        // an earlier one would stand in the prefix too.
        return match keep {
            Keep::Before => Value::known(BTreeSet::from([before.to_owned()])),
            Keep::After => {
                // A string holds at least the longer of its two ends, so
                // this much of the suffix is left after the cut.
                let cut = length(before) + length(separator);
                let least = length(prefix).max(length(suffix));
                let left = last(suffix, least.saturating_sub(cut));
                // And what follows the separator in the suffix, where the
                // suffix holds it, is left too: the cut stands before it.
                let past = suffix.split_once(separator).map_or("", |(_, past)| past);
                let end = if length(past) > length(left) {
                    past
                } else {
                    left
                };
                Value::opened(after.to_owned(), end.to_owned())
            }
        };
    }
    match keep {
        // The first occurrence stands at or before the first one in the
        // suffix, so what follows that one ends every string's other side.
        Keep::After => match suffix.split_once(separator) {
            Some((_, after)) => Value::opened(String::new(), after.to_owned()),
            None => Value::anything(),
        },
        Keep::Before => {
            // An occurrence that is not whole in the prefix starts within
            // its last characters, one fewer than the separator holds, or
            // later: what stands before them is kept.
            let kept = (length(prefix) + 1).saturating_sub(length(separator));
            let before = Value::opened(first(prefix, kept).to_owned(), String::new());
            match absent {
                Absent::Whole => before,
                // A suffix that holds the separator leaves no string
                // without it; any other may, and such a string gives the
                // empty text.
                Absent::Empty if suffix.contains(separator) => before,
                Absent::Empty => Value::anything(),
            }
        }
    }
}
