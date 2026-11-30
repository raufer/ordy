// SPDX-License-Identifier: MIT OR Apache-2.0
//! A tree as the model's own codebase: its roots given in one order (1.16 and 2.40 of `docs/spec/graph.md`), or none given and each of its projects rooted as the tree's description says (1.17, 2.36).

use std::num::NonZeroU32;

use crate::graph::Loads;
use crate::written::{Codebase, Found, Import, Imported, Origin, Rooted};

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
    /// one of [`Tree::orders`].
    #[must_use]
    pub fn given(&self, order: &[String]) -> Codebase {
        self.found(Found::Given(order.to_vec()))
    }

    /// Returns the tree as a codebase for which no root is given: each
    /// project of [`Tree::by_project`], in that order, rooted at the roots
    /// that it gives, in its own order; as inferred where its one root is
    /// its own folder, and as stated otherwise. A project that gives no
    /// root is left out.
    #[must_use]
    pub fn by_projects(&self) -> Codebase {
        let rooted = |(folder, roots): (String, Vec<String>)| {
            let (root, more) = roots.split_first()?;
            let how = if more.is_empty() && *root == folder {
                Rooted::Inferred {
                    root: root.clone(),
                    dropped: Vec::new(),
                }
            } else {
                Rooted::Stated {
                    root: root.clone(),
                    more: more.to_vec(),
                    dropped: Vec::new(),
                }
            };
            Some((folder, how))
        };
        let projects = self.by_project().into_iter().filter_map(rooted);
        self.found(Found::Projects(projects.collect()))
    }

    /// Returns the tree as a codebase of whose roots `found` is found:
    /// each file, each import statement at import on the first line of
    /// its file, and each name that a file binds at its top level,
    /// `__path__` among them where 2.37 reads its `__init__.py` as
    /// extending its path.
    fn found<'tree>(&'tree self, found: Found) -> Codebase {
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
            found,
            imports,
            binds,
        }
    }
}
