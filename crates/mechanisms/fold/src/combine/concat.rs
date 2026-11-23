// SPDX-License-Identifier: MIT OR Apache-2.0
//! Concatenation: what one value followed by another may be.

use std::collections::BTreeSet;

use crate::value::{Shape, Value, Width, shared_end, shared_start};

impl Value {
    /// Returns the value of each string of this value followed by each
    /// string of `other`, within `width`.
    ///
    /// Two sets of known strings give every pair where the pairs fit the
    /// width. Where a side is open, the result is open: it starts as the
    /// left side starts and ends as the right side ends, with what the
    /// known side adds. Where either side is [`Value::nothing`], so is the
    /// result: there is no pair.
    #[must_use]
    pub fn concat(&self, other: &Self, width: Width) -> Self {
        match (&self.shape, &other.shape) {
            (Shape::Known(lefts), Shape::Known(rights)) => pairs(lefts, rights, width),
            (Shape::Known(lefts), Shape::Open { prefix, suffix }) => {
                if lefts.is_empty() {
                    return Self::nothing();
                }
                let starts: Vec<String> =
                    lefts.iter().map(|left| format!("{left}{prefix}")).collect();
                Self::open(
                    shared_start(starts.iter().map(String::as_str)),
                    suffix,
                    width,
                )
            }
            (Shape::Open { prefix, suffix }, Shape::Known(rights)) => {
                if rights.is_empty() {
                    return Self::nothing();
                }
                let ends: Vec<String> = rights
                    .iter()
                    .map(|right| format!("{suffix}{right}"))
                    .collect();
                Self::open(prefix, shared_end(ends.iter().map(String::as_str)), width)
            }
            (Shape::Open { prefix, .. }, Shape::Open { suffix, .. }) => {
                Self::open(prefix, suffix, width)
            }
        }
    }
}

/// Returns every pair of a left and a right string, where the pairs fit
/// `width`; and where they do not, the start and the end that every pair
/// shares, which are read from the two sides without making each pair.
fn pairs(lefts: &BTreeSet<String>, rights: &BTreeSet<String>, width: Width) -> Value {
    let mut made = BTreeSet::new();
    for left in lefts {
        for right in rights {
            let pair = format!("{left}{right}");
            let fits = pair.chars().nth(width.length()).is_none()
                && (made.len() < width.strings() || made.contains(&pair));
            if !fits {
                return shared(lefts, rights, width);
            }
            made.insert(pair);
        }
    }
    Value::known(made)
}

/// Returns the open value of every pair: each pair starts with its left
/// string and then as every right string starts, and ends as every left
/// string ends and then with its right string.
fn shared(lefts: &BTreeSet<String>, rights: &BTreeSet<String>, width: Width) -> Value {
    let start = shared_start(rights.iter().map(String::as_str));
    let end = shared_end(lefts.iter().map(String::as_str));
    let starts: Vec<String> = lefts.iter().map(|left| format!("{left}{start}")).collect();
    let ends: Vec<String> = rights.iter().map(|right| format!("{end}{right}")).collect();
    Value::open(
        shared_start(starts.iter().map(String::as_str)),
        shared_end(ends.iter().map(String::as_str)),
        width,
    )
}
