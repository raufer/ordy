// SPDX-License-Identifier: MIT OR Apache-2.0
//! The modules that a file lists as lazy, read from the statements that set its `__lazy_modules__` (2.6 of `docs/spec/graph.md`).

use facts::{Change, Facts, Place};

/// The names that a file's `__lazy_modules__` surely holds, each with the
/// place of the statement that writes it.
///
/// The list is read only where the text decides it: where each statement
/// that changes it stands in no guard, the first sets it or extends it,
/// and every later one extends it, so that the list only grows and a name
/// once written stays. Where a statement is guarded, removes a name,
/// deletes the list or sets it again, the file's text does not say what
/// the list holds when an import runs, and no name is read as lazy.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct LazyModules<'given> {
    /// Each name written, with where its statement starts.
    names: Vec<(&'given str, Place)>,
}

impl<'given> LazyModules<'given> {
    /// Returns the modules that the file of `facts` lists as lazy.
    pub(super) fn of(facts: &'given Facts) -> Self {
        let grows = facts.lazy_modules.iter().enumerate().all(|(at, list)| {
            list.guards.is_empty()
                && match list.change {
                    Change::Sets => at == 0,
                    Change::Extends => true,
                    Change::Removes | Change::Deletes => false,
                }
        });
        let names = facts
            .lazy_modules
            .iter()
            .filter(|_| grows)
            .flat_map(|list| list.names.iter().map(|name| (name.as_str(), list.place)))
            .collect();
        Self { names }
    }

    /// Returns whether the list holds the module `name` where a statement
    /// at `place` runs: a statement that stands before it writes the name.
    pub(super) fn holds(&self, name: &str, place: Place) -> bool {
        let before = |written: &Place| (written.line, written.column) < (place.line, place.column);
        self.names
            .iter()
            .any(|(held, written)| *held == name && before(written))
    }
}
