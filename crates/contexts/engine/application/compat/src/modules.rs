// SPDX-License-Identifier: MIT OR Apache-2.0
//! The graph's files by their module names, as import-linter names modules: each file by its dotted name, each package by its folder, a namespace package's among them, and each external package by its name; and the module expressions read against them (3.5 and 3.6 of `docs/spec/compat.md`).

use std::collections::{BTreeMap, BTreeSet};

use graph::{ExternalId, FileId, Graph, Role};

use crate::fields::Expression;

/// How much of a module a name stands for, as import-linter's
/// `as_packages` says.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Scope {
    /// The module and, where it is a package, every module below it.
    Package,
    /// The module's own file alone.
    Module,
}

/// The graph's modules by name.
pub(crate) struct Modules<'g, 'bytes, R: Role> {
    /// The graph.
    graph: &'g Graph<'bytes, R>,
    /// Each file, by its module name.
    files: BTreeMap<String, FileId<R>>,
    /// Each file's module name, by the file.
    names: BTreeMap<FileId<R>, String>,
    /// Each package's folder, by its name: of a package whose files say it,
    /// a namespace package's among them.
    folders: BTreeMap<String, String>,
    /// Each external package, by its name.
    externals: BTreeMap<String, ExternalId<R>>,
    /// The modules that the codebase holds, as [`Modules::holds`] reads
    /// them, in the order of their names: gathered once, since a walk of
    /// packages asks for the children of each.
    held: BTreeSet<String>,
}

/// Returns whether `name`'s parts match `pattern`'s: `*` one part, `**`
/// one part or more, and any other part itself.
fn matches(pattern: &[&str], name: &[&str]) -> bool {
    match (pattern.split_first(), name.split_first()) {
        (None, None) => true,
        (Some((&"**", rest)), Some(_)) => {
            (1..=name.len()).any(|taken| matches(rest, name.get(taken..).unwrap_or_default()))
        }
        (Some((&"*", rest)), Some((_, left))) => matches(rest, left),
        (Some((part, rest)), Some((held, left))) => part == held && matches(rest, left),
        (Some(_), None) | (None, Some(_)) => false,
    }
}

impl<'g, 'bytes, R: Role> Modules<'g, 'bytes, R> {
    /// Returns the modules of `graph`.
    #[must_use]
    pub(crate) fn of(graph: &'g Graph<'bytes, R>) -> Self {
        let mut files = BTreeMap::new();
        let mut names = BTreeMap::new();
        let mut folders = BTreeMap::new();
        for file in graph.files() {
            let (Some(path), Some(module)) = (graph.path(file), graph.module(file)) else {
                continue;
            };
            files.insert(module.to_owned(), file);
            names.insert(file, module.to_owned());
            let parts: Vec<&str> = module.split('.').collect();
            let mut folder = path.rsplit_once('/').map_or("", |(folder, _)| folder);
            let own = path.ends_with("/__init__.py") || path == "__init__.py";
            let mut take = if own {
                parts.len()
            } else {
                parts.len().saturating_sub(1)
            };
            while take > 0 {
                let package = parts.get(..take).unwrap_or_default().join(".");
                folders.entry(package).or_insert_with(|| folder.to_owned());
                folder = folder.rsplit_once('/').map_or("", |(above, _)| above);
                take -= 1;
            }
        }
        let externals = graph
            .externals()
            .filter_map(|package| Some((graph.external_name(package)?.to_owned(), package)))
            .collect();
        let held = files
            .keys()
            .chain(folders.keys().filter(|name| !name.contains('.')))
            .cloned()
            .collect();
        Self {
            graph,
            files,
            names,
            folders,
            externals,
            held,
        }
    }

    /// Returns the graph.
    #[must_use]
    pub(crate) const fn graph(&self) -> &'g Graph<'bytes, R> {
        self.graph
    }

    /// Returns whether the codebase holds the module `name` as grimp
    /// does: a module of a file, or a package at the top whose folder has
    /// none, a namespace package; a folder with no file below the top is
    /// no module.
    #[must_use]
    pub(crate) fn holds(&self, name: &str) -> bool {
        self.files.contains_key(name) || (!name.contains('.') && self.folders.contains_key(name))
    }

    /// Returns the external package `name`, where a file names it.
    #[must_use]
    pub(crate) fn external(&self, name: &str) -> Option<ExternalId<R>> {
        self.externals.get(name).copied()
    }

    /// Returns the module name of `file`.
    #[must_use]
    pub(crate) fn name(&self, file: FileId<R>) -> Option<&str> {
        self.names.get(&file).map(String::as_str)
    }

    /// Returns the file of the module `name`.
    #[must_use]
    pub(crate) fn file(&self, name: &str) -> Option<FileId<R>> {
        self.files.get(name).copied()
    }

    /// Returns the module names that `expression` names: itself where it
    /// has no wildcard, whether or not the codebase holds it, as
    /// import-linter reads it; else each module of the codebase whose name
    /// matches it, in the order of their names.
    #[must_use]
    pub(crate) fn expand(&self, expression: &Expression) -> Vec<String> {
        if !expression.is_wild() {
            return vec![expression.0.clone()];
        }
        let pattern: Vec<&str> = expression.parts().collect();
        self.held
            .iter()
            .filter(|name| matches(&pattern, &name.split('.').collect::<Vec<_>>()))
            .cloned()
            .collect()
    }

    /// Returns the children of the package `name` that the codebase holds,
    /// in the order of their names.
    #[must_use]
    pub(crate) fn children(&self, name: &str) -> Vec<String> {
        let prefix = format!("{name}.");
        self.held
            .range(prefix.clone()..)
            .map_while(|held| held.strip_prefix(&prefix))
            .filter(|rest| !rest.contains('.'))
            .map(|rest| format!("{prefix}{rest}"))
            .collect()
    }

    /// Returns the selector text of the module `name`: in `Scope::Package`, its
    /// folder, where it is one; else its file. None where the codebase
    /// holds neither.
    #[must_use]
    pub(crate) fn text(&self, name: &str, scope: Scope) -> Option<String> {
        let folder = self.folders.get(name).filter(|_| scope == Scope::Package);
        if let Some(folder) = folder {
            return Some(format!("\"//{folder}\""));
        }
        let path = self.graph.path(self.file(name)?)?;
        Some(format!("\"//{path}\""))
    }

    /// Returns whether `file` is of the module `name`: the module's own
    /// file, or, in `Scope::Package`, any file of its folder.
    #[must_use]
    pub(crate) fn of_module(&self, file: FileId<R>, name: &str, scope: Scope) -> bool {
        if self.file(name) == Some(file) {
            return true;
        }
        let Some(own) = self.name(file) else {
            return false;
        };
        scope == Scope::Package
            && own
                .strip_prefix(name)
                .is_some_and(|rest| rest.starts_with('.'))
    }
}

/// Returns whether the external package `package` is of the module
/// `name`: the package itself, or one below it.
#[must_use]
pub(crate) fn package_of(package: &str, name: &str) -> bool {
    package == name
        || package
            .strip_prefix(name)
            .is_some_and(|rest| rest.starts_with('.'))
}
