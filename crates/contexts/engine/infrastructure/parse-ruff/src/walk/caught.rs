// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which `try` clauses catch an import's failure, as the text of the file
//! alone says: the `try` clause of a statement, `try` or `try`-star, one of
//! whose handlers has no type, or names, as its type or in a tuple that is
//! its type at any depth, one of the built-in exceptions of [`CATCHING`].
//! An import fails with `ModuleNotFoundError`, or with `ImportError` where
//! a name is not in its module, and each is an instance of its bases up to
//! `BaseException`.
//!
//! A name of [`CATCHING`] that the file binds itself, in any scope and in
//! any way that it writes, is not the built-in, wherever the handler
//! stands; and where a statement at the top is not read, which may bind any
//! name, none is. What is not seen: a star import or a write that binds the
//! name where the text does not say; an attribute such as
//! `builtins.ImportError`; a name bound to one of the four, or to a tuple
//! of them; a handler that raises again; and a `with` whose manager
//! suppresses the failure. Each is read as catching nothing.

use ruff_python_ast::{ExceptHandler, Expr, Stmt};

use super::statements::Walk;
use crate::folded::binds;

/// The built-in exceptions that an import's failure is an instance of.
const CATCHING: [&str; 4] = [
    "ImportError",
    "ModuleNotFoundError",
    "Exception",
    "BaseException",
];

/// What makes a `try` clause catch an import's failure, as its statement's
/// handlers say.
#[derive(Clone, Copy)]
pub(super) enum Catches {
    /// A handler with no type: the clause catches, whatever the file binds.
    Always,
    /// Handlers that name built-in exceptions, by their places among
    /// [`CATCHING`]: the clause catches unless the file binds every one of
    /// them itself.
    Named([bool; 4]),
}

/// Returns what makes the `try` clause of a statement whose handlers are
/// `handlers` catch an import's failure, or none where no handler names a
/// type that could.
pub(super) fn catches(handlers: &[ExceptHandler]) -> Option<Catches> {
    let mut named = [false; 4];
    for handler in handlers {
        let ExceptHandler::ExceptHandler(handler) = handler;
        let Some(written) = handler.type_.as_deref() else {
            return Some(Catches::Always);
        };
        let mut waiting = vec![written];
        while let Some(one) = waiting.pop() {
            if let Expr::Tuple(tuple) = one {
                waiting.extend(&tuple.elts);
            } else if let Expr::Name(name) = one
                && let Some(at) = CATCHING.iter().position(|known| *known == name.id.as_str())
                && let Some(slot) = named.get_mut(at)
            {
                *slot = true;
            }
        }
    }
    named.contains(&true).then_some(Catches::Named(named))
}

impl Walk<'_> {
    /// Returns the index of each `try` clause kept as an enclosure that
    /// catches an import's failure, in order, the module's statements being
    /// `statements`, where a statement at the top was not read at each of
    /// `left_out`. Which of [`CATCHING`] the file binds itself is asked only
    /// where a handler names one.
    pub(super) fn catching(&self, statements: &[Stmt], left_out: &[usize]) -> Vec<u32> {
        let named = self
            .attempts
            .iter()
            .any(|(_, catches)| matches!(catches, Catches::Named(_)));
        let bound = if !named {
            [false; 4]
        } else if left_out.is_empty() {
            binds(statements, CATCHING)
        } else {
            [true; 4]
        };
        let mut catching: Vec<u32> = self
            .attempts
            .iter()
            .filter(|(_, catches)| match catches {
                Catches::Always => true,
                Catches::Named(named) => named
                    .iter()
                    .zip(bound)
                    .any(|(named, bound)| *named && !bound),
            })
            .map(|(index, _)| *index)
            .collect();
        catching.sort_unstable();
        catching
    }
}
