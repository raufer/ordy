// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a file makes at its top level whatever the order, by its definitions, its assignments, a star import and a `__getattr__` that it binds: whether `from a.b import c` may take the name `c` from the file of `a.b` (2.24 of `docs/spec/graph.md`). Any other name that an import binds is asked on each order, in `sure.rs`, which also asks here by which line of the file a name may be made.

use std::collections::BTreeMap;

use facts::{Facts, Guard, Within};

use super::statement::Statement;
use crate::edge::Loads;

/// The name of the function by which a module answers for a name that it
/// does not bind.
pub(super) const GETATTR: &str = "__getattr__";

/// What one file makes at its top level.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Makes<'given> {
    /// The names that the file binds at its top level, outside the body
    /// of an `if TYPE_CHECKING:`, by a definition or by an assignment,
    /// each with the first line on which it binds it.
    binds: BTreeMap<&'given str, u32>,
    /// The first line on which a star import of the file that stands at
    /// import starts, where it holds one.
    star: Option<u32>,
    /// Whether an import of the file binds `__getattr__` at its top
    /// level, lazy or not: the file then answers for every name, as
    /// where it defines that function.
    imports_getattr: bool,
}

impl<'given> Makes<'given> {
    /// Returns what the file of `facts`, whose imports are `statements`,
    /// makes whatever the order: the names that its definitions and its
    /// assignments bind at its top level, outside the body of an `if
    /// TYPE_CHECKING:`, and its star imports that stand at import, each
    /// by its first line; and whether an import of it binds
    /// `__getattr__` there.
    pub(super) fn of(facts: &'given Facts, statements: &[Statement<'_>]) -> Self {
        let outside = |innermost: Option<u32>| {
            !facts.within(innermost).iter().any(|around| {
                matches!(around, Within::Body(_) | Within::Guard(Guard::TypeChecking))
            })
        };
        let defined = facts
            .definitions
            .iter()
            .filter(|definition| outside(definition.within));
        let mut binds: BTreeMap<&'given str, u32> = BTreeMap::new();
        for definition in defined {
            let line = definition.place.line.get();
            let first = binds.entry(definition.name.as_str()).or_insert(line);
            *first = line.min(*first);
        }
        let star =
            |statement: &&Statement<'_>| statement.star && statement.loads == Loads::AtImport;
        let starred = statements.iter().filter(star);
        let getattr = |statement: &Statement<'_>| statement.makes() == Some(GETATTR);
        Self {
            binds,
            star: starred.map(|statement| statement.at.0).min(),
            imports_getattr: statements.iter().any(getattr),
        }
    }

    /// Returns whether the file makes the name `name` at its top level
    /// whatever the order: it binds the name by a definition or by an
    /// assignment, or holds a star import that stands at import, or
    /// binds `__getattr__`, by one of those or by an import.
    pub(super) fn defines(&self, name: &str) -> bool {
        let answers = self.imports_getattr || self.binds.contains_key(GETATTR);
        self.star.is_some() || answers || self.binds.contains_key(name)
    }

    /// Returns whether the file makes the name `name` by the line
    /// `line`, on a line above it or on that line: by a definition or an
    /// assignment of the name or of `__getattr__`, or by a star import
    /// that stands at import. The imports that bind either name are
    /// asked in `sure.rs`, which leaves out the statement that asks.
    pub(super) fn defines_by(&self, name: &str, line: u32) -> bool {
        let by = |first: Option<&u32>| first.is_some_and(|first| *first <= line);
        by(self.star.as_ref()) || by(self.binds.get(GETATTR)) || by(self.binds.get(name))
    }
}
