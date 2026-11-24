// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where a spelling of `TYPE_CHECKING` holds, scope by scope, as Python
//! binds and looks up a name.
//!
//! The two spellings are the name `TYPE_CHECKING`, which
//! `from typing import TYPE_CHECKING` or the same from `typing_extensions`
//! gives where it is written with no `as`, and the name `typing` or
//! `typing_extensions`, which `import typing` gives, `import typing.re`
//! too, where it is written with no `as`: its attribute is then the
//! module's own.
//!
//! A statement binds a name in the scope that it stands in, the module, a
//! function's body or a class's body, save where that scope declares the
//! name `global`, which binds it in the module's. A parameter of a `def`
//! binds its name in the function's body. The import that gives a spelling
//! gives it there, and any other binding ends it there, the same import
//! written again giving it back: an assignment, save one that gives the
//! name `TYPE_CHECKING` the literal `False`, which leaves it as it was;
//! `del`; another import; a `def` or a `class`; the target of a `for` or of
//! a `with`; `:=`; an `except`, a `case` or a `type` statement.
//!
//! A test reads a name where Python looks it up from where the test
//! stands: in its own scope, then in each function's body around it, from
//! the inside out, then in the module's, a scope that declares the name
//! `global` sending the lookup to the module's at once; a class's body is
//! read only by a test that stands directly in it. So a binding in a
//! function's or a class's own scope leaves the module's spelling as it
//! was, and holds from where it is written in that function, or in that
//! class's own body.
//!
//! A statement at the top that the reading left out, past the bound on
//! nesting, may bind any name: every spelling ends there, in the module's
//! scope.
//!
//! Each scope is read in the order written, as one pass of the file. What
//! is not seen: a star import that brings the name; `:=` and a `case` in
//! code that does not run while the module loads; a binding in a function
//! written after the test, which Python makes the function's for the whole
//! body, so that the test raises before its branch runs.

use ruff_python_ast::Expr;

/// The name whose `if` guards what is read for types only.
pub(super) const TYPE_CHECKING: &str = "TYPE_CHECKING";

/// The names that a spelling is made of: `TYPE_CHECKING`, then the two
/// modules that give it.
const NAMES: [&str; 3] = [TYPE_CHECKING, "typing", "typing_extensions"];

/// What a name is bound to in one scope.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Bound {
    /// The spelling, by the import that gives it.
    Spelling,
    /// Anything else.
    Other,
}

/// A kind of scope.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Scope {
    /// The module's own.
    Module,
    /// A function's body.
    Function,
    /// A class's body.
    Class,
}

/// What one scope binds each of the three names to, so far as read, and
/// which of them it declares `global`.
struct Bindings {
    /// The kind of scope.
    scope: Scope,
    /// What each name of [`NAMES`] is bound to, where a statement read so
    /// far binds it here.
    bound: [Option<Bound>; 3],
    /// Whether the scope declares each name of [`NAMES`] `global`.
    global: [bool; 3],
}

impl Bindings {
    /// Returns a scope of `scope` that binds nothing yet.
    const fn of(scope: Scope) -> Self {
        Self {
            scope,
            bound: [None; 3],
            global: [false; 3],
        }
    }
}

/// The scopes around the statement being read, the module's first, with
/// what each binds the three names of a spelling to.
pub(super) struct Spelled {
    /// The scopes, from the outside in: the module's, and each body
    /// entered and not yet left.
    scopes: Vec<Bindings>,
}

impl Default for Spelled {
    fn default() -> Self {
        Self {
            scopes: vec![Bindings::of(Scope::Module)],
        }
    }
}

/// Returns the place of `name` among [`NAMES`], if it is one of them.
fn index(name: &str) -> Option<usize> {
    NAMES.iter().position(|known| *known == name)
}

impl Spelled {
    /// Enters the body of a function or of a class.
    pub(super) fn enter(&mut self, scope: Scope) {
        self.scopes.push(Bindings::of(scope));
    }

    /// Leaves the body that was entered last.
    pub(super) fn leave(&mut self) {
        self.scopes.pop();
    }

    /// Binds the name at `at` of [`NAMES`] to `bound`, in the scope that
    /// the statement being read stands in, or in the module's where that
    /// scope declares the name `global`.
    fn bind(&mut self, at: usize, bound: Bound) {
        let global = self
            .scopes
            .last()
            .is_some_and(|scope| scope.global.get(at).copied().unwrap_or(false));
        let scope = if global {
            self.scopes.first_mut()
        } else {
            self.scopes.last_mut()
        };
        if let Some(slot) = scope.and_then(|scope| scope.bound.get_mut(at)) {
            *slot = Some(bound);
        }
    }

    /// Takes an import, written with no `as`, of a module whose name's
    /// first part is `module`, which the statement binds: `import typing`,
    /// and `import typing.re` too.
    pub(super) fn module(&mut self, module: &str) {
        if let Some(at) = index(module).filter(|at| *at > 0) {
            self.bind(at, Bound::Spelling);
        }
    }

    /// Returns whether `from module import name`, from the top and written
    /// with no `as`, gives the name `TYPE_CHECKING` as one of the two
    /// modules gives it.
    pub(super) fn gives(module: &str, name: &str) -> bool {
        name == TYPE_CHECKING && index(module).is_some_and(|at| at > 0)
    }

    /// Takes a statement that gives the name, as [`Spelled::gives`] says.
    pub(super) fn named(&mut self) {
        self.bind(0, Bound::Spelling);
    }

    /// Takes a statement that binds `name` otherwise than by the import
    /// that gives a spelling: the spelling that the name is ends where the
    /// statement binds it.
    pub(super) fn ends(&mut self, name: &str) {
        if let Some(at) = index(name) {
            self.bind(at, Bound::Other);
        }
    }

    /// Takes a statement at the top that the reading left out, which may
    /// bind any name: every spelling ends in the module's scope, as if it
    /// bound `TYPE_CHECKING`, `typing` and `typing_extensions` otherwise.
    pub(super) fn left_out(&mut self) {
        for name in NAMES {
            self.ends(name);
        }
    }

    /// Takes an assignment of `value` to `name`. The spelling that the name
    /// is ends, save where the name is `TYPE_CHECKING` and the value the
    /// literal `False`, under which the branch still never runs.
    pub(super) fn assigned(&mut self, name: &str, value: &Expr) {
        let stays = name == TYPE_CHECKING
            && matches!(value, Expr::BooleanLiteral(literal) if !literal.value);
        if !stays {
            self.ends(name);
        }
    }

    /// Takes `global name`, in the scope that the statement stands in; at
    /// the module's own, a binding goes where it went before.
    pub(super) fn global(&mut self, name: &str) {
        let scope = self.scopes.last_mut();
        if let Some(slot) = index(name).and_then(|at| scope?.global.get_mut(at)) {
            *slot = true;
        }
    }

    /// Returns whether `name`, read where the statement being read stands,
    /// is the spelling: where Python looks it up, as this file's first
    /// lines say, it is bound by the import that gives it.
    fn holds(&self, name: &str) -> bool {
        let Some(at) = index(name) else {
            return false;
        };
        let module = self.scopes.first();
        let innermost = self.scopes.len().saturating_sub(1);
        for (depth, scope) in self.scopes.iter().enumerate().rev() {
            let global = scope.global.get(at).copied().unwrap_or(false);
            let bound = scope.bound.get(at).copied().flatten();
            match scope.scope {
                // A class's body is read only by a test that stands in it.
                Scope::Class if depth != innermost => {}
                Scope::Function | Scope::Class if global => {
                    let bound = module.and_then(|module| module.bound.get(at).copied().flatten());
                    return bound == Some(Bound::Spelling);
                }
                Scope::Module | Scope::Function | Scope::Class => {
                    if let Some(bound) = bound {
                        return bound == Bound::Spelling;
                    }
                }
            }
        }
        false
    }

    /// Returns whether the name `TYPE_CHECKING`, read here, is the spelling.
    pub(super) fn spells_name(&self) -> bool {
        self.holds(TYPE_CHECKING)
    }

    /// Returns whether `module`, read here, is one of the two modules that
    /// give the name, so that its attribute is the spelling.
    pub(super) fn spells_module(&self, module: &str) -> bool {
        module != TYPE_CHECKING && self.holds(module)
    }
}
