// SPDX-License-Identifier: MIT OR Apache-2.0
//! A tree as the model's own codebase, its roots given in one order (1.16 and 2.40 of `docs/spec/graph.md`).

use std::num::NonZeroU32;

use crate::graph::Loads;
use crate::written::{Codebase, Found, Import, Imported, Origin};

use super::tree::{Text, Tree};

/// Returns the name that an import statement of the file at `path` binds
/// at its top level as [`Codebase::binds`] takes it: the first part of
/// `import a.b`, and the name that `from … import n` imports, save from
/// `from . import n` in an `__init__.py`, which names the module of that
/// name in the file's own package; a star binds no one name.
fn bound(path: &str, imported: &Imported) -> Option<String> {
    match imported {
        Imported::Module { module } => module.split('.').next().map(str::to_owned),
        Imported::Name { origin, name } => {
            let own = Origin::Relative {
                level: NonZeroU32::MIN,
                module: None,
            };
            let names_its_own = path.ends_with("/__init__.py") && *origin == own;
            (!names_its_own).then(|| name.clone())
        }
        Imported::Star { .. } => None,
    }
}

impl Tree {
    /// Returns the tree as a codebase whose roots are given as `order`,
    /// one of [`Tree::orders`]: each file, each import statement at import
    /// on the first line of its file, and each name that a file binds at
    /// its top level, `__path__` among them where 2.37 reads its
    /// `__init__.py` as extending its path.
    #[must_use]
    pub fn given<'tree>(&'tree self, order: &[String]) -> Codebase {
        let mut imports = Vec::new();
        let mut binds = Vec::new();
        let statements = |(path, text): &'tree (String, Text)| {
            text.statements().into_iter().map(move |text| (path, text))
        };
        for (path, text) in self.files.iter().flat_map(statements) {
            let names: Vec<String> = match text {
                Text::Nothing | Text::Two(..) => Vec::new(),
                Text::Import(imported) => {
                    let import = Import {
                        imported: imported.clone(),
                        loads: Loads::AtImport,
                        statement: None,
                        line: NonZeroU32::MIN,
                    };
                    imports.push((path.clone(), import));
                    bound(path, imported).into_iter().collect()
                }
                Text::Path(assigned) => {
                    let path_bound = assigned.extends().then_some("__path__");
                    let both = path_bound.into_iter().chain(assigned.beside());
                    both.map(str::to_owned).collect()
                }
                Text::Binds(name) | Text::Defines(name) => vec![name.clone()],
            };
            binds.extend(names.into_iter().map(|name| (path.clone(), name)));
        }
        Codebase {
            files: self.files.iter().map(|(path, _)| path.clone()).collect(),
            found: Found::Given(order.to_vec()),
            imports,
            binds,
        }
    }
}
