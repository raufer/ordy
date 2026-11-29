// SPDX-License-Identifier: MIT OR Apache-2.0
//! A tree's entries by their paths: what stands at a place, and which
//! places are folders.

use std::collections::BTreeMap;
use std::collections::btree_map::Range;
use std::ops::Bound;

use crate::tree::entry::{Entry, Stands};

/// Holds a tree's entries by their paths, in the order of the paths.
pub(super) struct Listing<'tree> {
    /// What stands at each path.
    by_path: BTreeMap<&'tree [u8], &'tree Stands>,
}

impl<'tree> Listing<'tree> {
    /// Returns the listing of `entries`, in whatever order they are given.
    pub(super) fn of(entries: &'tree [Entry]) -> Self {
        let placed = |entry: &'tree Entry| (entry.path.as_bytes(), &entry.stands);
        Self {
            by_path: entries.iter().map(placed).collect(),
        }
    }

    /// Returns how many entries the tree lists.
    pub(super) fn len(&self) -> usize {
        self.by_path.len()
    }

    /// Returns the entry at `place`, by its own path and what stands
    /// there.
    pub(super) fn at(&self, place: &[u8]) -> Option<(&'tree [u8], &'tree Stands)> {
        let (path, stands) = self.by_path.get_key_value(place)?;
        Some((*path, *stands))
    }

    /// Returns the entries under `folder`, in the order of their paths;
    /// under the top, whose path is empty, every entry.
    pub(super) fn under(&self, folder: &[u8]) -> Range<'_, &'tree [u8], &'tree Stands> {
        if folder.is_empty() {
            return self.by_path.range::<[u8], _>(..);
        }
        // Every path under a folder opens with the folder and `/`, and
        // those stand together, before any path that opens with the
        // folder and the byte after `/`.
        let first = [folder, b"/"].concat();
        let past = [folder, b"0"].concat();
        let within = (
            Bound::Included(first.as_slice()),
            Bound::Excluded(past.as_slice()),
        );
        self.by_path.range::<[u8], _>(within)
    }

    /// Returns the folder at `place`, as the bytes of a path that the
    /// listing holds, where an entry stands under the place.
    pub(super) fn folder(&self, place: &[u8]) -> Option<&'tree [u8]> {
        let (path, _) = self.under(place).next()?;
        path.get(..place.len())
    }
}

/// Returns the folder in which `path` stands; the top's path is empty.
pub(super) fn above(path: &[u8]) -> &[u8] {
    let slash = path.iter().rposition(|byte| *byte == b'/');
    slash
        .and_then(|slash| path.get(..slash))
        .unwrap_or_default()
}

/// Returns whether `place` is `folder` or stands under it; everything
/// stands under the top.
pub(super) fn inside(folder: &[u8], place: &[u8]) -> bool {
    let under = |rest: &[u8]| rest.is_empty() || rest.starts_with(b"/");
    folder.is_empty() || place.strip_prefix(folder).is_some_and(under)
}
