// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads what a statement defines: the name of a `class` or a `def`, and
//! each name that an assignment binds.

use facts::{Defined, Definition};
use ruff_python_ast::{Expr, Identifier};

use super::statements::Walk;

impl Walk<'_> {
    /// Keeps the definition of `name` by a `class` or a `def` statement, at
    /// the place where the name is written.
    pub(super) fn defines(&mut self, defined: Defined, name: &Identifier) {
        self.defined(defined, name.id.as_str(), name.range.start().to_usize());
    }

    /// Keeps a definition of each name that an assignment to `target`
    /// binds: a name, and each name of a tuple, a list or a starred target.
    /// An attribute and a subscript bind no name.
    pub(super) fn binds(&mut self, target: &Expr) {
        if let Expr::Name(name) = target {
            self.defined(
                Defined::Assignment,
                name.id.as_str(),
                name.range.start().to_usize(),
            );
        } else if let Expr::Tuple(tuple) = target {
            for element in &tuple.elts {
                self.binds(element);
            }
        } else if let Expr::List(list) = target {
            for element in &list.elts {
                self.binds(element);
            }
        } else if let Expr::Starred(starred) = target {
            self.binds(&starred.value);
        }
    }

    /// Keeps one definition of `name`, written at `offset`, in the bodies
    /// and guards around its statement. A name that the parser made up for
    /// a place that the grammar refuses is none.
    fn defined(&mut self, defined: Defined, name: &str, offset: usize) {
        if name.is_empty() {
            return;
        }
        self.found.definitions.push(Definition {
            defined,
            name: name.to_owned(),
            place: self.lines.place(offset),
            within: self.within.clone(),
        });
    }
}
