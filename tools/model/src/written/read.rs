// SPDX-License-Identifier: MIT OR Apache-2.0
//! A codebase as written read into its edges, the edges into its external packages, and each file's missing imports (2.21 to 2.27 of `docs/spec/graph.md`).

use std::collections::{BTreeMap, BTreeSet};

use crate::graph::{Certainty, Edge, File, IMPORT_STATEMENT, Loads};

use super::codebase::{Codebase, Import, Imported, Origin};
use super::lookup::{Given, Looked, look_up};
use super::names::package;

/// The label of an edge to a package that Python loads on the way to the
/// module that a statement names (2.13, 2.22).
pub const PARENT_PACKAGE: &str = "parent package";

/// An edge into an external package, a node that is no file: certain, by an
/// import statement (2.26).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct External {
    /// The file whose statement names the package.
    pub file: File,
    /// The package's import root: the first part of the name.
    pub package: String,
    /// The hop word of where the statement stands.
    pub loads: Loads,
}

/// A missing import of a file: a statement whose name the codebase holds
/// in part and no further, or a relative name that names nothing (2.27).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Missing {
    /// The file whose statement writes it.
    pub file: File,
    /// The dotted name that was looked up, or, for a relative name that
    /// names nothing, its dots and then what follows them, as written.
    pub name: String,
    /// The hop word of where the statement stands.
    pub loads: Loads,
}

/// A codebase as read: what a codebase as written is read into (2.21 to
/// 2.27).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AsRead {
    /// The edges between files, each once, in their order: each certain,
    /// save the one that 2.24 gives as possible.
    pub edges: Vec<Edge>,
    /// The edges into external packages.
    pub external: BTreeSet<External>,
    /// Each file's missing imports.
    pub missing: BTreeSet<Missing>,
}

/// Returns the dotted name that `origin` names, written in `file`: the
/// name itself where it is written from the top; and for a relative name
/// the file's package, less one part fewer than the level's count, and
/// then what follows the dots (2.23). `Err` holds the name as written,
/// where the file has no package or the level drops every part.
fn from_the_top(origin: &Origin, file: &str, codebase: &Codebase) -> Result<String, String> {
    match origin {
        Origin::Absolute { module } => Ok(module.clone()),
        Origin::Relative { level, module } => {
            let dots = usize::try_from(level.get()).unwrap_or(usize::MAX);
            let written = || format!("{}{}", ".".repeat(dots), module.as_deref().unwrap_or(""));
            let package = package(file, codebase).ok_or_else(written)?;
            let parts: Vec<&str> = package.split('.').collect();
            let kept = parts.len().checked_sub(dots - 1).filter(|kept| *kept > 0);
            let mut name: Vec<&str> = parts
                .get(..kept.ok_or_else(written)?)
                .ok_or_else(written)?
                .to_vec();
            name.extend(module.as_deref());
            Ok(name.join("."))
        }
    }
}

/// Returns the name that `imported`, written in `file`, is looked up by,
/// what it gives, and the certainty of the edge to the file that it names:
/// the whole name of `import a.b.c`; for `from a.b import c`, `a.b.c` where
/// it gives a file or a package with no file, and `a.b` where that one
/// gives a file (2.17, 2.21); for a star, `a.b`. The edge is possible where
/// `from a.b import c` names the file of `a.b.c` and the file of `a.b`
/// binds `c` at its top level, and certain otherwise (2.24). `Err` holds a
/// relative name that names nothing, as written (2.23).
fn named(
    imported: &Imported,
    file: &str,
    codebase: &Codebase,
) -> Result<(String, Looked, Certainty), String> {
    match imported {
        Imported::Module { module } => Ok((
            module.clone(),
            look_up(module, codebase),
            Certainty::Certain,
        )),
        Imported::Star { origin } => {
            let name = from_the_top(origin, file, codebase)?;
            let looked = look_up(&name, codebase);
            Ok((name, looked, Certainty::Certain))
        }
        Imported::Name { origin, name } => {
            let module = from_the_top(origin, file, codebase)
                .map_err(|written| format!("{written}{}{name}", dot(&written)))?;
            let whole = format!("{module}.{name}");
            let looked = look_up(&whole, codebase);
            let of_module = look_up(&module, codebase);
            match (&looked.gives, of_module.gives.clone()) {
                (Given::Nothing, Given::File(_)) => Ok((module, of_module, Certainty::Certain)),
                (Given::File(_), Given::File(binder))
                    if codebase.binds.contains(&(binder.clone(), name.clone())) =>
                {
                    Ok((whole, looked, Certainty::Possible))
                }
                (Given::File(_) | Given::Package | Given::Nothing, _) => {
                    Ok((whole, looked, Certainty::Certain))
                }
            }
        }
    }
}

/// Returns the dot that joins a name to `written`, a relative name as
/// written: none after its dots alone.
fn dot(written: &str) -> &'static str {
    if written.ends_with('.') { "" } else { "." }
}

impl AsRead {
    /// Returns the external packages of the reading, each a node named by
    /// its import root (2.26).
    #[must_use]
    pub fn packages(&self) -> BTreeSet<String> {
        self.external
            .iter()
            .map(|edge| edge.package.clone())
            .collect()
    }
}

/// Returns `codebase` read into its edges (2.21 to 2.25), the edges into
/// its external packages (2.26) and each file's missing imports (2.27).
/// Each import gives an edge by an import statement to the file that it
/// names, and an edge by a parent package to each file on the way; a
/// missing import names the last file that its name gives on the way; no
/// edge goes from a file to itself; and an edge read once as certain and
/// once as possible is certain (2.3).
#[must_use]
pub fn read(codebase: &Codebase) -> AsRead {
    let mut edges: BTreeMap<(&File, File, Loads, &str), Certainty> = BTreeMap::new();
    let (mut external, mut missing) = (BTreeSet::new(), BTreeSet::new());
    for (file, Import { imported, loads }) in &codebase.imports {
        let kept = |name: String| Missing {
            file: file.clone(),
            name,
            loads: *loads,
        };
        let (name, looked, certainty) = match named(imported, file, codebase) {
            Ok(named) => named,
            Err(written) => {
                missing.insert(kept(written));
                continue;
            }
        };
        let mut on_the_way = looked.on_the_way.iter();
        let names = match &looked.gives {
            Given::File(target) => Some(target),
            Given::Package => None,
            Given::Nothing if looked.first => {
                missing.insert(kept(name));
                on_the_way.next_back()
            }
            Given::Nothing => {
                external.insert(External {
                    file: file.clone(),
                    package: name.split('.').next().unwrap_or_default().to_owned(),
                    loads: *loads,
                });
                None
            }
        };
        let loaded = on_the_way
            .map(|parent| (parent, PARENT_PACKAGE, Certainty::Certain))
            .chain(names.map(|target| (target, IMPORT_STATEMENT, certainty)));
        for (target, mechanism, certainty) in loaded {
            if target != file {
                let sure = edges
                    .entry((file, target.clone(), *loads, mechanism))
                    .or_insert(certainty);
                *sure = (*sure).min(certainty);
            }
        }
    }
    let mut edges: Vec<Edge> = edges
        .into_iter()
        .map(|((from, to, loads, mechanism), certainty)| {
            Edge::known(from, &to, certainty, loads, mechanism)
        })
        .collect();
    edges.sort();
    AsRead {
        edges,
        external,
        missing,
    }
}
