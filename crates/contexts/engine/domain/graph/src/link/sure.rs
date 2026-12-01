// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whether the file of `a.b` loads the file of `a.b.c` on every order of a way: a statement of its own that stands at import names that file or loads it on the way, the file read as the module that each order runs it as (2.24 and 2.52 of `docs/spec/graph.md`).

use std::collections::{BTreeMap, BTreeSet};

use facts::Imported;

use super::codebase::Codebase;
use super::names::Named;
use super::order::{Assumed, Group};
use super::statement::{Statement, asked};
use super::walk::Lookups;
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
    /// Each file's imports, by the file's place.
    pub(super) statements: &'asking [Vec<Statement<'given>>],
    /// The project that stands first on the orders asked of, or none
    /// where the projects stand in any order.
    pub(super) first: Option<u32>,
}

/// One file asked whether it loads another: the names that the roots give
/// it, the deepest root's first, and its imports that stand at import.
struct Binder<'given> {
    /// The file, by its place in the codebase's list.
    file: usize,
    /// The names that the roots give it.
    names: Vec<Named<'given>>,
    /// Its imports that stand at import.
    at_import: Vec<&'given Imported>,
}

impl<'given> Asking<'_, '_, 'given> {
    /// Returns the file at `file` as one that is asked what it loads.
    fn binder(&self, file: usize) -> Binder<'given> {
        let path = self.codebase.files.get(file).map(|file| file.path);
        let roots = self.lookups.index().roots();
        let own = self.statements.get(file).map(Vec::as_slice);
        let at_import = own.unwrap_or_default().iter();
        let at_import = at_import.filter(|statement| statement.loads == Loads::AtImport);
        Binder {
            file,
            names: path.map_or_default(|path| Named::under(path, roots)),
            at_import: at_import
                .map(|statement| &statement.import.imported)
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
        let mut group = group;
        if let Some(named) = module {
            let state = self.lookups.look_up(self.first, group, &named.module());
            let ways = self.lookups.ways(state);
            if !ways.iter().all(|way| way.gives() == Some(binder.file)) {
                return None;
            }
            let groups: Vec<Group> = ways.iter().map(|way| way.group).collect();
            group = self.lookups.orders.union(&groups);
        }
        let mut on_some = false;
        for imported in &binder.at_import {
            let Ok(asked) = asked(imported, module) else {
                continue;
            };
            let state = self.lookups.look_up(self.first, group, &asked.name);
            let ways = self.lookups.ways(state);
            if ways.iter().all(|way| way.loads(target)) {
                return Some(true);
            }
            let met = |way: &super::walk::Way| way.loads(target) || way.some.contains(&target);
            on_some |= ways.iter().any(met);
        }
        (!on_some).then_some(false)
    }

    /// Returns each way in which an order that assumes `assumed` runs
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
    /// orders of that way.
    fn one_loads(
        &mut self,
        binder: &Binder<'given>,
        module: Option<&Named<'given>>,
        target: usize,
        assumed: Assumed,
    ) -> bool {
        let mut owed = vec![(0_usize, assumed)];
        let mut seen = BTreeSet::new();
        while let Some((at, assumed)) = owed.pop() {
            if !seen.insert((at, assumed)) {
                continue;
            }
            let Some(imported) = binder.at_import.get(at) else {
                return false;
            };
            let Ok(asked) = asked(imported, module) else {
                owed.push((at + 1, assumed));
                continue;
            };
            let only = self.lookups.orders.only(assumed);
            let state = self.lookups.each_way(self.first, only, &asked.name);
            let ways = self.lookups.ways(state);
            for way in ways.iter().filter(|way| !way.loads(target)) {
                let members = self.lookups.orders.members(way.group);
                owed.extend(members.iter().map(|member| (at + 1, *member)));
            }
        }
        true
    }
}

impl Sure {
    /// Returns whether the file `binder` loads the file `target` on
    /// every order of `group` (2.24): where a statement of its own that
    /// stands at import names that file or loads it on the way, the
    /// file read as the module that the order runs it as.
    pub(super) fn loads(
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
