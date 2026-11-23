// SPDX-License-Identifier: MIT OR Apache-2.0
//! Names the body of a `def` and the guard of a branch of an `if`, from the
//! text alone.

use facts::{Body, Guard, Within};
use ruff_python_ast::{Expr, Identifier};

use super::statements::Walk;

/// The name whose `if` guards what is read for types only.
pub(super) const TYPE_CHECKING: &str = "TYPE_CHECKING";

impl Walk<'_> {
    /// Returns the body of the `def` named `name`: a method's where the
    /// nearest body around the statement is a class's, with or without
    /// guards between them, and a function's otherwise.
    pub(super) fn body_of(&self, name: &Identifier) -> Body {
        let name = name.id.to_string();
        let nearest = self.within.iter().rev().find_map(|within| match within {
            Within::Body(body) => Some(body),
            Within::Guard(_) => None,
        });
        match nearest {
            Some(Body::Class { .. }) => Body::Method { name },
            Some(Body::Function { .. } | Body::Method { .. }) | None => Body::Function { name },
        }
    }

    /// Returns the guard of a branch of an `if` or an `elif` whose test is
    /// `test`: [`Guard::TypeChecking`] where the test is, whole, one of
    /// three spellings, and [`Guard::If`] otherwise.
    ///
    /// The three: the name `TYPE_CHECKING`; an attribute of that name of
    /// any expression, as `typing.TYPE_CHECKING` and `t.TYPE_CHECKING` are;
    /// and a name that an import statement written earlier in the file
    /// binds to `TYPE_CHECKING` with `as`, whatever module it names. No
    /// other test is read so: not `not TYPE_CHECKING`, whose `else` runs,
    /// nor a comparison, a call, `and` or `or` with it, a name that an
    /// assignment gives its value, nor a constant such as `False`.
    pub(super) fn tested(&self, test: &Expr) -> Guard {
        let checking = if let Expr::Name(name) = test {
            name.id.as_str() == TYPE_CHECKING || self.checking.contains(&name.id.as_str())
        } else if let Expr::Attribute(attribute) = test {
            attribute.attr.id.as_str() == TYPE_CHECKING
        } else {
            false
        };
        if checking {
            Guard::TypeChecking
        } else {
            Guard::If
        }
    }
}
