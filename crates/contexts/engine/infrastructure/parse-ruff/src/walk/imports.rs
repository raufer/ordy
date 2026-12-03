// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads an import statement: one import for each name that it imports, in
//! the form of its statement.

use std::num::NonZeroU32;

use facts::{Import, Imported, Origin, Place};
use ruff_python_ast::{Alias, Stmt, StmtImport, StmtImportFrom};

use super::spelled::Spelled;
use super::statements::Walk;

/// What a `from` statement writes for every name of its module.
const STAR: &str = "*";

/// The module that pytest's `fixture` is imported from, and its name there.
const PYTEST: &str = "pytest";
/// See `PYTEST`.
const FIXTURE: &str = "fixture";

/// What the imports of one statement share.
#[derive(Clone, Copy)]
struct Written {
    /// Where the statement starts.
    place: Place,
    /// Whether the statement is written with `lazy`.
    lazy: bool,
}

impl<'a> Walk<'a> {
    /// Reads `import a.b as c, d`: a module for each name.
    pub(super) fn import(&mut self, import: &'a StmtImport) {
        let written = Written {
            place: self.lines.place(import.range.start().to_usize()),
            lazy: import.is_lazy,
        };
        for alias in &import.names {
            let module = alias.name.id.as_str();
            let Some(imported) = module_of(alias) else {
                continue;
            };
            let first = module.split('.').next().unwrap_or(module);
            let binds = alias
                .asname
                .as_ref()
                .map_or(first, |given| given.id.as_str());
            self.imported(imported, Some(binds), written);
            // The import binds its name before it can give a spelling.
            if alias.asname.is_none() {
                self.spelled.module(first);
            }
        }
    }

    /// Reads `from a import b as c, d` and `from . import *`: a name of
    /// the origin for each name, or its star. A statement that writes no
    /// origin, which the grammar refuses, gives no import.
    pub(super) fn import_from(&mut self, import: &'a StmtImportFrom) {
        let written = Written {
            place: self.lines.place(import.range.start().to_usize()),
            lazy: import.is_lazy,
        };
        let Some(origin) = origin_of(import) else {
            return;
        };
        for alias in &import.names {
            let name = alias.name.id.as_str();
            if name.is_empty() {
                continue;
            }
            let origin = origin.clone();
            if name == STAR {
                self.imported(Imported::Star { origin }, None, written);
                continue;
            }
            let binds = alias
                .asname
                .as_ref()
                .map_or(name, |given| given.id.as_str());
            let gives = alias.asname.is_none()
                && matches!(&origin, Origin::Absolute { module } if Spelled::gives(module, name));
            let imported = name_of(origin, alias);
            self.imported(imported, Some(binds), written);
            // The import binds its name before it can give a spelling.
            if gives {
                self.spelled.named();
            }
        }
    }

    /// Keeps one import of the statement `written`, with what the statement
    /// stands in. Where the statement runs while the module loads, the name
    /// that it binds waits for its first use; in a loop, a use that the
    /// loop's body already wrote is that use, since the loop runs it again.
    /// A name of a name list that the import binds is a change of that list
    /// that the text does not spell, and a spelling of `TYPE_CHECKING` that
    /// it binds otherwise ends.
    fn imported(&mut self, imported: Imported, binds: Option<&'a str>, written: Written) {
        let mut used = None;
        if let Some(name) = binds {
            self.rebinds(name);
            if self.idle == 0 {
                used = self.early.get(name).copied().filter(|_| self.loops > 0);
                if used.is_none() {
                    let at = self.found.imports.len();
                    self.waiting.entry(name).or_default().push(at);
                }
            }
        }
        let within = self.stands();
        self.found.imports.push(Import {
            imported,
            place: written.place,
            within,
            lazy: written.lazy,
            used_while_loading: used,
        });
    }
}

/// Returns the name that `as` gives `alias`, if its statement writes one.
fn given(alias: &Alias) -> Option<String> {
    alias.asname.as_ref().map(|name| name.id.to_string())
}

/// Returns the import of a module that `alias`, of an `import` statement,
/// writes; none where it writes no module.
fn module_of(alias: &Alias) -> Option<Imported> {
    let module = alias.name.id.as_str();
    (!module.is_empty()).then(|| Imported::Module {
        module: module.to_owned(),
        alias: given(alias),
    })
}

/// Returns the origin that a `from` statement writes; none where it writes
/// none, which the grammar refuses.
fn origin_of(import: &StmtImportFrom) -> Option<Origin> {
    let module = import
        .module
        .as_ref()
        .map(|module| module.id.to_string())
        .filter(|module| !module.is_empty());
    match (NonZeroU32::new(import.level), module) {
        (Some(level), module) => Some(Origin::Relative { level, module }),
        (None, Some(module)) => Some(Origin::Absolute { module }),
        (None, None) => None,
    }
}

/// Returns the import of the name that `alias`, of a `from` statement of
/// `origin`, writes, which is not its star.
fn name_of(origin: Origin, alias: &Alias) -> Imported {
    Imported::Name {
        origin,
        name: alias.name.id.to_string(),
        alias: given(alias),
    }
}

/// The names that the imports of a module bind, at any depth, each as
/// `Imported::binds` states the name that an import binds; and those of
/// them that a `from pytest import fixture` binds, under its alias or not.
/// Each list is sorted, once each, so that a name is looked up among the
/// few that a file binds by halving.
#[derive(Default)]
pub(super) struct Bound {
    /// Every name that an import binds.
    pub(super) names: Vec<String>,
    /// The names that bind pytest's `fixture`.
    pub(super) fixtures: Vec<String>,
}

impl Bound {
    /// Adds the names that `import`, an `import` statement, binds.
    fn import(&mut self, import: &StmtImport) {
        self.names.extend(
            import
                .names
                .iter()
                .filter_map(module_of)
                .filter_map(|imported| imported.binds().map(str::to_owned)),
        );
    }

    /// Adds the names that `import`, a `from` statement, binds, and those
    /// of them that bind pytest's `fixture`.
    fn import_from(&mut self, import: &StmtImportFrom) {
        let Some(origin) = origin_of(import) else {
            return;
        };
        let pytest = matches!(&origin, Origin::Absolute { module } if module == PYTEST);
        for alias in &import.names {
            let name = alias.name.id.as_str();
            if name.is_empty() || name == STAR {
                continue;
            }
            let Some(binds) = name_of(origin.clone(), alias).binds().map(str::to_owned) else {
                continue;
            };
            if pytest && name == FIXTURE {
                self.fixtures.push(binds.clone());
            }
            self.names.push(binds);
        }
    }
}

/// Returns what the imports among `statements` bind, at any depth.
pub(super) fn bound(statements: &[Stmt]) -> Bound {
    let mut bound = Bound::default();
    let mut bodies = vec![statements];
    while let Some(body) = bodies.pop() {
        for statement in body {
            match statement {
                Stmt::Import(import) => bound.import(import),
                Stmt::ImportFrom(import) => bound.import_from(import),
                Stmt::FunctionDef(function) => bodies.push(&function.body),
                Stmt::ClassDef(class) => bodies.push(&class.body),
                Stmt::If(branches) => {
                    bodies.push(&branches.body);
                    bodies.extend(
                        branches
                            .elif_else_clauses
                            .iter()
                            .map(|clause| clause.body.as_slice()),
                    );
                }
                Stmt::Try(attempt) => {
                    bodies.extend([attempt.body.as_slice(), &attempt.orelse, &attempt.finalbody]);
                    bodies.extend(attempt.handlers.iter().map(|handler| {
                        let ruff_python_ast::ExceptHandler::ExceptHandler(handler) = handler;
                        handler.body.as_slice()
                    }));
                }
                Stmt::With(with) => bodies.push(&with.body),
                Stmt::For(each) => bodies.extend([each.body.as_slice(), &each.orelse]),
                Stmt::While(during) => bodies.extend([during.body.as_slice(), &during.orelse]),
                Stmt::Match(matched) => {
                    bodies.extend(matched.cases.iter().map(|case| case.body.as_slice()));
                }
                Stmt::Return(_)
                | Stmt::Delete(_)
                | Stmt::TypeAlias(_)
                | Stmt::Assign(_)
                | Stmt::AugAssign(_)
                | Stmt::AnnAssign(_)
                | Stmt::Raise(_)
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
    }
    for list in [&mut bound.names, &mut bound.fixtures] {
        list.retain(|name| !name.is_empty());
        list.sort_unstable();
        list.dedup();
    }
    bound
}
