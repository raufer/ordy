// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads an import statement: one import for each name that it imports, in
//! the form of its statement.

use std::num::NonZeroU32;

use facts::{Import, Imported, Origin, Place};
use ruff_python_ast::{Alias, StmtImport, StmtImportFrom};

use super::statements::Walk;
use super::within::TYPE_CHECKING;

/// What a `from` statement writes for every name of its module.
const STAR: &str = "*";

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
            if module.is_empty() {
                continue;
            }
            let binds = match &alias.asname {
                Some(given) => given.id.as_str(),
                None => module.split('.').next().unwrap_or(module),
            };
            let imported = Imported::Module {
                module: module.to_owned(),
                alias: given(alias),
            };
            self.imported(imported, Some(binds), written);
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
        let module = import
            .module
            .as_ref()
            .map(|module| module.id.to_string())
            .filter(|module| !module.is_empty());
        let origin = match (NonZeroU32::new(import.level), module) {
            (Some(level), module) => Origin::Relative { level, module },
            (None, Some(module)) => Origin::Absolute { module },
            (None, None) => return,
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
            let binds = match &alias.asname {
                Some(given) => {
                    if name == TYPE_CHECKING {
                        self.checking.push(given.id.as_str());
                    }
                    given.id.as_str()
                }
                None => name,
            };
            let imported = Imported::Name {
                origin,
                name: name.to_owned(),
                alias: given(alias),
            };
            self.imported(imported, Some(binds), written);
        }
    }

    /// Keeps one import of the statement `written`, in the bodies and
    /// guards around it. Where the statement stands in no function, the
    /// name that it binds is looked for in what runs after it while the
    /// module loads.
    fn imported(&mut self, imported: Imported, binds: Option<&'a str>, written: Written) {
        if self.deferred == 0
            && let Some(name) = binds
        {
            let at = self.found.imports.len();
            self.bound.entry(name).or_default().push(at);
        }
        self.found.imports.push(Import {
            imported,
            place: written.place,
            within: self.within.clone(),
            lazy: written.lazy,
            used_while_loading: None,
        });
    }
}

/// Returns the name that `as` gives `alias`, if its statement writes one.
fn given(alias: &Alias) -> Option<String> {
    alias.asname.as_ref().map(|name| name.id.to_string())
}
