// SPDX-License-Identifier: MIT OR Apache-2.0
//! One definition, as its statement writes it.

use serde::{Deserialize, Serialize};

use super::place::Place;

/// Holds one definition: a name that a `class` statement, a `def` statement
/// or an assignment binds at the top level of its module or in a class
/// body, under any guards. A name that the body of a function or a method
/// binds is no definition: it is the function's own.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Definition {
    /// The statement that defines the name.
    pub defined: Defined,
    /// The name, as written.
    pub name: String,
    /// Where the name is written: after `class` or `def`, or as the
    /// assignment's target.
    pub place: Place,
    /// The innermost body or guard that the statement stands in, by its
    /// index among the facts' enclosures; none at the top level of its
    /// module.
    pub within: Option<u32>,
}

/// Names the statement that makes a definition.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Defined {
    /// A `class` statement.
    Class,
    /// A `def` or an `async def` statement, a method's among them.
    Function,
    /// An assignment statement: `=`, an annotated one with a value or an
    /// augmented one, for each name that it binds, a name of a tuple, a
    /// list or a starred target too, `__all__` and `__lazy_modules__` among
    /// them. An annotation with no value binds no name, and neither does a
    /// target that is an attribute or a subscript.
    Assignment,
}
