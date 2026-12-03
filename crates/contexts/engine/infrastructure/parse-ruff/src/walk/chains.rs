// SPDX-License-Identifier: MIT OR Apache-2.0
//! Keeps each attribute chain, `a.b.c`, written whole on a name that an
//! import of the file binds, anywhere in the file: `import a` binds `a`,
//! and `a.c.f()` runs the module `a.c` where anything loaded it, though no
//! import of the file names it.
//!
//! A chain is the outermost attribute of a run of attributes that stands on
//! a plain name, in any context: read, assigned or deleted. Where the run
//! stands on anything else, a call or an item, the chains inside that are
//! kept in their turn: `a.b().c` keeps `a.b`. The names that the imports
//! bind are read before the statements, from every import at any depth,
//! as `facts::Import::binds` gives them, so that a chain written before its
//! import is kept too. What the name refers to where the chain stands is
//! not followed, and a chain on a name that something else binds as well
//! is kept.
//!
//! A chain is kept once for each text in each innermost enclosure, at the
//! place where it is first written there, as a string is (`strings.rs`).

use facts::Chain;
use ruff_python_ast::{Expr, ExprAttribute, ExprName};

use super::shape::{Shape, shape};
use super::statements::Walk;

/// Returns the plain name that `expression` is, or that the run of
/// attributes that it is stands on, with the names of the attributes from
/// the outermost in; or, where the run stands on anything else, that.
fn root(expression: &Expr) -> Result<(&ExprName, Vec<&str>), &Expr> {
    let mut attributes = Vec::new();
    let mut at = expression;
    loop {
        match shape(at) {
            Shape::Attribute(attribute) => {
                attributes.push(attribute.attr.id.as_str());
                at = &attribute.value;
            }
            Shape::Name(name) => return Ok((name, attributes)),
            Shape::Item(_)
            | Shape::Call(_)
            | Shape::Text(_)
            | Shape::Several(_)
            | Shape::Set(_)
            | Shape::Starred(_)
            | Shape::Joined(_)
            | Shape::Other => return Err(at),
        }
    }
}

/// Returns `expression` as written where it is a plain name or a run of
/// attributes on one: `pytest.mark.usefixtures`.
pub(super) fn plain(expression: &Expr) -> Option<String> {
    let (name, attributes) = root(expression).ok()?;
    let mut text = name.id.as_str().to_owned();
    for attribute in attributes.iter().rev() {
        text.push('.');
        text.push_str(attribute);
    }
    Some(text)
}

impl<'a> Walk<'a> {
    /// Keeps the chain that `attribute` writes where it stands on a name
    /// that an import binds, and returns what the run of attributes stands
    /// on where that is no plain name, to be looked at in its turn.
    pub(super) fn chain(&mut self, attribute: &'a ExprAttribute) -> Option<&'a Expr> {
        // The head is found first, with nothing allocated: most chains stand
        // on a name that no import binds, `self` among them. The text is
        // then spelled in a buffer kept from one chain to the next, and
        // copied only where it is kept.
        let mut parts = std::mem::take(&mut self.parts);
        parts.clear();
        parts.push(attribute.attr.id.as_str());
        let mut at: &'a Expr = &attribute.value;
        while let Expr::Attribute(inner) = at {
            parts.push(inner.attr.id.as_str());
            at = &inner.value;
        }
        let Expr::Name(head) = at else {
            self.parts = parts;
            return Some(at);
        };
        if self
            .imported
            .binary_search_by(|name| name.as_str().cmp(head.id.as_str()))
            .is_err()
        {
            self.parts = parts;
            return None;
        }
        let mut text = std::mem::take(&mut self.spelling);
        text.clear();
        text.push_str(head.id.as_str());
        for part in parts.iter().rev() {
            text.push('.');
            text.push_str(part);
        }
        self.parts = parts;
        let within = self.stands();
        if self.kept_chains.first(&text, within, &self.found.chains) {
            self.found.chains.push(Chain {
                text: text.clone(),
                place: self.lines.place(attribute.range.start().to_usize()),
                within,
            });
        }
        self.spelling = text;
        None
    }
}
