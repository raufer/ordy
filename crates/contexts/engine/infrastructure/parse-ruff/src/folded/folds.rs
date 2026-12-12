// SPDX-License-Identifier: MIT OR Apache-2.0
//! The kept values of a file's computed strings, and of the arguments of
//! its calls that name modules: each folded in the order of the text, and
//! found again by its expression's address.

use facts::Values;
use ruff_python_ast::{Expr, Stmt};

use super::anchor::{Folding, Start};
use super::called::{Given, value};
use super::forms::Folder;
use super::fuel::weight;
use super::gather::Gather;
use super::kept;
use super::scopes::Unseen;

/// The kept values of a file's computed strings, each by the address of its
/// expression in the file's syntax tree, which the walk reads after.
#[derive(Default)]
pub(crate) struct Folds {
    /// Each kept value, sorted by its expression's address.
    kept: Vec<(usize, Option<Start>, Values)>,
    /// The value of each argument of a call that names modules, sorted by
    /// its expression's address.
    arguments: Vec<(usize, Option<Start>, Values)>,
}

impl Folds {
    /// Returns whether no value was kept.
    pub(crate) const fn is_empty(&self) -> bool {
        self.kept.is_empty()
    }

    /// Returns the start and the value of `argument`, an argument of a
    /// call that names modules, where it was folded.
    pub(crate) fn of_argument(&self, argument: &Expr) -> Option<(Option<Start>, &Values)> {
        let address = std::ptr::from_ref(argument).addr();
        let at = self
            .arguments
            .binary_search_by_key(&address, |(kept, _, _)| *kept)
            .ok()?;
        self.arguments
            .get(at)
            .map(|(_, start, values)| (*start, values))
    }

    /// Returns the start and the values kept of `expression`, if they were.
    pub(crate) fn of(&self, expression: &Expr) -> Option<(Option<Start>, &Values)> {
        let address = std::ptr::from_ref(expression).addr();
        let at = self
            .kept
            .binary_search_by_key(&address, |(kept, _, _)| *kept)
            .ok()?;
        self.kept.get(at).map(|(_, start, values)| (*start, values))
    }
}

/// Returns the kept values of the computed strings of `statements`, a
/// file's of `bytes` bytes, where a statement at the top was not read at
/// each of `left_out`: such a statement may bind any of the module's names.
/// The strings are folded in the order of the text, so that the fuel runs
/// out at the same one whatever the order of the walk.
pub(crate) fn folds(statements: &[Stmt], bytes: usize, left_out: &[usize]) -> Folds {
    let mut gather = Gather::module(statements);
    if !left_out.is_empty() {
        gather.writes.may(Unseen::Namespaces);
    }
    let mut candidates = std::mem::take(&mut gather.candidates);
    let mut arguments = std::mem::take(&mut gather.arguments);
    if candidates.is_empty() && arguments.is_empty() {
        return Folds::default();
    }
    candidates.sort_by_key(|(start, _, _)| *start);
    let scopes = gather.scopes();
    let mut folder = Folder::new(&scopes, bytes);
    let mut kept = Vec::new();
    for (_, expression, scope) in candidates {
        let folding = folder.fold(expression, scope, 0);
        // The facts' copy burns what it copies, so that a value shared by
        // many names is kept no more often than the fuel pays for.
        if let Some((start, values)) = kept::kept(&folding)
            && folder.fuel.burns(weight(&folding.rest))
        {
            kept.push((std::ptr::from_ref(expression).addr(), start, values));
        }
    }
    kept.sort_by_key(|(address, _, _)| *address);
    // The arguments are folded after the computed strings, so that the
    // fuel that they burn leaves the computed strings' values as they were;
    // one that the fuel does not pay for is not kept, and is any string.
    arguments.sort_by_key(|(start, ..)| *start);
    let mut given = Vec::new();
    for (_, argument, scope) in arguments {
        let Some(expression) = argument.expression() else {
            continue;
        };
        let address = std::ptr::from_ref(expression).addr();
        // `None` is no name: a call given it imports nothing, where the
        // folding would read it as the text that `str` gives it. A path of
        // `None` is no path given: the call lists every module on Python's
        // own path, any string.
        if matches!(expression, Expr::NoneLiteral(_)) {
            let values = if matches!(argument, Given::Path(_)) {
                Values::Open {
                    prefix: String::new(),
                    suffix: String::new(),
                }
            } else {
                Values::Known(Vec::new())
            };
            given.push((address, None, values));
            continue;
        }
        let folding: Folding = if matches!(argument, Given::Path(_)) {
            folder.path(expression, scope)
        } else {
            folder.fold(expression, scope, 0)
        };
        if folder.fuel.burns(weight(&folding.rest)) {
            let (start, values) = value(&folding, argument);
            given.push((address, start, values));
        }
    }
    given.sort_by_key(|(address, _, _)| *address);
    given.dedup_by_key(|(address, _, _)| *address);
    Folds {
        kept,
        arguments: given,
    }
}
