// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a file makes at its top level, and what it loads at import: whether `from a.b import c` may take the name `c` from a file of `a.b` and never load `a.b.c` (2.24 of `docs/spec/graph.md`).

use std::collections::BTreeSet;

use facts::{Facts, Guard, Within};

use super::statement::Statement;
use crate::edge::Loads;

/// The name of the function by which a module answers for a name that it
/// does not bind.
const GETATTR: &str = "__getattr__";

/// What a file's imports make: each name that one binds at the top level,
/// and whether a star import of the file stands at import.
pub(super) type Bound<'given> = (Vec<&'given str>, bool);

/// What one file makes at its top level, and what it loads at import.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Makes<'given> {
    /// The names that the file binds at its top level, outside the body
    /// of an `if TYPE_CHECKING:`: by a definition, by an assignment, or
    /// by an import other than one that names the module of that name in
    /// the file's own package.
    binds: BTreeSet<&'given str>,
    /// Whether a star import of the file stands at import.
    star: bool,
    /// The files that a statement of its own that stands at import names,
    /// or loads on the way.
    loaded: BTreeSet<usize>,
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
            loaded: BTreeSet::new(),
        }
    }

    /// Returns what a file's imports make, where `statements` are its
    /// imports as read, each with the files that it names when it is read
    /// alone, and `own` gives the files of the module of a name in the
    /// file's own package: each name that an import binds at the top
    /// level, unless it names one of those files; and whether a star
    /// import of the file stands at import.
    pub(super) fn bound(
        statements: &[(&Statement<'given>, Vec<usize>)],
        own: &mut dyn FnMut(&str) -> Vec<usize>,
    ) -> Bound<'given> {
        let mut names = Vec::new();
        for (statement, named) in statements {
            let bound = statement
                .binds
                .filter(|_| !statement.in_a_body && statement.loads != Loads::ForTypes);
            let Some(bound) = bound else {
                continue;
            };
            let module = own(bound);
            if !named.iter().any(|file| module.contains(file)) {
                names.push(bound);
            }
        }
        let star = statements
            .iter()
            .any(|(statement, _)| statement.star && statement.loads == Loads::AtImport);
        (names, star)
    }

    /// Adds `bound`, what the file's imports make, to what it makes.
    pub(super) fn bind(&mut self, bound: Bound<'given>) {
        self.binds.extend(bound.0);
        self.star = bound.1;
    }

    /// Keeps `loaded` as the files that a statement of the file that
    /// stands at import names, or loads on the way.
    pub(super) fn load(&mut self, loaded: BTreeSet<usize>) {
        self.loaded = loaded;
    }

    /// Returns whether the file may make the name `name` at its top
    /// level: it binds the name, or holds a star import that stands at
    /// import, or binds `__getattr__`.
    pub(super) fn may_make(&self, name: &str) -> bool {
        self.star || self.binds.contains(GETATTR) || self.binds.contains(name)
    }

    /// Returns whether the file may make the name `name` without loading
    /// the file `module`: no statement of its own that stands at import
    /// names that file or loads it on the way.
    pub(super) fn may_make_without(&self, name: &str, module: usize) -> bool {
        !self.loaded.contains(&module) && self.may_make(name)
    }
}
