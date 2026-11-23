// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads what a statement defines: the name of a `class` or a `def`, and
//! each name that an assignment binds, at the top level of the module or in
//! a class body. A name that the body of a function or a method binds is
//! the function's own, and no definition.

use facts::{Defined, Definition};
use ruff_python_ast::{Expr, Identifier};

use super::shape::bound;
use super::statements::Walk;

impl Walk<'_> {
    /// Keeps the definition of `name` by a `class` or a `def` statement, at
    /// the place where the name is written.
    pub(super) fn defines(&mut self, defined: Defined, name: &Identifier) {
        self.defined(defined, name.id.as_str(), name.range.start().to_usize());
    }

    /// Keeps a definition of each name that an assignment to `target`
    /// binds: a name, and each name of a tuple, a list or a starred target.
    /// An attribute and an item bind no name.
    pub(super) fn binds(&mut self, target: &Expr) {
        let mut names = Vec::new();
        bound(target, &mut names);
        for name in names {
            self.defined(
                Defined::Assignment,
                name.id.as_str(),
                name.range.start().to_usize(),
            );
        }
    }

    /// Keeps one definition of `name`, written at `offset`, with what its
    /// statement stands in, where that is no function. A name that the
    /// parser made up for a place that the grammar refuses is none.
    fn defined(&mut self, defined: Defined, name: &str, offset: usize) {
        if name.is_empty() || self.functions > 0 {
            return;
        }
        let within = self.stands();
        self.found.definitions.push(Definition {
            defined,
            name: name.to_owned(),
            place: self.lines.place(offset),
            within,
        });
    }
}
