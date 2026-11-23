// SPDX-License-Identifier: MIT OR Apache-2.0
//! How a value is made within a width: from nothing, from one text, from texts, and open.

use std::collections::BTreeSet;

use super::{Shape, Value, Width, first, last, shared_end, shared_start};

impl Value {
    /// Returns the value of no string: what an expression that gives none
    /// may be, and what a join starts from.
    #[must_use]
    pub const fn nothing() -> Self {
        Self::known(BTreeSet::new())
    }

    /// Returns the value of any string: an operand of which nothing is known.
    #[must_use]
    pub const fn anything() -> Self {
        Self::opened(String::new(), String::new())
    }

    /// Returns the value of the one string `text`, within `width`: a text of
    /// more characters than the width's length keeps its two ends.
    #[must_use]
    pub fn literal(text: &str, width: Width) -> Self {
        Self::of(BTreeSet::from([text.to_owned()]), width)
    }

    /// Returns the value of `strings` within `width`: the strings where they
    /// fit, and else the start and the end that they share.
    pub(crate) fn of(strings: BTreeSet<String>, width: Width) -> Self {
        let fits = strings.len() <= width.strings()
            && strings
                .iter()
                .all(|text| text.chars().nth(width.length()).is_none());
        if fits {
            return Self::known(strings);
        }
        let texts = || strings.iter().map(String::as_str);
        Self::open(shared_start(texts()), shared_end(texts()), width)
    }

    /// Returns the open value of `prefix` and `suffix` within `width`: the
    /// first characters of the one and the last of the other.
    pub(crate) fn open(prefix: &str, suffix: &str, width: Width) -> Self {
        Self::opened(
            first(prefix, width.length()).to_owned(),
            last(suffix, width.length()).to_owned(),
        )
    }

    /// Returns the value of strings that stand within a width already.
    pub(crate) const fn known(strings: BTreeSet<String>) -> Self {
        Self {
            shape: Shape::Known(strings),
        }
    }

    /// Returns the open value of a prefix and a suffix that stand within a
    /// width already.
    pub(crate) const fn opened(prefix: String, suffix: String) -> Self {
        Self {
            shape: Shape::Open { prefix, suffix },
        }
    }
}
