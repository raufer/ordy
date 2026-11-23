// SPDX-License-Identifier: MIT OR Apache-2.0
//! The cut between two places: the characters of a text from one place to another.

use std::collections::BTreeSet;

use crate::value::{Shape, Value, first, last, length, skip};

/// Names a place in a text, counted in characters: a place past either end
/// of the text is that end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    /// So many characters after the text's start.
    Start(usize),
    /// So many characters before the text's end.
    End(usize),
}

impl Value {
    /// Returns the value of each string's characters from the place `from`
    /// to the place `to`: the empty text where `to` does not stand after
    /// `from`.
    ///
    /// A known string is cut exactly. An open value keeps what of its
    /// prefix and of its suffix the cut is sure to leave, and gives one
    /// known string where the cut lies within one of them; from a place
    /// counted from the end to one counted from the start, it is any string.
    #[must_use]
    pub fn slice(&self, from: Edge, to: Edge) -> Self {
        match (from, to) {
            (Edge::Start(skipped), Edge::Start(end)) => self.starting(end).without_start(skipped),
            (Edge::Start(skipped), Edge::End(dropped)) => {
                self.without_end(dropped).without_start(skipped)
            }
            (Edge::End(kept), Edge::End(dropped)) => self
                .without_end(dropped)
                .ending(kept.saturating_sub(dropped)),
            (Edge::End(kept), Edge::Start(end)) => match &self.shape {
                Shape::Known(strings) => Self::known(
                    strings
                        .iter()
                        .map(|text| {
                            skip(first(text, end), length(text).saturating_sub(kept)).to_owned()
                        })
                        .collect(),
                ),
                Shape::Open { .. } => Self::anything(),
            },
        }
    }

    /// Returns the value of each string's first `count` characters.
    fn starting(&self, count: usize) -> Self {
        match &self.shape {
            Shape::Known(strings) => Self::known(
                strings
                    .iter()
                    .map(|text| first(text, count).to_owned())
                    .collect(),
            ),
            // Within the prefix the cut is one known string; past it, a
            // string that is cut short ends in a way that is not known.
            Shape::Open { prefix, .. } if count <= length(prefix) => {
                Self::known(BTreeSet::from([first(prefix, count).to_owned()]))
            }
            Shape::Open { prefix, .. } => Self::opened(prefix.clone(), String::new()),
        }
    }

    /// Returns the value of each string without its first `count`
    /// characters.
    fn without_start(&self, count: usize) -> Self {
        match &self.shape {
            Shape::Known(strings) => Self::known(
                strings
                    .iter()
                    .map(|text| skip(text, count).to_owned())
                    .collect(),
            ),
            Shape::Open { prefix, suffix } => {
                // A string holds at least the longer of its two ends, so
                // this much of the suffix is left after the cut.
                let least = length(prefix).max(length(suffix));
                Self::opened(
                    skip(prefix, count).to_owned(),
                    last(suffix, least.saturating_sub(count)).to_owned(),
                )
            }
        }
    }

    /// Returns the value of each string's last `count` characters.
    fn ending(&self, count: usize) -> Self {
        self.mirrored().starting(count).mirrored()
    }

    /// Returns the value of each string without its last `count` characters.
    fn without_end(&self, count: usize) -> Self {
        self.mirrored().without_start(count).mirrored()
    }
}
