// SPDX-License-Identifier: MIT OR Apache-2.0
//! The names that the comprehensions being read bind for themselves: a use
//! of such a name inside its comprehension is the comprehension's own, and
//! no use of an import of the same name.

use std::collections::BTreeMap;

/// Holds the names that the comprehensions being read bind, in the order
/// that the comprehensions open, and how many of them each name is seen
/// through.
#[derive(Default)]
pub(super) struct Own<'a> {
    /// Each name, a comprehension's after those of the ones around it.
    names: Vec<&'a str>,
    /// For each name, how many comprehensions that bind it are seen from
    /// the expression being read.
    seen: BTreeMap<&'a str, usize>,
}

impl<'a> Own<'a> {
    /// Returns how many names are held.
    pub(super) const fn len(&self) -> usize {
        self.names.len()
    }

    /// Adds `name`, seen.
    pub(super) fn add(&mut self, name: &'a str) {
        self.names.push(name);
        *self.seen.entry(name).or_default() += 1;
    }

    /// Returns whether a comprehension that is seen binds `name`.
    pub(super) fn holds(&self, name: &str) -> bool {
        self.seen.get(name).is_some_and(|seen| *seen > 0)
    }

    /// Makes the names from `from` up to `to` seen again.
    pub(super) fn show(&mut self, from: usize, to: usize) {
        for name in self.names.get(from..to).unwrap_or_default() {
            *self.seen.entry(name).or_default() += 1;
        }
    }

    /// Makes the names from `from` up to `to` not seen: the first iterable
    /// of a comprehension is read where the comprehension stands, before
    /// its own names exist.
    pub(super) fn hide(&mut self, from: usize, to: usize) {
        for name in self.names.get(from..to).unwrap_or_default() {
            if let Some(seen) = self.seen.get_mut(name) {
                *seen = seen.saturating_sub(1);
            }
        }
    }

    /// Forgets the names from `from` on: their comprehension is read.
    pub(super) fn leave(&mut self, from: usize) {
        self.hide(from, self.names.len());
        self.names.truncate(from);
    }
}
