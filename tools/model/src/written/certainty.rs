// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whether the edge of `from a.b import c` to the file of `a.b.c` is certain or possible on one outcome: what the file of `a.b` may make at its top level, and what it loads at import (2.24 and 2.52 of `docs/spec/graph.md`).

use crate::graph::{Certainty, File, Loads};

use super::codebase::{Codebase, Imported};
use super::lookup::{Reading, Walker};
use super::names::{Named, names};
use super::order::Assumed;

/// Returns whether `file` may make the name `name` at its top level
/// (2.24): where the codebase gives the name as bound there, where the
/// file binds `__getattr__`, and where it holds a star import that stands
/// at import.
pub(super) fn makes(file: &File, name: &str, codebase: &Codebase) -> bool {
    let binds = |bound: &str| codebase.binds.contains(&(file.clone(), bound.to_owned()));
    let star = codebase.imports.iter().any(|(holder, import)| {
        holder == file
            && import.loads == Loads::AtImport
            && matches!(import.imported, Imported::Star { .. })
    });
    binds(name) || binds("__getattr__") || star
}

/// Returns each way in which an order of `assumed` runs `file`, whose
/// names under the roots are `names`, the deepest root's first: as the
/// module of the first of those names by which that order gives the
/// file, or as no module, with what is then assumed (1.10).
fn runs_as<'n, 'f>(
    walker: &Walker<'_>,
    file: &str,
    names: &'n [Named<'f>],
    assumed: &Assumed,
) -> Vec<(Option<&'n Named<'f>>, Assumed)> {
    let Some((name, later)) = names.split_first() else {
        return vec![(None, assumed.clone())];
    };
    let mut runs = Vec::new();
    for way in walker.ways(&name.0, assumed) {
        if way.gives(file) {
            runs.push((Some(name), way.assumed));
        } else {
            runs.extend(runs_as(walker, file, later, &way.assumed));
        }
    }
    runs
}

/// Returns whether, on every order of `assumed`, one of `statements`
/// names the file `named` or loads it on the way, each written in a file
/// that those orders run as the module `module`.
fn one_loads(
    walker: &Walker<'_>,
    statements: &[&Imported],
    module: Option<&Named<'_>>,
    named: &File,
    assumed: &Assumed,
) -> bool {
    let Some((first, later)) = statements.split_first() else {
        return false;
    };
    let Ok(readings) = walker.read_on(first, module, assumed) else {
        return one_loads(walker, later, module, named, assumed);
    };
    readings.iter().all(|reading| {
        reading.loads(named) || one_loads(walker, later, module, named, &reading.assumed)
    })
}

/// Returns whether `binder` loads the file `named` on every order of
/// `assumed` (2.24): where a statement of its own that stands at import
/// names that file or loads it on the way, the file read as the module
/// that the order runs it as.
fn loads(walker: &Walker<'_>, binder: &File, named: &File, assumed: &Assumed) -> bool {
    let codebase = walker.codebase;
    let own = codebase.imports.iter();
    let own = own.filter(|(holder, import)| holder == binder && import.loads == Loads::AtImport);
    let statements: Vec<&Imported> = own.map(|(_, import)| &import.imported).collect();
    let under_roots = names(binder, codebase);
    let runs = runs_as(walker, binder, &under_roots, assumed);
    runs.iter()
        .all(|(module, assumed)| one_loads(walker, &statements, *module, named, assumed))
}

/// Returns the certainty, on the outcome `reading`, of the edge by which
/// `imported` names the file `named` (2.24, 2.52): possible where it is
/// `from a.b import c` that names the file of `a.b.c`, and the file that
/// the outcome's orders give for `a.b` may make the name `c` at its top
/// level without loading `a.b.c` on each of them; and certain otherwise.
pub(super) fn certainty(
    walker: &Walker<'_>,
    imported: &Imported,
    reading: &Reading,
    named: &File,
) -> Certainty {
    let (Imported::Name { name, .. }, Some(binder)) = (imported, &reading.binder) else {
        return Certainty::Certain;
    };
    let made = makes(binder, name, walker.codebase);
    if made && !loads(walker, binder, named, &reading.assumed) {
        Certainty::Possible
    } else {
        Certainty::Certain
    }
}
