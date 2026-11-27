// SPDX-License-Identifier: MIT OR Apache-2.0
//! What one import names: the dotted name that it is looked up by, the file that it names, the files loaded on the way, an external package or a missing import (2.21 to 2.23, 2.26 and 2.27 of `docs/spec/graph.md`).

use facts::{Facts, Import, Imported, Origin, Within};

use super::codebase::LazyMode;
use super::hop::{Made, hop_word};
use super::lazy::LazyModules;
use super::lookup::{Given, Looked, Lookup};
use super::names::Named;
use crate::edge::Loads;

/// One import of a file, read: what its statement names, and when.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Statement<'given> {
    /// The hop word of where the statement stands.
    pub(super) loads: Loads,
    /// The file that the statement names: the one that its name gives,
    /// or, for a missing import, the last file that its name gives on the
    /// way; none where it names no file.
    pub(super) names: Option<usize>,
    /// The files that are loaded on the way to what the statement names:
    /// the file of each shorter prefix that gives one.
    pub(super) on_the_way: Vec<usize>,
    /// The import root of the external package that the statement names,
    /// where its name's first part gives nothing.
    pub(super) external: Option<String>,
    /// The name that a missing import is kept by: the dotted name looked
    /// up, or the name as it is written where none was.
    pub(super) missing: Option<String>,
    /// For `from a.b import c` that names the file of `a.b.c`: the file
    /// that `a.b` gives, where it gives one, and the name `c`.
    pub(super) from: Option<(usize, &'given str)>,
    /// The name that the statement binds in its file, where it binds one.
    pub(super) binds: Option<&'given str>,
    /// Whether the import is a star import.
    pub(super) star: bool,
    /// Whether the statement stands in the body of a class, a function or
    /// a method, where it binds no name of its module.
    pub(super) in_a_body: bool,
    /// Where the statement starts in its file, which the imports of one
    /// statement share: what the statement is known by (2.18).
    pub(super) at: (u32, u32),
}

/// Returns the dotted name that `origin` names, written in a file whose
/// module name is `named`: the name itself where it is written from the
/// top; and for a relative name the file's package, less one part fewer
/// than the level's count, and then what follows the dots (2.23). `Err`
/// holds the dots and the module named after them, where the file has no
/// package or the level leaves no part of it.
fn from_the_top(origin: &Origin, named: Option<&Named<'_>>) -> Result<String, String> {
    match origin {
        Origin::Absolute { module } => Ok(module.clone()),
        Origin::Relative { level, module } => {
            let dots = usize::try_from(level.get()).unwrap_or(usize::MAX);
            let written = || format!("{}{}", ".".repeat(dots), module.as_deref().unwrap_or(""));
            let package = named.and_then(Named::package).ok_or_else(written)?;
            let kept = package
                .len()
                .checked_sub(dots.saturating_sub(1))
                .filter(|kept| *kept > 0);
            let mut name: Vec<&str> = package
                .get(..kept.ok_or_else(written)?)
                .ok_or_else(written)?
                .to_vec();
            name.extend(module.as_deref());
            Ok(name.join("."))
        }
    }
}

/// Returns the dot that joins a name to `written`, a relative name as it
/// is written: none after its dots alone.
fn dot(written: &str) -> &'static str {
    if written.ends_with('.') { "" } else { "." }
}

/// What an import is looked up by: the dotted name, what it gives, and,
/// for `from a.b import c` that names the file of `a.b.c`, the file of
/// `a.b` and the name `c`.
type Target<'given> = (String, Looked, Option<(usize, &'given str)>);

/// Returns the name that `imported`, written in a file whose module name
/// is `named`, is looked up by, and what it gives: the whole name of
/// `import a.b.c`; for `from a.b import c`, `a.b.c`, or `a.b` where
/// `a.b.c` gives nothing and `a.b` gives a file (2.17, 2.21); for a star,
/// `a.b`. `Err` holds a relative name that names nothing, as it is
/// written (2.23, 2.27).
fn target<'given>(
    imported: &'given Imported,
    named: Option<&Named<'_>>,
    lookup: &Lookup<'_>,
) -> Result<Target<'given>, String> {
    match imported {
        Imported::Module { module, .. } => Ok((module.clone(), lookup.look_up(module), None)),
        Imported::Star { origin } => {
            let name = from_the_top(origin, named)?;
            let looked = lookup.look_up(&name);
            Ok((name, looked, None))
        }
        Imported::Name { origin, name, .. } => {
            let module = from_the_top(origin, named)
                .map_err(|written| format!("{written}{}{name}", dot(&written)))?;
            let whole = format!("{module}.{name}");
            let looked = lookup.look_up(&whole);
            let of_module = lookup.look_up(&module);
            match (looked.gives, of_module.gives) {
                (Given::Nothing, Given::File(_)) => Ok((module, of_module, None)),
                (Given::File(_), Given::File(binder)) => {
                    Ok((whole, looked, Some((binder, name.as_str()))))
                }
                _ => Ok((whole, looked, None)),
            }
        }
    }
}

/// What the imports of one file are read with: the file's facts, its
/// module name, the modules that it lists as lazy, and the codebase's
/// lookup and lazy mode.
pub(super) struct Reading<'file, 'given> {
    /// The file's facts, which hold what each statement stands in.
    pub(super) facts: &'given Facts,
    /// The file's module name, where it has one.
    pub(super) named: Option<&'file Named<'file>>,
    /// The modules that the file lists as lazy.
    pub(super) lazy: &'file LazyModules<'given>,
    /// What a dotted name gives in the codebase.
    pub(super) lookup: &'file Lookup<'given>,
    /// The lazy mode of the codebase's runs.
    pub(super) mode: LazyMode,
}

impl Reading<'_, '_> {
    /// Returns whether the run's lazy mode, or the file's list of lazy
    /// modules, makes `import` lazy: the list holds the module that the
    /// statement names, `a.b.c` for `import a.b.c` and `a.b` for `from
    /// a.b import c`, a relative name read from the file's package.
    fn makes_lazy(&self, import: &Import) -> Made {
        let module = match &import.imported {
            Imported::Module { module, .. } => Some(module.clone()),
            Imported::Name { origin, .. } | Imported::Star { origin } => {
                from_the_top(origin, self.named).ok()
            }
        };
        let listed = module.is_some_and(|module| self.lazy.holds(&module, import.place));
        if self.mode == LazyMode::All || listed {
            Made::Lazy
        } else {
            Made::AsWritten
        }
    }
}

impl<'given> Statement<'given> {
    /// Returns `import` read, written in the file of `reading`: an import
    /// gives a file, a package with no file, an external package where
    /// its first part gives nothing (2.26), or a missing import where a
    /// later part does, which names the last file on the way (2.27).
    pub(super) fn read(import: &'given Import, reading: &Reading<'_, '_>) -> Self {
        let (named, lookup) = (reading.named, reading.lookup);
        let within = reading.facts.within(import.within);
        let mut read = Self {
            loads: hop_word(import, &within, reading.makes_lazy(import)),
            names: None,
            on_the_way: Vec::new(),
            external: None,
            missing: None,
            from: None,
            binds: import.binds(),
            star: matches!(import.imported, Imported::Star { .. }),
            at: (import.place.line.get(), import.place.column.get()),
            in_a_body: within
                .iter()
                .any(|around| matches!(around, Within::Body(_))),
        };
        let (name, looked, from) = match target(&import.imported, named, lookup) {
            Ok(found) => found,
            Err(written) => {
                read.missing = Some(written);
                return read;
            }
        };
        read.on_the_way = looked.on_the_way;
        match looked.gives {
            Given::File(file) => {
                read.names = Some(file);
                read.from = from;
            }
            Given::Package => {}
            Given::Nothing if looked.first => {
                read.names = read.on_the_way.pop();
                read.missing = Some(name);
            }
            Given::Nothing => {
                read.external = name.split('.').next().map(str::to_owned);
            }
        }
        read
    }

    /// Returns each file that the statement loads: the file that it
    /// names, and each file on the way.
    pub(super) fn loaded(&self) -> impl Iterator<Item = usize> + '_ {
        self.on_the_way.iter().copied().chain(self.names)
    }
}
