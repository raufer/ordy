// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a file makes at its top level: whether `from a.b import c` may take the name `c` from the file of `a.b` (2.24 of `docs/spec/graph.md`).

use std::collections::BTreeSet;

use facts::{Facts, Guard, Within};

/// The name of the function by which a module answers for a name that it
/// does not bind.
const GETATTR: &str = "__getattr__";

/// What a file's imports make: each name that one binds at the top level,
/// other than one that names the module of that name in the file's own
/// package, and whether a star import of the file stands at import.
pub(super) type Bound<'given> = (Vec<&'given str>, bool);

/// What one file makes at its top level.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Makes<'given> {
    /// The names that the file binds at its top level, outside the body
    /// of an `if TYPE_CHECKING:`: by a definition, by an assignment, or
    /// by an import other than one that names the module of that name in
    /// the file's own package.
    binds: BTreeSet<&'given str>,
    /// Whether a star import of the file stands at import.
    star: bool,
}

impl<'given> Makes<'given> {
    /// Returns what the file of `facts` makes by its definitions and its
    /// assignments alone: the names that they bind at its top level,
    /// outside the body of an `if TYPE_CHECKING:`.
    pub(super) fn defined(facts: &'given Facts) -> Self {
        let outside = |innermost: Option<u32>| {
            !facts.within(innermost).iter().any(|around| {
                matches!(around, Within::Body(_) | Within::Guard(Guard::TypeChecking))
            })
        };
        let defined = facts
            .definitions
            .iter()
            .filter(|definition| outside(definition.within));
        Self {
            binds: defined.map(|definition| definition.name.as_str()).collect(),
            star: false,
        }
    }

    /// Adds `bound`, what the file's imports make, to what it makes.
    pub(super) fn bind(&mut self, bound: Bound<'given>) {
        self.binds.extend(bound.0);
        self.star = bound.1;
    }

    /// Returns whether the file may make the name `name` at its top
    /// level: it binds the name, or holds a star import that stands at
    /// import, or binds `__getattr__`.
    pub(super) fn may_make(&self, name: &str) -> bool {
        self.star || self.binds.contains(GETATTR) || self.binds.contains(name)
    }
}
