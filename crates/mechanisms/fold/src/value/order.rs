// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a value admits, and the order of approximation.

use super::{Held, Value};

impl Value {
    /// Returns whether `text` is one of the strings that the value may be.
    #[must_use]
    pub fn admits(&self, text: &str) -> bool {
        match &self.held {
            Held::Known(strings) => strings.contains(text),
            Held::Open { prefix, suffix } => {
                text.starts_with(prefix.as_str()) && text.ends_with(suffix.as_str())
            }
        }
    }

    /// Returns whether the value is at most `other`: whether `other` admits
    /// every string that this one admits.
    ///
    /// Known strings are at most a set that holds them all, and at most an
    /// open value that admits each; an open value is at most one whose
    /// prefix starts its own and whose suffix ends its own, and never at
    /// most known strings.
    #[must_use]
    pub fn at_most(&self, other: &Self) -> bool {
        match (&self.held, &other.held) {
            (Held::Known(strings), Held::Known(others)) => strings.is_subset(others),
            (Held::Known(strings), Held::Open { .. }) => {
                strings.iter().all(|text| other.admits(text))
            }
            (Held::Open { .. }, Held::Known(_)) => false,
            (
                Held::Open { prefix, suffix },
                Held::Open {
                    prefix: start,
                    suffix: end,
                },
            ) => prefix.starts_with(start.as_str()) && suffix.ends_with(end.as_str()),
        }
    }
}
