// SPDX-License-Identifier: MIT OR Apache-2.0
//! Python's scopes, as the text sets them: where a name is looked up from
//! where it is read, and how each scope binds it.
//!
//! A name read in a function, a `lambda` or a comprehension is the one
//! that it binds, where it binds it, and else the nearest enclosing
//! function's that binds it, the bodies of classes passed over, and else
//! the module's. A name read in a class's body that the body binds is the
//! body's or, read before the body binds it, the module's. `global` and
//! `nonlocal` send a name on as Python sends it, and a binding through
//! either is no plain assignment where it lands (`gather.rs`).
//!
//! A file that may bind its module's names where the text does not say,
//! by a star import, `globals()`, `locals()`, `vars()`, `exec` or `eval`
//! with no namespace of its own, or a statement that is not read, reads
//! every name of its module's scope and of a class's body as any string,
//! and no anchor and no `str` as the builtin; a function's own names are
//! read as before. So is a name of the module's scope that Python finds
//! among the builtins or sets itself, such as `id` or `__file__`, where the
//! file binds it.

use std::collections::HashMap;

use ruff_python_ast::Expr;

/// What kind of scope a scope is.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    /// The module's own.
    Module,
    /// A function's or a `lambda`'s.
    Function,
    /// A class's body.
    Class,
    /// A comprehension's or a generator expression's.
    Comprehension,
    /// The scope of a definition's type parameters, which sees the names
    /// of a class's body that it stands in, and which is read here as
    /// knowing none of them.
    Annotation,
}

/// One scope: its kind, the scope that it stands in, and the names that it
/// declares `global` and `nonlocal`.
pub(super) struct Scope<'a> {
    /// What kind of scope it is.
    pub(super) kind: Kind,
    /// The scope that it stands in, by its index; none for the module's.
    pub(super) parent: Option<usize>,
    /// The names that it declares `global`.
    pub(super) globals: Vec<&'a str>,
    /// The names that it declares `nonlocal`.
    pub(super) nonlocals: Vec<&'a str>,
}

/// How a scope binds a name once.
#[derive(Clone, Copy)]
pub(super) enum How<'a> {
    /// `name = value` or `name: T = value`: the value's expression.
    Plain(&'a Expr),
    /// An import, by where its name in the statement starts.
    Import(u32),
    /// Any other way: a parameter, a target of `for`, `with`, `except` or
    /// a comprehension, an unpacking, `+=`, `:=`, `def`, `class`, a
    /// pattern, a type parameter, or a binding through `global` or
    /// `nonlocal`.
    Other,
}

/// Where a name read in a scope is looked up.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Found {
    /// No scope of the file binds it there: a builtin, a name that the
    /// module holds before its first statement, or none.
    Unbound,
    /// The scope at this index binds it.
    In(usize),
    /// A class's body at this index binds it, read there: the body's
    /// value, or the module's at the second index, or a builtin's where
    /// the module binds none.
    Class(usize, Option<usize>),
    /// A scope binds it that this reading does not follow.
    Unknown,
}

/// The scopes of one file and every binding in each.
pub(super) struct Scopes<'a> {
    /// The scopes, the module's first.
    pub(super) each: Vec<Scope<'a>>,
    /// Each name that a scope binds, with every way it binds it there.
    pub(super) bindings: HashMap<(usize, &'a str), Vec<How<'a>>>,
    /// Whether the file may bind a name of its module's scope where the
    /// text does not say: a star import, `globals()`, `locals()`, `vars()`,
    /// `exec` or `eval` with no namespace of its own, or a statement that is
    /// not read.
    pub(super) opaque: bool,
}

impl<'a> Scopes<'a> {
    /// Returns the kind of the scope at `scope`.
    pub(super) fn kind(&self, scope: usize) -> Kind {
        self.each
            .get(scope)
            .map_or(Kind::Module, |found| found.kind)
    }

    /// Returns every way that the scope at `scope` binds `name`.
    pub(super) fn ways(&self, scope: usize, name: &'a str) -> &[How<'a>] {
        self.bindings.get(&(scope, name)).map_or(&[], Vec::as_slice)
    }

    /// Returns whether the scope at `scope` binds `name`.
    fn binds(&self, scope: usize, name: &'a str) -> bool {
        self.bindings.contains_key(&(scope, name))
    }

    /// Returns where `name`, read in the scope at `scope`, is looked up.
    pub(super) fn lookup(&self, scope: usize, name: &'a str) -> Found {
        let Some(here) = self.each.get(scope) else {
            return Found::Unknown;
        };
        if scope != 0 && here.globals.contains(&name) {
            return self.global(name);
        }
        if here.nonlocals.contains(&name) {
            return self.enclosing(here.parent, name);
        }
        match here.kind {
            Kind::Module => self.global(name),
            Kind::Class if self.binds(scope, name) => match self.global(name) {
                Found::In(module) => Found::Class(scope, Some(module)),
                Found::Unbound | Found::Class(..) | Found::Unknown => Found::Class(scope, None),
            },
            Kind::Function | Kind::Comprehension | Kind::Annotation if self.binds(scope, name) => {
                Found::In(scope)
            }
            Kind::Annotation
                if here.parent.is_some_and(|parent| {
                    self.kind(parent) == Kind::Class && self.binds(parent, name)
                }) =>
            {
                Found::Unknown
            }
            Kind::Class | Kind::Function | Kind::Comprehension | Kind::Annotation => {
                self.enclosing(here.parent, name)
            }
        }
    }

    /// Returns where `name` is looked up from the scopes around a scope,
    /// the nearest first at `from`: the bodies of classes are passed over.
    fn enclosing(&self, mut from: Option<usize>, name: &'a str) -> Found {
        while let Some(scope) = from {
            let Some(here) = self.each.get(scope) else {
                return Found::Unknown;
            };
            match here.kind {
                Kind::Module => return self.global(name),
                Kind::Class => {}
                Kind::Function | Kind::Comprehension | Kind::Annotation => {
                    if here.globals.contains(&name) {
                        return self.global(name);
                    }
                    if !here.nonlocals.contains(&name) && self.binds(scope, name) {
                        return Found::In(scope);
                    }
                }
            }
            from = here.parent;
        }
        Found::Unknown
    }

    /// Returns where `name` is looked up among the module's names.
    fn global(&self, name: &'a str) -> Found {
        if self.binds(0, name) {
            Found::In(0)
        } else {
            Found::Unbound
        }
    }

    /// Returns whether `name`, read in the scope at `scope`, is the one
    /// that Python gives before the file binds it: a builtin, or a name of
    /// the module's place such as `__name__`.
    pub(super) fn given(&self, scope: usize, name: &'a str) -> bool {
        !self.opaque && self.lookup(scope, name) == Found::Unbound
    }
}
