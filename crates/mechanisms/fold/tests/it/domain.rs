// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a domain answers: each operation within the domain's width and the order, as the crate gives them unless a domain says otherwise.

use std::num::NonZeroUsize;

use importa_fold::{Absent, At, Keep, Mark, Part, Value, Width};

/// Returns the width of `strings` known strings, of `length` characters
/// each; of 1 string where `strings` is 0, since a width holds one or more.
pub(crate) const fn width(strings: usize, length: usize) -> Width {
    match NonZeroUsize::new(strings) {
        Some(strings) => Width::new(strings, length),
        None => Width::new(NonZeroUsize::MIN, length),
    }
}

/// Answers each operation within one width, and the order. Every method is
/// the crate's own unless a domain replaces it, which the wrong domains do,
/// one method each. The crate's template and its sequence do not pass
/// through a domain's `concat`, so a domain that replaces `concat` keeps
/// the crate's own `fill` and `joined`.
pub(crate) trait Domain {
    /// Returns the width that the domain keeps its values within.
    fn width(&self) -> Width;

    /// Returns whether one value is at most another.
    fn at_most(&self, one: &Value, other: &Value) -> bool {
        one.at_most(other)
    }

    /// Returns the value of one string.
    fn literal(&self, text: &str) -> Value {
        Value::literal(text, self.width())
    }

    /// Returns the join of two values.
    fn join(&self, one: &Value, other: &Value) -> Value {
        one.join(other, self.width())
    }

    /// Returns one value followed by another.
    fn concat(&self, one: &Value, other: &Value) -> Value {
        one.concat(other, self.width())
    }

    /// Returns a template filled.
    fn fill(&self, parts: &[Part<'_>]) -> Value {
        Value::fill(parts, self.width())
    }

    /// Returns a sequence joined by a separator.
    fn joined(&self, separator: &Value, items: &[Value]) -> Value {
        Value::joined(separator, items, self.width())
    }

    /// Returns a value cut at a separator.
    fn cut(&self, value: &Value, separator: &str, at: At, keep: Keep, absent: Absent) -> Value {
        value.cut(separator, at, keep, absent)
    }

    /// Returns a value cut between two marks.
    fn slice(&self, value: &Value, from: Mark, to: Mark) -> Value {
        value.slice(from, to)
    }
}

/// The crate's own domain, at a width.
pub(crate) struct Kept(pub(crate) Width);

impl Domain for Kept {
    fn width(&self) -> Width {
        self.0
    }
}
