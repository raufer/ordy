// SPDX-License-Identifier: MIT OR Apache-2.0
//! A template filled and a sequence joined: concatenations in a row.

use crate::value::{Value, Width};

/// Names one part of a template: text as written, or a hole that a value
/// fills.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part<'a> {
    /// Text that stands in every string as it is written.
    Text(&'a str),
    /// A hole, with the value of what fills it.
    Hole(&'a Value),
}

impl Value {
    /// Returns the value of a template whose parts stand in a row, each
    /// hole filled by its value, within `width`: the parts concatenated
    /// from the first to the last. A template of no part is the empty text.
    #[must_use]
    pub fn fill(parts: &[Part<'_>], width: Width) -> Self {
        parts
            .iter()
            .fold(Self::literal("", width), |made, part| match part {
                Part::Text(text) => made.concat(&Self::literal(text, width), width),
                Part::Hole(value) => made.concat(value, width),
            })
    }

    /// Returns the value of `items` in a row with `separator` between each
    /// two, within `width`. A sequence of no item is the empty text, and
    /// one of a single item is that item, fitted to `width`.
    #[must_use]
    pub fn joined(separator: &Self, items: &[Self], width: Width) -> Self {
        let mut items = items.iter();
        let Some(first) = items.next() else {
            return Self::literal("", width);
        };
        items.fold(
            Self::literal("", width).concat(first, width),
            |made, item| made.concat(separator, width).concat(item, width),
        )
    }
}
