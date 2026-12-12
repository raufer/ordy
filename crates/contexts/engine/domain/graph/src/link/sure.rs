// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whether, on some order of a way, the file of `a.b` makes the name `c` without loading the file of `a.b.c`: it makes the name where it defines it, or where an import of its own that binds it names another file on that order; and it loads the module where a statement of its own that stands at import names that file or loads it on the way, the file read, on each order, as the module of the first of its names under the roots for which that order gives it; a statement `from a.b import c` of its own by whose line the file may have made the name `c` loads only what it loads before the last part of its name (2.24 and 2.52 of `docs/spec/graph.md`).

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};

use facts::Imported;

use super::codebase::Codebase;
use super::fold::named;
use super::makes::{GETATTR, Makes};
use super::names::Named;
use super::order::{Assumed, Group};
use super::statement::{Statement, asked};
use super::walk::{Lookups, Way};
use crate::edge::Loads;

/// The answers given so far to whether one file loads another.
#[derive(Default)]
pub(super) struct Sure {
    /// On every order of a group, with a project first.
    on_every: BTreeMap<(Option<u32>, usize, usize, Group), bool>,
    /// On every order that assumes one set of pairs.
    on_each: BTreeMap<(Option<u32>, usize, usize, Assumed), bool>,
}

/// What a question of 2.24 is put to: the lookups of a codebase, and each
/// file's imports as they are written.
pub(super) struct Asking<'asking, 'index, 'given> {
    /// The lookups.
    pub(super) lookups: &'asking mut Lookups<'index, 'given>,
    /// The codebase.
    pub(super) codebase: &'asking Codebase<'given>,
    /// Each file's imports and what it makes, as far as they are read.
    pub(super) known: Known<'asking, 'given>,
    /// The project that stands first on the orders asked of, or none
    /// where the projects stand in any order.
    pub(super) first: Option<u32>,
}

/// What linking knows of each file, by the file's place: its imports as
/// they are written and what it makes whatever the order, where its facts
/// are read. A file whose facts are not read is known to hold neither,
/// and asking it notes the file among those whose facts are wanted, so
/// that no answer is ever given from facts that were not read.
#[derive(Clone, Copy)]
pub(super) struct Known<'known, 'given> {
    /// Each file's imports.
    pub(super) statements: &'known [Vec<Statement<'given>>],
    /// What each file makes whatever the order.
    pub(super) makes: &'known [Makes<'given>],
    /// Whether each file's facts are read.
    pub(super) read: &'known [bool],
    /// The files whose facts were not read and were asked for so far.
    pub(super) wanted: &'known Cell<BTreeSet<usize>>,
}

impl<'known, 'given> Known<'known, 'given> {
    /// Notes the file at `file` among those whose facts are wanted, where
    /// they are not read.
    fn asked(self, file: usize) {
        if !self.read.get(file).copied().unwrap_or(true) {
            let mut wanted = self.wanted.take();
            wanted.insert(file);
            self.wanted.set(wanted);
        }
    }

    /// Returns the imports of the file at `file`, as they are written.
    fn statements(self, file: usize) -> &'known [Statement<'given>] {
        self.asked(file);
        self.statements.get(file).map_or_default(Vec::as_slice)
    }

    /// Returns what the file at `file` makes whatever the order.
    fn makes(self, file: usize) -> Option<&'known Makes<'given>> {
        self.asked(file);
        self.makes.get(file)
    }
}

/// Returns whether the file at `file` may make the name `name` at its
/// top level, where no module of that name is named (2.21, 2.24): it
/// defines the name, as `known` says, or one of its imports binds it.
pub(super) fn may_make(known: Known<'_, '_>, file: usize, name: &str) -> bool {
    let defines = known.makes(file).is_some_and(|file| file.defines(name));
    defines
        || known
            .statements(file)
            .iter()
            .any(|statement| statement.makes() == Some(name))
}

/// One file asked whether it loads another: the names that the roots give
/// it, the deepest root's first, and its imports that stand at import.
struct Binder<'given> {
    /// The file, by its place in the codebase's list.
    file: usize,
    /// The names that the roots give it.
    names: Vec<Named<'given>>,
    /// Its imports that stand at import.
    at_import: Vec<AtImport<'given>>,
}

/// One import of a file that stands at import, as it is asked whether it
/// loads a file.
struct AtImport<'given> {
    /// What the import names.
    imported: &'given Imported,
    /// Whether it is `from a.b import c` in a file that may have made the
    /// name `c` by the line on which its statement starts, `__getattr__`
    /// bound by then among the ways: Python then
    /// takes the name from the module and does not load what the whole
    /// name gives (2.24).
    bound_before: bool,
}

impl AtImport<'_> {
    /// Returns whether every order of `way`, a way of the name that the
    /// import is looked up by, loads the file `target` by it: before the
    /// last part alone, where the name imported may be bound before the
    /// statement.
    fn loads(&self, way: &Way, target: usize) -> bool {
        if self.bound_before {
            way.loads_before_the_last(target)
        } else {
            way.loads(target)
        }
    }
}

impl<'given> Asking<'_, '_, 'given> {
    /// Returns each import of the file at `file` that binds the name
    /// `name` at its top level (2.24).
    fn binding(&self, file: usize, name: &str) -> Vec<&'given Imported> {
        let own = self.known.statements(file).iter();
        let binding = own.filter(|statement| statement.makes() == Some(name));
        binding
            .map(|statement| &statement.import.imported)
            .collect()
    }

    /// Returns whether each import of `binding`, written in `binder`,
    /// names the file `target` on every order of `group`, where the ways
    /// that are alike say so as one: true where each names it on each
    /// way, false where one of them names nothing, so that the file is
    /// read as making the name on every order, and none where one of
    /// them names the file on some ways alone or on none, or where the
    /// orders run the file as more than the module of its first name.
    fn each_names(
        &mut self,
        binder: &Binder<'given>,
        binding: &[&'given Imported],
        target: usize,
        group: Group,
    ) -> Option<bool> {
        let module = binder.names.first();
        if let Some(named) = module {
            let state = self.lookups.look_up(self.first, group, &named.module());
            let ways = self.lookups.ways(state);
            if !ways.iter().all(|way| way.gives() == Some(binder.file)) {
                return None;
            }
        }
        let known = self.known;
        let may_make = |file: usize, name: &str| may_make(known, file, name);
        let mut each = true;
        for imported in binding {
            let Ok(asked) = asked(imported, module) else {
                return Some(false);
            };
            let outcomes =
                self.lookups
                    .imported((self.first, group), None, &asked.name, asked.from);
            let names =
                |(_, way): &(Option<usize>, &Way)| named(way, &asked, &may_make) == Some(target);
            let naming = outcomes.ways().filter(names).count();
            each &= naming == outcomes.ways().count();
        }
        each.then_some(true)
    }

    /// Returns whether, on every order that assumes `assumed`, each
    /// import of `binding`, written in `binder`, names the file
    /// `target`, or else a statement of the file that stands at import
    /// names that file or loads it on the way: each way of an import
    /// that names another file owes the load to the file's statements,
    /// on the orders of that way, and each that names the file passes
    /// its orders to the import after it.
    fn names_or_loads(
        &mut self,
        binder: &Binder<'given>,
        binding: &[&'given Imported],
        target: usize,
        assumed: Assumed,
    ) -> bool {
        let known = self.known;
        let may_make = |file: usize, name: &str| may_make(known, file, name);
        for (run, assumed) in self.runs_as(binder, assumed) {
            let module = run.and_then(|at| binder.names.get(at));
            let mut left = vec![(0_usize, assumed)];
            while let Some((at, assumed)) = left.pop() {
                let Some(imported) = binding.get(at) else {
                    continue;
                };
                let Ok(asked) = asked(imported, module) else {
                    if !self.one_loads(binder, module, target, assumed) {
                        return false;
                    }
                    continue;
                };
                let only = self.lookups.orders.only(assumed);
                let outcomes =
                    self.lookups
                        .imported((self.first, only), None, &asked.name, asked.from);
                for (_, way) in outcomes.ways() {
                    let names = named(way, &asked, &may_make) == Some(target);
                    for member in self.lookups.orders.members(way.group).iter() {
                        if names {
                            left.push((at + 1, *member));
                        } else if !self.one_loads(binder, module, target, *member) {
                            return false;
                        }
                    }
                }
            }
        }
        true
    }

    /// Returns the file at `file` as one that is asked what it loads.
    fn binder(&self, file: usize) -> Binder<'given> {
        let path = self.codebase.files.get(file).map(|file| file.path);
        let roots = self.lookups.index().roots();
        let own = self.known.statements(file);
        let makes = self.known.makes(file);
        let bound_before = |statement: &Statement<'given>| {
            let Imported::Name { name, .. } = &statement.import.imported else {
                return false;
            };
            let line = statement.at.0;
            let binds = |other: &Statement<'_>| {
                let makes = [Some(name.as_str()), Some(GETATTR)].contains(&other.makes());
                !std::ptr::eq(other, statement) && other.at.0 <= line && makes
            };
            makes.is_some_and(|makes| makes.defines_by(name, line)) || own.iter().any(binds)
        };
        let at_import = own.iter();
        let at_import = at_import.filter(|statement| statement.loads == Loads::AtImport);
        Binder {
            file,
            names: path.map_or_default(|path| Named::under(path, roots)),
            at_import: at_import
                .map(|statement| AtImport {
                    imported: &statement.import.imported,
                    bound_before: bound_before(statement),
                })
                .collect(),
        }
    }

    /// Returns whether `binder` loads the file `target` on every order of
    /// `group`, where the ways that are alike say so as one: it does
    /// where each way of one of its statements loads the file on every
    /// order, and does not where no way of any loads it on some. None
    /// where the ways do not say, or where the orders run the file as
    /// more than the module of its first name.
    fn on_every(&mut self, binder: &Binder<'given>, target: usize, group: Group) -> Option<bool> {
        let module = binder.names.first();
        if let Some(named) = module {
            let state = self.lookups.look_up(self.first, group, &named.module());
            let ways = self.lookups.ways(state);
            // The ways part the orders of the group among them: where
            // each gives the file, each order reads it as that module.
            if !ways.iter().all(|way| way.gives() == Some(binder.file)) {
                return None;
            }
        }
        let mut on_some = false;
        for import in &binder.at_import {
            let Ok(asked) = asked(import.imported, module) else {
                continue;
            };
            let state = self.lookups.look_up(self.first, group, &asked.name);
            let ways = self.lookups.ways(state);
            if ways.iter().all(|way| import.loads(way, target)) {
                return Some(true);
            }
            let met = |way: &Way| import.loads(way, target) || way.some.contains(&target);
            on_some |= ways.iter().any(met);
        }
        (!on_some).then_some(false)
    }

    /// Returns each way in which an order that assumes `assumed` reads
    /// `binder`: as the module of the first of its names by which that
    /// order gives the file, by that name's place, or as no module, with
    /// what is then assumed (1.10).
    fn runs_as(
        &mut self,
        binder: &Binder<'given>,
        assumed: Assumed,
    ) -> Vec<(Option<usize>, Assumed)> {
        let mut runs = Vec::new();
        let mut asked = vec![(0_usize, assumed)];
        while let Some((at, assumed)) = asked.pop() {
            let Some(named) = binder.names.get(at) else {
                runs.push((None, assumed));
                continue;
            };
            let only = self.lookups.orders.only(assumed);
            let state = self.lookups.each_way(self.first, only, &named.module());
            for way in self.lookups.ways(state).iter() {
                let gives = way.gives() == Some(binder.file);
                for member in self.lookups.orders.members(way.group).iter() {
                    if gives {
                        runs.push((Some(at), *member));
                    } else {
                        asked.push((at + 1, *member));
                    }
                }
            }
        }
        runs
    }

    /// Returns whether, on every order that assumes `assumed`, one of
    /// the imports of `binder` that stand at import names the file
    /// `target` or loads it on the way, each read in a file that those
    /// orders run as the module `module`: each way of the first that
    /// does not load the file owes it to the imports after it, on the
    /// orders of that way. An import by whose line the file may have
    /// made the name that it imports loads what it loads before the last
    /// part of its name alone.
    fn one_loads(
        &mut self,
        binder: &Binder<'given>,
        module: Option<&Named<'given>>,
        target: usize,
        assumed: Assumed,
    ) -> bool {
        let mut owed = vec![(0_usize, assumed)];
        while let Some((at, assumed)) = owed.pop() {
            let Some(import) = binder.at_import.get(at) else {
                return false;
            };
            let Ok(asked) = asked(import.imported, module) else {
                owed.push((at + 1, assumed));
                continue;
            };
            let only = self.lookups.orders.only(assumed);
            let state = self.lookups.each_way(self.first, only, &asked.name);
            let ways = self.lookups.ways(state);
            for way in ways.iter().filter(|way| !import.loads(way, target)) {
                let members = self.lookups.orders.members(way.group);
                owed.extend(members.iter().map(|member| (at + 1, *member)));
            }
        }
        true
    }
}

impl Sure {
    /// Returns whether, on some order of `group`, the file `binder`
    /// makes the name `name` at its top level without loading the file
    /// `target` (2.24, 2.52): it makes the name on every order where it
    /// defines it, and on the orders on which an import of its own that
    /// binds the name names another file than `target`.
    pub(super) fn unsure(
        &mut self,
        asking: &mut Asking<'_, '_, '_>,
        binder: usize,
        name: &str,
        target: usize,
        group: Group,
    ) -> bool {
        if asking
            .known
            .makes(binder)
            .is_some_and(|file| file.defines(name))
        {
            return !self.loads(asking, binder, target, group);
        }
        let binding = asking.binding(binder, name);
        if binding.is_empty() {
            return false;
        }
        let held = asking.binder(binder);
        match asking.each_names(&held, &binding, target, group) {
            Some(true) => false,
            Some(false) => !self.loads(asking, binder, target, group),
            None => {
                let members = asking.lookups.orders.members(group);
                let mut members = members.iter();
                members.any(|assumed| !asking.names_or_loads(&held, &binding, target, *assumed))
            }
        }
    }

    /// Returns whether the file `binder` loads the file `target` on
    /// every order of `group` (2.24): where a statement of its own that
    /// stands at import names that file or loads it on the way, the
    /// file read, on each order, as the module of the first of its names
    /// under the roots for which that order gives it.
    fn loads(
        &mut self,
        asking: &mut Asking<'_, '_, '_>,
        binder: usize,
        target: usize,
        group: Group,
    ) -> bool {
        let key = (asking.first, binder, target, group);
        if let Some(known) = self.on_every.get(&key) {
            return *known;
        }
        let binder = asking.binder(binder);
        let loads = asking.on_every(&binder, target, group).unwrap_or_else(|| {
            let members = asking.lookups.orders.members(group);
            let mut members = members.iter();
            members.all(|assumed| self.on_each(asking, &binder, target, *assumed))
        });
        self.on_every.insert(key, loads);
        loads
    }

    /// Returns whether `binder` loads the file `target` on every order
    /// that assumes `assumed`, each way of its names and of its imports
    /// kept apart.
    fn on_each<'given>(
        &mut self,
        asking: &mut Asking<'_, '_, 'given>,
        binder: &Binder<'given>,
        target: usize,
        assumed: Assumed,
    ) -> bool {
        let key = (asking.first, binder.file, target, assumed);
        if let Some(known) = self.on_each.get(&key) {
            return *known;
        }
        let runs = asking.runs_as(binder, assumed);
        let loads = runs.into_iter().all(|(named, assumed)| {
            let module = named.and_then(|at| binder.names.get(at));
            asking.one_loads(binder, module, target, assumed)
        });
        self.on_each.insert(key, loads);
        loads
    }
}
