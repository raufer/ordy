// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a file makes at its top level whatever the order, by its definitions, its assignments and a star import: whether `from a.b import c` may take the name `c` from the file of `a.b` (2.24 of `docs/spec/graph.md`). A name that an import binds is asked on each order, in `sure.rs`.

use std::collections::BTreeSet;

use facts::{Facts, Guard, Within};

use super::statement::Statement;
use crate::edge::Loads;

/// The name of the function by which a module answers for a name that it
/// does not bind.
const GETATTR: &str = "__getattr__";

/// What one file makes at its top level.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Makes<'given> {
    /// The names that the file binds at its top level, outside the body
    /// of an `if TYPE_CHECKING:`, by a definition or by an assignment.
    binds: BTreeSet<&'given str>,
    /// Whether a star import of the file stands at import.
    star: bool,
}

impl<'given> Makes<'given> {
    /// Returns what the file of `facts`, whose imports are `statements`,
    /// makes whatever the order: the names that its definitions and its
    /// assignments bind at its top level, outside the body of an `if
    /// TYPE_CHECKING:`, and whether a star import of it stands at import.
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
        let star = |statement: &Statement<'_>| statement.star && statement.loads == Loads::AtImport;
        Self {
            binds: defined.map(|definition| definition.name.as_str()).collect(),
            star: statements.iter().any(star),
        }
    }

    /// Returns whether the file makes the name `name` at its top level
    /// whatever the order: it binds the name by a definition or by an
    /// assignment, or holds a star import that stands at import, or
    /// binds `__getattr__`.
    pub(super) fn defines(&self, name: &str) -> bool {
        self.star || self.binds.contains(GETATTR) || self.binds.contains(name)
    }
}
