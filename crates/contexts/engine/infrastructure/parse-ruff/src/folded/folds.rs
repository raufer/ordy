// SPDX-License-Identifier: MIT OR Apache-2.0
//! The kept values of a file's computed strings: each folded in the order of
//! the text, and found again by its expression's address.

use facts::Values;
use ruff_python_ast::{Expr, Stmt};

use super::anchor::Start;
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
}

impl Folds {
    /// Returns whether no value was kept.
    pub(crate) const fn is_empty(&self) -> bool {
        self.kept.is_empty()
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

/// Returns, for each of `names`, whether the module whose statements are
/// `statements` binds it itself: in any of its scopes and in any way that
/// `gather.rs` reads a binding, through `global` or `nonlocal` too. A name
/// that a star import or a write that the text does not say binds is not
/// counted.
pub(crate) fn binds<const N: usize>(statements: &[Stmt], names: [&str; N]) -> [bool; N] {
    let gather = Gather::module(statements);
    names.map(|name| gather.bindings.iter().any(|(_, bound, _)| bound == name))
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
    if candidates.is_empty() {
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
    Folds { kept }
}
