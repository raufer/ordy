// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a file makes at its top level, and what it loads at import: whether `from a.b import c` may take the name `c` from the file of `a.b` and never load `a.b.c` (2.24 of `docs/spec/graph.md`).

use std::collections::BTreeSet;

use facts::{Facts, Guard, Within};

use super::statement::Statement;
use crate::edge::Loads;

/// The name of the function by which a module answers for a name that it
/// does not bind.
const GETATTR: &str = "__getattr__";

/// What one file makes at its top level, and what it loads at import.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Makes<'given> {
    /// The names that a definition or an assignment binds at its top
    /// level, outside the body of an `if TYPE_CHECKING:`.
    defined: BTreeSet<&'given str>,
    /// The names that an import binds there, each with the file that its
    /// statement names, if any.
    imported: Vec<(&'given str, Option<usize>)>,
    /// Whether a star import of the file stands at import.
    star: bool,
    /// The files that a statement of its own that stands at import names,
    /// or loads on the way.
    loaded: BTreeSet<usize>,
}

impl<'given> Makes<'given> {
    /// Returns what the file of `facts` makes, where `statements` are its
    /// imports as read.
    pub(super) fn of(facts: &'given Facts, statements: &[Statement<'given>]) -> Self {
        let outside = |innermost: Option<u32>| {
            !facts.within(innermost).iter().any(|around| {
                matches!(around, Within::Body(_) | Within::Guard(Guard::TypeChecking))
            })
        };
        let defined = facts
            .definitions
            .iter()
            .filter(|definition| outside(definition.within))
            .map(|definition| definition.name.as_str())
            .collect();
        let imported = statements
            .iter()
            .filter(|statement| !statement.in_a_body && statement.loads != Loads::ForTypes)
            .filter_map(|statement| Some((statement.binds?, statement.names)))
            .collect();
        let at_import = || {
            statements
                .iter()
                .filter(|statement| statement.loads == Loads::AtImport)
        };
        Self {
            defined,
            imported,
            star: at_import().any(|statement| statement.star),
            loaded: at_import().flat_map(Statement::loaded).collect(),
        }
    }

    /// Returns whether the file binds `name` at its top level: by a
    /// definition or an assignment, or by an import other than one that
    /// names the file `other_than`.
    fn binds(&self, name: &str, other_than: Option<usize>) -> bool {
        self.defined.contains(name)
            || self.imported.iter().any(|(bound, names)| {
                *bound == name && (other_than.is_none() || *names != other_than)
            })
    }

    /// Returns whether the file may make the name `name` without loading
    /// the file `module`, which `name` names in the file's package: it
    /// binds the name otherwise than by importing that file, or holds a
    /// star import, or binds `__getattr__`; and no statement of its own
    /// that stands at import names that file or loads it on the way.
    pub(super) fn may_make(&self, name: &str, module: usize) -> bool {
        !self.loaded.contains(&module)
            && (self.star || self.binds(GETATTR, None) || self.binds(name, Some(module)))
    }
}
