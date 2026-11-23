// SPDX-License-Identifier: MIT OR Apache-2.0
//! The value, and the kinds that it reads as.

use std::collections::BTreeSet;

/// Holds every string that an expression may be: a set of known strings, or
/// the prefix and the suffix of strings that are not known.
///
/// A value admits every string that its expression can be, and may admit
/// more: it never admits fewer. It is made by the operations of this crate
/// alone, each within a [`Width`](crate::Width), so its known strings are in
/// order and none stands twice. Two values are equal exactly when they
/// admit the same strings, so a caller may tell values apart, or keep one
/// of each, by `==` alone.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Value {
    /// What the value holds.
    pub(crate) shape: Shape,
}

/// What a value holds.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Shape {
    /// These strings and no other; no string, where the set is empty.
    Known(BTreeSet<String>),
    /// Every string that starts with the prefix and ends with the suffix:
    /// the two may share characters of a string.
    Open {
        /// What every string starts with.
        prefix: String,
        /// What every string ends with.
        suffix: String,
    },
}

/// Names what a value reads as, with what it holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind<'a> {
    /// No string: the expression gives none.
    Nothing,
    /// One string, known whole.
    Exact(&'a str),
    /// More than one string, each known whole, in order.
    Several(&'a BTreeSet<String>),
    /// Any string that starts with `prefix` and ends with `suffix`: one of
    /// the two holds a character, and the other may be the empty text.
    Open {
        /// What every string starts with: the empty text where no start is
        /// known.
        prefix: &'a str,
        /// What every string ends with: the empty text where no end is known.
        suffix: &'a str,
    },
    /// Any string: neither a start nor an end of it is known.
    Anything,
}

impl Value {
    /// Returns what the value reads as.
    #[must_use]
    pub fn kind(&self) -> Kind<'_> {
        match &self.shape {
            Shape::Known(strings) => {
                let mut few = strings.iter();
                match (few.next(), few.next()) {
                    (None, _) => Kind::Nothing,
                    (Some(only), None) => Kind::Exact(only),
                    (Some(_), Some(_)) => Kind::Several(strings),
                }
            }
            Shape::Open { prefix, suffix } if prefix.is_empty() && suffix.is_empty() => {
                Kind::Anything
            }
            Shape::Open { prefix, suffix } => Kind::Open { prefix, suffix },
        }
    }

    /// Returns the known strings in order: none where the value is open, or
    /// holds no string.
    pub fn strings(&self) -> impl Iterator<Item = &str> {
        let known = match &self.shape {
            Shape::Known(strings) => Some(strings),
            Shape::Open { .. } => None,
        };
        known.into_iter().flatten().map(String::as_str)
    }
}
