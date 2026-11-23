// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files that a part of a profile names: how many there are, and the first of them, no more than a bound.

use serde_json::{Map, Value, json};

/// How many files a part of a profile names, at most.
pub const LISTED: usize = 100;

/// Holds how many files a part of a profile counts, and the paths of the first of them in their order, [`LISTED`] at most.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    total: u64,
    files: Vec<String>,
}

impl Listed {
    /// Returns the part that counts every path of `files`, and names the first [`LISTED`] of them, in the order they are given in.
    #[must_use]
    pub fn of(files: &[String]) -> Self {
        Self {
            total: u64::try_from(files.len()).unwrap_or(u64::MAX),
            files: files.iter().take(LISTED).cloned().collect(),
        }
    }

    /// Returns the part as a profile carried it, or `None` when it does not hold together: more than [`LISTED`] paths, more paths than `total`, or fewer where `total` is no more than [`LISTED`].
    pub(crate) fn read(total: u64, files: Vec<String>) -> Option<Self> {
        let named = u64::try_from(files.len()).ok()?;
        let bound = u64::try_from(LISTED).ok()?;
        (named == total.min(bound)).then_some(Self { total, files })
    }

    /// Returns how many files the part counts.
    #[must_use]
    pub const fn total(&self) -> u64 {
        self.total
    }

    /// Returns the paths that the part names: the first of those it counts, in their order.
    #[must_use]
    pub fn files(&self) -> &[String] {
        &self.files
    }

    /// Returns whether the part counts more files than it names.
    #[must_use]
    pub fn truncated(&self) -> bool {
        u64::try_from(self.files.len()).is_ok_and(|named| named < self.total)
    }

    /// Returns the part as a JSON value: how many it counts under `counted`, then `files` and `truncated`.
    pub(crate) fn value(&self, counted: &str) -> Value {
        let mut fields = Map::new();
        fields.insert(counted.to_owned(), json!(self.total));
        fields.insert("files".to_owned(), json!(self.files));
        fields.insert("truncated".to_owned(), json!(self.truncated()));
        Value::Object(fields)
    }
}
