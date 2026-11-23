// SPDX-License-Identifier: MIT OR Apache-2.0
//! The join: what an expression may be when it is one of two alternatives.

use std::iter::once;

use crate::value::{Shape, Value, Width, shared_end, shared_start};

impl Value {
    /// Returns the join of the two values within `width`: the least value of
    /// that width that each is at most.
    ///
    /// Two sets of known strings join to their union where it fits the
    /// width; any other join is open, and keeps the prefix and the suffix
    /// that every string of both shares. The join of a value with
    /// [`Value::nothing`] is that value, within `width`.
    #[must_use]
    pub fn join(&self, other: &Self, width: Width) -> Self {
        match (&self.shape, &other.shape) {
            (Shape::Known(strings), Shape::Known(others)) => {
                Self::of(strings.union(others).cloned().collect(), width)
            }
            (Shape::Known(strings), Shape::Open { prefix, suffix })
            | (Shape::Open { prefix, suffix }, Shape::Known(strings)) => {
                let texts = || strings.iter().map(String::as_str);
                Self::open(
                    shared_start(texts().chain(once(prefix.as_str()))),
                    shared_end(texts().chain(once(suffix.as_str()))),
                    width,
                )
            }
            (
                Shape::Open { prefix, suffix },
                Shape::Open {
                    prefix: start,
                    suffix: end,
                },
            ) => Self::open(
                shared_start([prefix.as_str(), start.as_str()]),
                shared_end([suffix.as_str(), end.as_str()]),
                width,
            ),
        }
    }
}
