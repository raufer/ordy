// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which `try` clauses catch an import's failure, and which of its failures, as the text of the file alone says (2.60 of `docs/spec/graph.md`).
//!
//! Python tries a statement's handlers in order. A handler with no type
//! catches every failure; one whose type is a class catches its instances
//! and those of its subclasses; one whose type is a tuple tries each of the
//! tuple's own items, and a tuple among them raises `TypeError` there, so
//! that handler and every one after it catch nothing. An import fails with
//! `ModuleNotFoundError` or with a plain `ImportError`, both instances of
//! `ImportError`, `Exception` and `BaseException`: a handler of one of those
//! three catches every failure, and one of `ModuleNotFoundError` those that
//! raise it alone.
//!
//! A name of [`CATCHING`] is not the built-in where the module binds it
//! before the handler is read while it loads: by a statement at its top
//! level that stands wholly before the `try`'s, as an assignment, an
//! import, a `def` or a `class`. A binding in a function, in a class's body,
//! after the `try`, inside a statement at the top, by a star import or by a
//! statement that was not read, and a handler's own `as` name, do not
//! decide that the name is rebound before the handler, so the handler is
//! read as naming the built-in. What is not seen: an attribute such as
//! `builtins.ImportError`; a name bound to one of the four; a handler that
//! raises again; and a `with` whose manager suppresses the failure. Each is
//! read as catching nothing.

use facts::{Catches, Catching};
use ruff_python_ast::{ExceptHandler, Expr, Stmt};

use super::shape::start;
use super::statements::Walk;

/// The built-in exceptions that an import's failure is an instance of.
const CATCHING: [&str; 4] = [
    "ImportError",
    "ModuleNotFoundError",
    "Exception",
    "BaseException",
];

/// The places among [`CATCHING`] of the classes whose handlers catch every
/// failure of an import.
const EVERY: [usize; 3] = [0, 2, 3];

/// The place of `ModuleNotFoundError` among [`CATCHING`].
const NOT_FOUND: usize = 1;

/// One handler of a statement, as far as an import's failure goes, in the
/// order that Python tries them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Handler {
    /// A handler with no type: it catches every failure.
    Bare,
    /// A handler that names built-in exceptions, by their places among
    /// [`CATCHING`].
    Named([bool; 4]),
    /// A handler whose tuple holds a tuple: Python raises `TypeError` there.
    Refused,
}

/// Returns the handlers of a statement whose handlers are `handlers`, each
/// as far as an import's failure goes, up to the first that has no type or
/// that Python refuses; none where no handler could catch one.
pub(super) fn handlers(handlers: &[ExceptHandler]) -> Option<Vec<Handler>> {
    let mut read = Vec::new();
    for handler in handlers {
        let ExceptHandler::ExceptHandler(handler) = handler;
        let one = match handler.type_.as_deref() {
            None => Handler::Bare,
            Some(Expr::Tuple(tuple)) if tuple.elts.iter().any(Expr::is_tuple_expr) => {
                Handler::Refused
            }
            Some(Expr::Tuple(tuple)) => Handler::Named(named(&tuple.elts)),
            Some(written) => Handler::Named(named(std::slice::from_ref(written))),
        };
        read.push(one);
        if matches!(one, Handler::Bare | Handler::Refused) {
            break;
        }
    }
    let could = read.iter().any(|handler| match handler {
        Handler::Bare => true,
        Handler::Named(named) => named.contains(&true),
        Handler::Refused => false,
    });
    could.then_some(read)
}

/// Returns which of [`CATCHING`] the names among `written` are.
fn named(written: &[Expr]) -> [bool; 4] {
    let mut named = [false; 4];
    for one in written {
        if let Expr::Name(name) = one
            && let Some(at) = CATCHING.iter().position(|known| *known == name.id.as_str())
            && let Some(slot) = named.get_mut(at)
        {
            *slot = true;
        }
    }
    named
}

/// Returns which failures `handlers` catch, tried in order, where the
/// module has rebound before they are read the names of [`CATCHING`] that
/// `bound` says; none where they catch none.
fn caught(handlers: &[Handler], bound: [bool; 4]) -> Option<Catches> {
    let mut not_found = false;
    for handler in handlers {
        match handler {
            Handler::Bare => return Some(Catches::ImportError),
            Handler::Refused => break,
            Handler::Named(named) => {
                let built_in = |at: usize| {
                    named.get(at).copied().unwrap_or(false)
                        && !bound.get(at).copied().unwrap_or(true)
                };
                if EVERY.into_iter().any(built_in) {
                    return Some(Catches::ImportError);
                }
                not_found |= built_in(NOT_FOUND);
            }
        }
    }
    not_found.then_some(Catches::ModuleNotFoundError)
}

/// Returns, for each of [`CATCHING`], whether a statement among the
/// module's top-level `statements` that stands wholly before the statement
/// that starts at the byte `at` binds it: an assignment to it, an annotated
/// one that gives a value, an augmented one, an import that binds it, or a
/// `def` or `class` of it. Of the top-level statements that start at or
/// before `at`, the last is the one that holds that statement, or it.
fn bound_before(statements: &[Stmt], at: usize) -> [bool; 4] {
    let mut bound = [false; 4];
    let mut bind = |name: &str| {
        if let Some(at) = CATCHING.iter().position(|known| *known == name)
            && let Some(slot) = bound.get_mut(at)
        {
            *slot = true;
        }
    };
    let started = statements
        .iter()
        .take_while(|statement| start(statement) <= at)
        .count();
    for statement in statements.iter().take(started.saturating_sub(1)) {
        match statement {
            Stmt::Assign(assign) => {
                for target in &assign.targets {
                    targets(target, &mut bind);
                }
            }
            Stmt::AnnAssign(assign) if assign.value.is_some() => targets(&assign.target, &mut bind),
            Stmt::AugAssign(assign) => targets(&assign.target, &mut bind),
            Stmt::FunctionDef(function) => bind(function.name.as_str()),
            Stmt::ClassDef(class) => bind(class.name.as_str()),
            Stmt::Import(import) => {
                for alias in &import.names {
                    let first = alias.name.as_str().split('.').next().unwrap_or_default();
                    bind(
                        alias
                            .asname
                            .as_ref()
                            .map_or(first, |asname| asname.as_str()),
                    );
                }
            }
            Stmt::ImportFrom(import) => {
                for alias in &import.names {
                    bind(alias.asname.as_ref().unwrap_or(&alias.name).as_str());
                }
            }
            Stmt::Return(_)
            | Stmt::Delete(_)
            | Stmt::TypeAlias(_)
            | Stmt::AnnAssign(_)
            | Stmt::For(_)
            | Stmt::While(_)
            | Stmt::If(_)
            | Stmt::With(_)
            | Stmt::Match(_)
            | Stmt::Raise(_)
            | Stmt::Try(_)
            | Stmt::Assert(_)
            | Stmt::Global(_)
            | Stmt::Nonlocal(_)
            | Stmt::Expr(_)
            | Stmt::Pass(_)
            | Stmt::Break(_)
            | Stmt::Continue(_)
            | Stmt::IpyEscapeCommand(_) => {}
        }
    }
    bound
}

/// Calls `bind` with each name that the assignment target `target` binds.
fn targets(target: &Expr, bind: &mut impl FnMut(&str)) {
    match target {
        Expr::Name(name) => bind(name.id.as_str()),
        Expr::Tuple(tuple) => tuple.elts.iter().for_each(|one| targets(one, bind)),
        Expr::List(list) => list.elts.iter().for_each(|one| targets(one, bind)),
        Expr::Starred(starred) => targets(&starred.value, bind),
        Expr::BoolOp(_)
        | Expr::Named(_)
        | Expr::BinOp(_)
        | Expr::UnaryOp(_)
        | Expr::Lambda(_)
        | Expr::If(_)
        | Expr::Dict(_)
        | Expr::Set(_)
        | Expr::ListComp(_)
        | Expr::SetComp(_)
        | Expr::DictComp(_)
        | Expr::Generator(_)
        | Expr::Await(_)
        | Expr::Yield(_)
        | Expr::YieldFrom(_)
        | Expr::Compare(_)
        | Expr::Call(_)
        | Expr::FString(_)
        | Expr::TString(_)
        | Expr::StringLiteral(_)
        | Expr::BytesLiteral(_)
        | Expr::NumberLiteral(_)
        | Expr::BooleanLiteral(_)
        | Expr::NoneLiteral(_)
        | Expr::EllipsisLiteral(_)
        | Expr::Attribute(_)
        | Expr::Subscript(_)
        | Expr::Slice(_)
        | Expr::IpyEscapeCommand(_) => {}
    }
}

impl Walk<'_> {
    /// Returns each `try` clause kept as an enclosure that catches an
    /// import's failure, in the order of their indices, with which failures
    /// it catches, the module's top-level statements being `statements`.
    pub(super) fn catching(&self, statements: &[Stmt]) -> Vec<Catching> {
        let mut catching: Vec<Catching> = self
            .attempts
            .iter()
            .filter_map(|(clause, handlers, start)| {
                let catches = caught(handlers, bound_before(statements, *start))?;
                Some(Catching {
                    clause: *clause,
                    catches,
                })
            })
            .collect();
        catching.sort_unstable_by_key(|catching| catching.clause);
        catching
    }
}
