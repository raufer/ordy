// SPDX-License-Identifier: MIT OR Apache-2.0
//! Finds where a name that an import binds is used by code that runs while
//! its module loads, as Python 3.15 runs it.
//!
//! The statements say which of their expressions run where they stand
//! (`statements.rs`); this file goes through one such expression. What
//! runs with it: every part of it, a list, a set or a dict comprehension
//! and an f-string or a t-string among them, the defaults of a `lambda`,
//! and the first iterable of a generator expression. What does not: the
//! body of a `lambda`, the rest of a generator expression and an
//! annotation; a type parameter and the value of a `type` alias are no
//! part of such an expression, and no statement gives them to this file. A
//! name is used where it is read: where it is bound again or deleted, it
//! is not.

use ruff_python_ast::visitor::{Visitor, walk_expr};
use ruff_python_ast::{Comprehension, Expr, ExprContext};

use super::statements::Walk;

impl<'a> Walk<'a> {
    /// Takes a reading of `name` at `offset`, by code that runs while the
    /// module loads: each import read so far that binds the name, outside
    /// every function, keeps the first such place after its statement. A
    /// name that a comprehension around the reading binds for itself is
    /// that comprehension's own.
    pub(super) fn used(&mut self, name: &str, offset: usize) {
        if self.own.contains(&name) {
            return;
        }
        let Some(imports) = self.bound.get(name) else {
            return;
        };
        let place = self.lines.place(offset);
        for at in imports {
            if let Some(import) = self.found.imports.get_mut(*at) {
                let first = import
                    .used_while_loading
                    .map_or(place, |first| first.min(place));
                import.used_while_loading = Some(first);
            }
        }
    }

    /// Reads a list, a set or a dict comprehension, which runs where it
    /// stands: its first iterable as the code around it, and the rest with
    /// the names that its `for` clauses bind as its own.
    fn comprehension(&mut self, generators: &'a [Comprehension], elements: [Option<&'a Expr>; 2]) {
        if let Some(first) = generators.first() {
            self.visit_expr(&first.iter);
        }
        let outside = self.own.len();
        for generator in generators {
            targets(&generator.target, &mut self.own);
        }
        for element in elements.into_iter().flatten() {
            self.visit_expr(element);
        }
        for (at, generator) in generators.iter().enumerate() {
            if at > 0 {
                self.visit_expr(&generator.iter);
            }
            self.visit_expr(&generator.target);
            for condition in &generator.ifs {
                self.visit_expr(condition);
            }
        }
        self.own.truncate(outside);
    }
}

/// Adds to `names` each name that a `for` clause's `target` binds.
fn targets<'a>(target: &'a Expr, names: &mut Vec<&'a str>) {
    if let Expr::Name(name) = target {
        names.push(name.id.as_str());
    } else if let Expr::Tuple(tuple) = target {
        for element in &tuple.elts {
            targets(element, names);
        }
    } else if let Expr::List(list) = target {
        for element in &list.elts {
            targets(element, names);
        }
    } else if let Expr::Starred(starred) = target {
        targets(&starred.value, names);
    }
}

impl<'a> Visitor<'a> for Walk<'a> {
    fn visit_expr(&mut self, expression: &'a Expr) {
        if let Expr::Name(name) = expression {
            if matches!(name.ctx, ExprContext::Load) {
                self.used(name.id.as_str(), name.range.start().to_usize());
            }
        } else if let Expr::Lambda(lambda) = expression {
            if let Some(parameters) = &lambda.parameters {
                self.visit_parameters(parameters);
            }
        } else if let Expr::Generator(generator) = expression {
            if let Some(first) = generator.generators.first() {
                self.visit_expr(&first.iter);
            }
        } else if let Expr::ListComp(list) = expression {
            self.comprehension(&list.generators, [Some(&list.elt), None]);
        } else if let Expr::SetComp(set) = expression {
            self.comprehension(&set.generators, [Some(&set.elt), None]);
        } else if let Expr::DictComp(dict) = expression {
            self.comprehension(&dict.generators, [dict.key.as_deref(), Some(&dict.value)]);
        } else {
            walk_expr(self, expression);
        }
    }

    /// An annotation is read when it is asked for, and not while the module
    /// loads, with `from __future__ import annotations` or without.
    fn visit_annotation(&mut self, _annotation: &'a Expr) {}
}
