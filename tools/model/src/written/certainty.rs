// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whether the edge of `from a.b import c` to the file of `a.b.c` is certain or possible: what a file of `a.b` may make at its top level, and what it loads at import (2.24 of `docs/spec/graph.md`).

use crate::graph::{Certainty, File, Loads};

use super::codebase::{Codebase, Imported};
use super::lookup::{Given, look_up};
use super::read::{from_the_top, given, targets};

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

/// Returns whether `binder` loads the file `named` (2.24): where a
/// statement of its own that stands at import names that file or loads it
/// on the way.
fn loads(binder: &File, named: &File, codebase: &Codebase) -> bool {
    codebase
        .imports
        .iter()
        .filter(|(holder, import)| holder == binder && import.loads == Loads::AtImport)
        .any(|(holder, import)| {
            targets(&import.imported, holder, codebase).is_ok_and(|readings| {
                readings.iter().any(|(_, looked)| {
                    given(looked).contains(named)
                        || looked.on_the_way.iter().any(|files| files.contains(named))
                })
            })
        })
}

/// Returns the certainty of the edge by which `imported`, written in
/// `file`, names the file `named` (2.24): possible where it is `from a.b
/// import c` that names the file of `a.b.c`, and a file of `a.b` may make
/// the name `c` at its top level without loading `a.b.c`; and certain
/// otherwise. Where several `__init__.py` bear `a.b`, any one of them may
/// be the file that Python runs, so the edge is possible where one of
/// them may make the name so, and certain where none may.
pub(super) fn certainty(
    imported: &Imported,
    file: &str,
    named: &File,
    codebase: &Codebase,
) -> Certainty {
    let Imported::Name { origin, name } = imported else {
        return Certainty::Certain;
    };
    let Ok(module) = from_the_top(origin, file, codebase) else {
        return Certainty::Certain;
    };
    let whole = look_up(&format!("{module}.{name}"), file, codebase);
    if !whole
        .iter()
        .any(|looked| looked.gives == Given::File(named.clone()))
    {
        return Certainty::Certain;
    }
    let of_module = look_up(&module, file, codebase);
    let made = of_module
        .iter()
        .flat_map(given)
        .any(|binder| !loads(binder, named, codebase) && makes(binder, name, codebase));
    if made {
        Certainty::Possible
    } else {
        Certainty::Certain
    }
}
