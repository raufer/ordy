// SPDX-License-Identifier: MIT OR Apache-2.0
//! The paths that the two sides name, each held once and named by a number, so that a decision's tests are a set of small numbers.

use std::collections::BTreeMap;

/// Each path that a side has named, by its number, and each number's path.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Paths {
    /// The number of each path.
    numbers: BTreeMap<String, usize>,
    /// The path of each number, at its place.
    names: Vec<String>,
}

impl Paths {
    /// Returns the number of `path`, which it gains here when no side has named it before.
    pub fn number(&mut self, path: &str) -> usize {
        if let Some(number) = self.numbers.get(path) {
            return *number;
        }
        let number = self.names.len();
        self.numbers.insert(path.to_owned(), number);
        self.names.push(path.to_owned());
        number
    }

    /// Returns the number of `path`, or none where no side has named it.
    #[must_use]
    pub fn find(&self, path: &str) -> Option<usize> {
        self.numbers.get(path).copied()
    }

    /// Returns the path of `number`, or nothing for a number that no path has.
    #[must_use]
    pub fn name(&self, number: usize) -> &str {
        self.names.get(number).map_or("", String::as_str)
    }
}
