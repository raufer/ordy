// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a domain answers: each operation within the domain's width, as the crate gives it unless a domain says otherwise.

use importa_fold::{Absent, At, Edge, Keep, Part, Value, Width};

/// Answers each operation within one width. Every method is the crate's
/// own unless a domain replaces it, which the wrong domains do, one method
/// each.
pub(crate) trait Domain {
    /// Returns the width that the domain keeps its values within.
    fn width(&self) -> Width;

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

    /// Returns a value cut between two places.
    fn slice(&self, value: &Value, from: Edge, to: Edge) -> Value {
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
