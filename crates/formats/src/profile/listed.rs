// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files, or the items, that a part of a profile names: how many there are in all, and the first of them, no more than a bound.

use std::collections::BTreeSet;

use serde_json::{Map, Value, json};

/// How many files a part of a profile names, at most.
pub const LISTED: usize = 100;

/// Holds how many files a part of a profile counts, and the paths of the first of them in the order of their paths, [`LISTED`] at most.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    total: u64,
    files: Vec<String>,
}

impl Listed {
    /// Returns the part that counts each path of `files` once, and names the first [`LISTED`] of them in the order of the paths, whatever order they are given in.
    #[must_use]
    pub fn of(files: &[String]) -> Self {
        let ordered: BTreeSet<&String> = files.iter().collect();
        Self {
            total: u64::try_from(ordered.len()).unwrap_or(u64::MAX),
            files: ordered.into_iter().take(LISTED).cloned().collect(),
        }
    }

    /// Returns the part as a profile carried it, or `None` when it does not hold together.
    ///
    /// It holds together when it names exactly its first paths, `count` of
    /// them, the lesser of `total` and [`LISTED`]; and when no path is
    /// empty and each comes after the one before it, so that none is named
    /// twice. Whether it is truncated follows from the two numbers, and a
    /// reader holds what the profile says of it to [`Listed::truncated`].
    pub(crate) fn read(count: u64, total: u64, files: Vec<String>) -> Option<Self> {
        let named = u64::try_from(files.len()).ok()?;
        let bound = u64::try_from(LISTED).ok()?;
        let ordered = files
            .iter()
            .zip(files.iter().skip(1))
            .all(|(before, after)| before < after);
        let held = named == count
            && count == total.min(bound)
            && ordered
            && files.iter().all(|path| !path.is_empty());
        held.then_some(Self { total, files })
    }

    /// Returns how many files the part counts in all.
    #[must_use]
    pub const fn total(&self) -> u64 {
        self.total
    }

    /// Returns the paths that the part names: the first of those it counts, in the order of their paths.
    #[must_use]
    pub fn files(&self) -> &[String] {
        &self.files
    }

    /// Returns how many paths the part names.
    #[must_use]
    pub fn count(&self) -> u64 {
        u64::try_from(self.files.len()).unwrap_or(u64::MAX)
    }

    /// Returns whether the part counts more files than it names.
    #[must_use]
    pub fn truncated(&self) -> bool {
        self.count() < self.total
    }

    /// Returns the part as a JSON value: `count`, `total`, `truncated` and `files`.
    pub(crate) fn value(&self) -> Value {
        let mut fields = Map::new();
        fields.insert("count".to_owned(), json!(self.count()));
        fields.insert("total".to_owned(), json!(self.total));
        fields.insert("truncated".to_owned(), json!(self.truncated()));
        fields.insert("files".to_owned(), json!(self.files));
        Value::Object(fields)
    }
}

/// Holds how many items a part of a profile counts, and the first of them in the part's own order, [`LISTED`] at most: the roots in their order, the roots dropped and the projects passed over in the order of their files' paths, the external packages from the one that the most statements name. It keeps the order in which it is given its items, as a [`Listed`] does not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bounded<T> {
    total: u64,
    items: Vec<T>,
}

impl<T> Bounded<T> {
    /// Returns the part that counts each of `items`, given in the part's order, each once, and names the first [`LISTED`] of them.
    #[must_use]
    pub fn of(items: Vec<T>) -> Self {
        let total = u64::try_from(items.len()).unwrap_or(u64::MAX);
        Self {
            total,
            items: items.into_iter().take(LISTED).collect(),
        }
    }

    /// Returns the part as a profile carried it, or `None` where it does not name exactly its first `count` items, the lesser of `total` and [`LISTED`].
    pub(crate) fn read(count: u64, total: u64, items: Vec<T>) -> Option<Self> {
        let named = u64::try_from(items.len()).ok()?;
        let bound = u64::try_from(LISTED).ok()?;
        (named == count && count == total.min(bound)).then_some(Self { total, items })
    }

    /// Returns how many items the part counts in all.
    #[must_use]
    pub const fn total(&self) -> u64 {
        self.total
    }

    /// Returns the items that the part names: the first of those it counts, in its order.
    #[must_use]
    pub fn items(&self) -> &[T] {
        &self.items
    }

    /// Returns how many items the part names.
    #[must_use]
    pub fn count(&self) -> u64 {
        u64::try_from(self.items.len()).unwrap_or(u64::MAX)
    }

    /// Returns whether the part counts more items than it names.
    #[must_use]
    pub fn truncated(&self) -> bool {
        self.count() < self.total
    }

    /// Returns the part as a JSON value: `count`, `total`, `truncated`, and the items under `key`, each as `item` writes it.
    pub(crate) fn value(&self, key: &str, item: impl Fn(&T) -> Value) -> Value {
        let mut fields = Map::new();
        fields.insert("count".to_owned(), json!(self.count()));
        fields.insert("total".to_owned(), json!(self.total));
        fields.insert("truncated".to_owned(), json!(self.truncated()));
        fields.insert(
            key.to_owned(),
            Value::Array(self.items.iter().map(item).collect()),
        );
        Value::Object(fields)
    }
}
