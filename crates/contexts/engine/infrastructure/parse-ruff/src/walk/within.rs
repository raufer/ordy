// SPDX-License-Identifier: MIT OR Apache-2.0
//! Names the body of a `def` and the guard of a branch of an `if`, from the
//! text alone, and keeps each body and guard that something stands in once.
//!
//! A branch is read for types only where its test is `TYPE_CHECKING` as
//! `typing` or `typing_extensions` gives it: the name, where a statement
//! written earlier in the file imports it from one of the two under its
//! own name; or the attribute of one of the two, where a statement written
//! earlier imports that module under its own name. An alias of the name or
//! of the module is not followed, and neither is a name `TYPE_CHECKING`
//! that the file takes from elsewhere: such a branch is read as any `if`,
//! whose imports run.

use facts::{Body, Enclosure, Guard, Within};
use ruff_python_ast::{Expr, Identifier};

use super::shape::{Shape, shape};
use super::statements::Walk;

/// The name whose `if` guards what is read for types only.
const TYPE_CHECKING: &str = "TYPE_CHECKING";

/// The two modules that give that name.
const TYPING: [&str; 2] = ["typing", "typing_extensions"];

/// Which spellings of `TYPE_CHECKING` the statements read so far make the
/// two modules' own.
#[derive(Default)]
pub(super) struct Spelled {
    /// Whether a statement imports the name from one of the two modules,
    /// under its own name.
    name: bool,
    /// Each of the two modules that a statement imports under its own name.
    modules: Vec<&'static str>,
}

impl Spelled {
    /// Takes `import module`, written with no `as`.
    pub(super) fn module(&mut self, module: &str) {
        let known = TYPING.into_iter().find(|known| *known == module);
        if let Some(known) = known
            && !self.modules.contains(&known)
        {
            self.modules.push(known);
        }
    }

    /// Takes `from module import name`, from the top and written with no
    /// `as`.
    pub(super) fn name(&mut self, module: &str, name: &str) {
        if name == TYPE_CHECKING && TYPING.contains(&module) {
            self.name = true;
        }
    }
}

impl Walk<'_> {
    /// Returns the body of the `def` named `name`: a method's where the
    /// nearest body around the statement is a class's, with or without
    /// guards between them, and a function's otherwise.
    pub(super) fn body_of(&self, name: &Identifier) -> Body {
        let name = name.id.to_string();
        let nearest = self
            .within
            .iter()
            .rev()
            .find_map(|(within, _)| match within {
                Within::Body(body) => Some(body),
                Within::Guard(_) => None,
            });
        match nearest {
            Some(Body::Class { .. }) => Body::Method { name },
            Some(Body::Function { .. } | Body::Method { .. }) | None => Body::Function { name },
        }
    }

    /// Returns the innermost body or guard around the statement being read,
    /// by its index among the enclosures, and none at the top level. Each
    /// body and guard around it that nothing stood in before is kept now,
    /// after the one that it stands in.
    pub(super) fn stands(&mut self) -> Option<u32> {
        let mut inside = None;
        for (within, kept) in &mut self.within {
            if kept.is_none() {
                let index = u32::try_from(self.found.enclosures.len()).ok();
                self.found.enclosures.push(Enclosure {
                    within: within.clone(),
                    inside,
                });
                *kept = index;
            }
            inside = *kept;
        }
        inside
    }
}

impl Walk<'_> {
    /// Returns the guard of a branch of an `if` or an `elif` whose test is
    /// `test`: [`Guard::TypeChecking`] where the test is, whole, one of two
    /// spellings, and [`Guard::If`] otherwise.
    ///
    /// The two: the name `TYPE_CHECKING`, where a statement before it
    /// imports the name from `typing` or `typing_extensions` under its own
    /// name; and `typing.TYPE_CHECKING` or
    /// `typing_extensions.TYPE_CHECKING`, where a statement before it
    /// imports that module under its own name. No other test is read so:
    /// not `not TYPE_CHECKING`, whose `else` runs, nor a comparison, a
    /// call, `and` or `or` with it, an alias of the name or of the module,
    /// a name that an assignment gives its value, nor a constant such as
    /// `False`.
    pub(super) fn tested(&self, test: &Expr) -> Guard {
        let checking = match shape(test) {
            Shape::Name(name) => self.spelled.name && name.id.as_str() == TYPE_CHECKING,
            Shape::Attribute(attribute) => {
                attribute.attr.id.as_str() == TYPE_CHECKING && self.typing(&attribute.value)
            }
            Shape::Item(_)
            | Shape::Call(_)
            | Shape::Text(_)
            | Shape::Several(_)
            | Shape::Set(_)
            | Shape::Starred(_)
            | Shape::Joined(_)
            | Shape::Other => false,
        };
        if checking {
            Guard::TypeChecking
        } else {
            Guard::If
        }
    }

    /// Returns whether `module` is the name of one of the two modules, as a
    /// statement read so far imports it.
    fn typing(&self, module: &Expr) -> bool {
        match shape(module) {
            Shape::Name(name) => self.spelled.modules.contains(&name.id.as_str()),
            Shape::Attribute(_)
            | Shape::Item(_)
            | Shape::Call(_)
            | Shape::Text(_)
            | Shape::Several(_)
            | Shape::Set(_)
            | Shape::Starred(_)
            | Shape::Joined(_)
            | Shape::Other => false,
        }
    }
}
