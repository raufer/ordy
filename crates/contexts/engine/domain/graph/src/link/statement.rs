// SPDX-License-Identifier: MIT OR Apache-2.0
//! What one import names: the dotted name that it is looked up by, in each of its readings, with what that gives, and when (2.21 to 2.23, 2.26, 2.27 and 2.49 of `docs/spec/graph.md`).

use std::rc::Rc;

use facts::{Facts, Import, Imported, Origin, Within};

use super::codebase::LazyMode;
use super::hop::{Made, hop_word};
use super::lazy::LazyModules;
use super::names::Named;
use super::walk::{Given, Looked, Lookups};
use crate::edge::Loads;

/// One reading of an import: the name that it is looked up by, and what
/// that gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Reading {
    /// The dotted name looked up.
    pub(super) name: Rc<str>,
    /// What it gives.
    pub(super) looked: Looked,
    /// For `from a.b import c` whose `a.b.c` gives nothing where `a.b` is
    /// a namespace package that lacks `c`, every package above it being a
    /// namespace package too: the name `a.b` and what it
    /// gives, which the statement names where one of those files may make
    /// the name `c` (2.21).
    pub(super) package: Option<(Rc<str>, Looked)>,
}

/// What `from a.b import c` is read with beside its readings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct From<'given> {
    /// The name imported, `c`.
    pub(super) name: &'given str,
    /// Each file that `a.b` gives, in any of its readings.
    pub(super) binders: Vec<usize>,
    /// Each file that `a.b.c` gives as its one file, in any of its
    /// readings.
    pub(super) modules: Vec<usize>,
}

/// One import of a file, read: what its statement names, and when.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Statement<'given> {
    /// The hop word of where the statement stands.
    pub(super) loads: Loads,
    /// Each reading of the import: one, or one for each of the several
    /// places in which the statement is read once (2.44, 2.45, 2.48),
    /// under 2.44 also for a file whose own project holds one; none for a
    /// relative name that names nothing.
    pub(super) readings: Vec<Reading>,
    /// A relative name that names nothing, as it is written: what its
    /// missing import is kept by (2.23, 2.27).
    pub(super) written: Option<String>,
    /// What `from a.b import c` is read with.
    pub(super) from: Option<From<'given>>,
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

/// Returns each reading of the dotted `name`, looked up whole in the search
/// order `order`.
fn plain(name: &str, order: usize, lookups: &mut Lookups<'_, '_>) -> Vec<Reading> {
    let looked = lookups.look_up(order, name);
    let name: Rc<str> = Rc::from(name);
    let reading = |looked| Reading {
        name: Rc::clone(&name),
        looked,
        package: None,
    };
    looked.into_iter().map(reading).collect()
}

/// What the imports of one file are read with: the file's facts, its
/// module name, its search order, the modules that it lists as lazy, and
/// the codebase's lazy mode.
pub(super) struct Reader<'file, 'given> {
    /// The file's facts, which hold what each statement stands in.
    pub(super) facts: &'given Facts,
    /// The file's module name, where it has one.
    pub(super) named: Option<&'file Named<'file>>,
    /// The file's search order.
    pub(super) order: usize,
    /// The modules that the file lists as lazy.
    pub(super) lazy: &'file LazyModules<'given>,
    /// The lazy mode of the codebase's runs.
    pub(super) mode: LazyMode,
}

impl Reader<'_, '_> {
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

    /// Returns each reading of `from a.b import c`, where `module` is
    /// `a.b` and `name` is `c`, and what the statement is read with: the
    /// name `a.b.c` and what it gives; or `a.b`, where `a.b.c` gives
    /// nothing at its last part, looked up in a regular package or a
    /// module, and `a.b` gives a file (2.17, 2.21); and, where `a.b` is a
    /// namespace package that lacks `c`, every package above it being a
    /// namespace package too, `a.b.c` with what `a.b` gives beside it.
    fn of_a_name<'given>(
        &self,
        module: &str,
        name: &'given str,
        lookups: &mut Lookups<'_, '_>,
    ) -> (Vec<Reading>, From<'given>) {
        let whole: Rc<str> = Rc::from(format!("{module}.{name}"));
        let module: Rc<str> = Rc::from(module);
        let of_whole = lookups.look_up(self.order, &whole);
        let of_module = lookups.look_up(self.order, &module);
        let alike = of_module.len() == of_whole.len();
        let files = |looked: &[Looked], one: bool| -> Vec<usize> {
            let given = |looked: &Looked| match (one, looked.given()) {
                (true, [_, _, ..]) => Vec::new(),
                (_, given) => given.to_vec(),
            };
            looked.iter().flat_map(given).collect()
        };
        let from = From {
            name,
            binders: files(&of_module, false),
            modules: files(&of_whole, true),
        };
        let reading = |(at, looked): (usize, Looked)| {
            let package = if alike {
                of_module.get(at)
            } else {
                of_module.first()
            };
            let package = package.filter(|package| !package.given().is_empty());
            let nothing = looked.gives == Given::Nothing;
            match (package, &looked.outside) {
                (Some(package), None) if nothing => Reading {
                    name: Rc::clone(&module),
                    looked: package.clone(),
                    package: None,
                },
                (Some(package), Some(lacking)) if *lacking == whole => Reading {
                    name: Rc::clone(&whole),
                    looked,
                    package: Some((Rc::clone(&module), package.clone())),
                },
                _ => Reading {
                    name: Rc::clone(&whole),
                    looked,
                    package: None,
                },
            }
        };
        (
            of_whole.iter().cloned().enumerate().map(reading).collect(),
            from,
        )
    }
}

impl<'given> Statement<'given> {
    /// Returns `import` read, written in the file of `reader`: each
    /// reading of the name that it is looked up by, the whole name of
    /// `import a.b.c`, and of a star the module after `from`; or the
    /// relative name as it is written, where it names nothing (2.23).
    pub(super) fn read(
        import: &'given Import,
        reader: &Reader<'_, 'given>,
        lookups: &mut Lookups<'_, '_>,
    ) -> Self {
        let within = reader.facts.within(import.within);
        let mut read = Self {
            loads: hop_word(import, &within, reader.makes_lazy(import)),
            readings: Vec::new(),
            written: None,
            from: None,
            binds: import.binds(),
            star: matches!(import.imported, Imported::Star { .. }),
            at: (import.place.line.get(), import.place.column.get()),
            in_a_body: within
                .iter()
                .any(|around| matches!(around, Within::Body(_))),
        };
        match &import.imported {
            Imported::Module { module, .. } => read.readings = plain(module, reader.order, lookups),
            Imported::Star { origin } => match from_the_top(origin, reader.named) {
                Ok(name) => read.readings = plain(&name, reader.order, lookups),
                Err(written) => read.written = Some(written),
            },
            Imported::Name { origin, name, .. } => match from_the_top(origin, reader.named) {
                Ok(module) => {
                    let (readings, from) = reader.of_a_name(&module, name, lookups);
                    read.readings = readings;
                    read.from = Some(from);
                }
                Err(written) => {
                    read.written = Some(format!("{written}{}{name}", dot(&written)));
                }
            },
        }
        read
    }

    /// Returns each reading of the statement as it is read at last: the
    /// name looked up and what it gives. Where `from a.b import c` asks a
    /// namespace package for a `c` that it lacks, that is `a.b` and what
    /// it gives where `makes` holds that one of its files may make `c`,
    /// and `a.b.c`, an external package's name, otherwise (2.21, 2.26).
    pub(super) fn read_at_last(&self, makes: &dyn Fn(usize, &str) -> bool) -> Vec<(&str, &Looked)> {
        let name = self.from.as_ref().map(|from| from.name);
        let made = |package: &Looked| {
            name.is_some_and(|name| package.given().iter().any(|file| makes(*file, name)))
        };
        let mut read: Vec<(&str, &Looked)> = Vec::with_capacity(self.readings.len());
        for reading in &self.readings {
            read.push(match &reading.package {
                Some((module, package)) if made(package) => (module, package),
                _ => (&reading.name, &reading.looked),
            });
        }
        read
    }
}
