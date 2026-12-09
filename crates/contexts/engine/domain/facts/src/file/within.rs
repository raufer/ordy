// SPDX-License-Identifier: MIT OR Apache-2.0
//! The bodies and the guards that a statement stands in, between its module
//! and itself, as its file writes them; and, in `caught.rs`, which `try`
//! clauses catch an import's failure.

use serde::{Deserialize, Serialize};

mod caught;

pub use caught::{Catches, Catching, Raised};

/// Names one body or one guard that a statement stands in. A statement's
/// list of them runs from the outside in, and its module, which encloses
/// every statement, is not in it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Within {
    /// The body of a definition.
    Body(Body),
    /// A block that guards the statement.
    Guard(Guard),
}

/// Holds one body or one guard of a file where it stands: with the
/// enclosure that it stands in itself.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Enclosure {
    /// The body or the guard.
    pub within: Within,
    /// The enclosure that it stands in, by its index among the facts'
    /// enclosures, which is less than its own; none at the top level of the
    /// module.
    pub inside: Option<u32>,
}

/// Names the body of a definition that a statement stands in, with the
/// definition's name as written.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Body {
    /// The body of a `class` statement.
    Class {
        /// The class's name.
        name: String,
    },
    /// The body of a `def` or an `async def` whose nearest enclosing body
    /// is no class body: a function of a module, or one inside another
    /// function or a method.
    Function {
        /// The function's name.
        name: String,
    },
    /// The body of a `def` or an `async def` whose nearest enclosing body
    /// is a class body, with or without guards between them.
    Method {
        /// The method's name.
        name: String,
    },
}

/// Names a block that guards a statement: one whose statements run only on
/// a condition, or that a `try` statement or a `with` statement holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Guard {
    /// A branch of an `if` or an `elif` whose test is, whole, the name
    /// `TYPE_CHECKING`, where a statement written earlier in the file
    /// imports it from `typing` or `typing_extensions` under that name; or
    /// that attribute of one of those two modules, where a statement
    /// written earlier imports the module under its own name; each where
    /// the name, looked up from the test as Python looks it up, scope by
    /// scope, is bound by that import and by nothing written after it, an
    /// assignment of the literal `False` to `TYPE_CHECKING` apart. The
    /// `else` of such an `if` is a [`Guard::If`], and so is a branch under
    /// any other test, `not TYPE_CHECKING` and an alias of either among
    /// them.
    TypeChecking,
    /// A clause of a `try` statement, `try` with `except*` among them.
    Try(Clause),
    /// A branch of any other `if` or `elif`, or an `else` of an `if`.
    If,
    /// The body of a `with` or an `async with` statement.
    With,
    /// The body or the `else` of a `for` or an `async for` statement.
    For,
    /// The body or the `else` of a `while` statement.
    While,
    /// A `case` block of a `match` statement.
    Match,
}

/// Names one of the four clauses of a `try` statement, each but `finally`
/// with whether its statement has a `finally` clause too, as the text
/// writes it: whatever reads the facts may tell the two statements apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Clause {
    /// The statements after `try:`.
    Try {
        /// Whether the statement has a `finally` clause.
        finally: bool,
    },
    /// An `except` or an `except*` handler.
    Except {
        /// Whether the statement has a `finally` clause.
        finally: bool,
    },
    /// The statements after `else:`, which run when the `try` clause raised nothing.
    Else {
        /// Whether the statement has a `finally` clause.
        finally: bool,
    },
    /// The statements after `finally:`.
    Finally,
}
