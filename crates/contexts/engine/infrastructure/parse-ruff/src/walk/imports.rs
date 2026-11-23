// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads an import statement: one import for each name that it imports, in
//! the form of its statement.

use std::num::NonZeroU32;

use facts::{Import, Imported, Origin, Place};
use ruff_python_ast::{Alias, StmtImport, StmtImportFrom};

use super::spelled::Spelled;
use super::statements::Walk;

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
            let first = module.split('.').next().unwrap_or(module);
            let binds = alias
                .asname
                .as_ref()
                .map_or(first, |given| given.id.as_str());
            let imported = Imported::Module {
                module: module.to_owned(),
                alias: given(alias),
            };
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
            let binds = alias
                .asname
                .as_ref()
                .map_or(name, |given| given.id.as_str());
            let gives = alias.asname.is_none()
                && matches!(&origin, Origin::Absolute { module } if Spelled::gives(module, name));
            let imported = Imported::Name {
                origin,
                name: name.to_owned(),
                alias: given(alias),
            };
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
