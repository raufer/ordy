// SPDX-License-Identifier: MIT OR Apache-2.0
//! Every dotted name that gives some file of a codebase something, with every file that it gives one of them: each name read as each file reads it, on the orders that count for that file (2.19, 2.20, 2.56 and 2.59 of `docs/spec/graph.md`).

use std::collections::{BTreeMap, BTreeSet};

use super::order::{Group, NOTHING, Place};
use super::walk::{Lookups, Way};

/// One file that asks names: the project that stands first for it, its
/// place in the codebase's list, its module name, and the orders that
/// count for it among those that have that project first (2.56).
pub(super) struct Asker {
    /// The project that stands first, or none for a file of no project.
    pub(super) first: Option<u32>,
    /// The file.
    pub(super) file: usize,
    /// Its module name, where it has one.
    pub(super) module: Option<String>,
    /// The orders that count for it.
    pub(super) own: Group,
}

/// One name read, whose longer names are still to read.
struct Visit {
    /// The dotted name; empty for the name of no part.
    name: String,
    /// The name as the orders that it is read on take it.
    state: usize,
    /// The orders that it is read on with the projects in any order
    /// (2.59); none where it is read with a project first.
    any: Option<Group>,
    /// The walk under one folder that it is read in, by its number.
    under: Option<usize>,
}

/// What one walk under one folder is known by: the name that it starts
/// at, and each folder that the name is there, with whether a folder
/// outside the codebase may hold a part that it lacks.
type Under = (String, Vec<(Option<Place>, bool)>);

/// The names read so far, for the files that ask alike.
#[derive(Default)]
struct Table {
    /// Each name that gives something, with the files that it gives.
    given: BTreeMap<String, BTreeSet<usize>>,
    /// The names read, as the orders that each was read on take it.
    seen: BTreeSet<usize>,
    /// Each walk under one folder made with a project first, by what it
    /// is known by: what stands under one folder alone is the same on
    /// every order, and is walked once.
    walked: BTreeMap<Under, usize>,
    /// Those made with the projects in any order.
    walked_in_any_order: BTreeSet<Under>,
    /// For each walk of `walked`, the names under it that pass through a
    /// namespace package of which several roots hold an `__init__.py`.
    passing: Vec<Vec<String>>,
    /// The names read on every order, with the projects in any order:
    /// what such a name gives, and each longer name, holds whatever any
    /// fewer orders give.
    on_every_order: BTreeSet<String>,
    /// The names whose longer names are still to read.
    pending: Vec<Visit>,
    /// The orders that count, with the projects in any order, for the
    /// files that ask now; none until one of their names is read so.
    any: Option<BTreeSet<Group>>,
}

impl Table {
    /// Reads each name that is `visit` and one part more, a part that a
    /// folder of `visit` holds, as `class` reads it.
    fn read_below(&mut self, lookups: &mut Lookups<'_, '_>, class: &[&Asker], visit: &Visit) {
        for part in lookups.held_below(visit.state) {
            let name = if visit.name.is_empty() {
                part.to_owned()
            } else {
                format!("{}.{part}", visit.name)
            };
            let (state, passes) = lookups.longer(visit.state, part, &name);
            if passes && visit.any.is_none() {
                let passing = visit.under.and_then(|under| self.passing.get_mut(under));
                if let Some(passing) = passing {
                    passing.push(name.clone());
                }
                self.in_any_order(lookups, class, &name);
                continue;
            }
            let read = Visit {
                name,
                state,
                any: visit.any,
                under: visit.under,
            };
            self.arrive(lookups, class, read);
        }
    }

    /// Reads `name` with the projects in any order, on the orders that
    /// count so for each file of `class` (2.56, 2.59).
    fn in_any_order(&mut self, lookups: &mut Lookups<'_, '_>, class: &[&Asker], name: &str) {
        let counted = |asker: &&Asker| lookups.counted(None, asker.file, asker.module.as_deref());
        let groups = match &self.any {
            Some(groups) => groups.clone(),
            None => class.iter().map(counted).collect(),
        };
        let covered = self.on_every_order.contains(name);
        for group in groups.iter().filter(|group| **group == NOTHING || !covered) {
            let read = Visit {
                name: name.to_owned(),
                state: lookups.look_up(None, *group, name),
                any: Some(*group),
                under: None,
            };
            self.arrive(lookups, class, read);
        }
        self.any = Some(groups);
    }

    /// Keeps what the name of `visit` gives, and its longer names to
    /// read, unless they were read: as the same orders take it, or under
    /// the one folder that the name is on each of them.
    fn arrive(&mut self, lookups: &mut Lookups<'_, '_>, class: &[&Asker], mut visit: Visit) {
        let ways = lookups.ways(visit.state);
        let live: Vec<&Way> = ways.iter().filter(|way| way.lacks.is_none()).collect();
        if live.is_empty() {
            return;
        }
        let files = live.iter().filter_map(|way| way.gives());
        self.given
            .entry(visit.name.clone())
            .or_default()
            .extend(files);
        if visit.any == Some(NOTHING) {
            self.on_every_order.insert(visit.name.clone());
        }
        if !self.seen.insert(visit.state) {
            return;
        }
        if visit.under.is_none() && live.iter().all(|way| way.path.closed()) {
            let place = |way: &&Way| (way.path.places().next().copied(), way.open);
            let mut places: Vec<(Option<Place>, bool)> = live.iter().map(place).collect();
            places.sort_unstable();
            places.dedup();
            let under = (visit.name.clone(), places);
            if visit.any.is_some() {
                if self.walked.contains_key(&under) || !self.walked_in_any_order.insert(under) {
                    return;
                }
            } else if let Some(walk) = self.walked.get(&under) {
                let passing = self.passing.get(*walk).cloned().unwrap_or_default();
                for name in passing {
                    self.in_any_order(lookups, class, &name);
                }
                return;
            } else {
                visit.under = Some(self.passing.len());
                self.walked.insert(under, self.passing.len());
                self.passing.push(Vec::new());
            }
        }
        self.pending.push(visit);
    }
}

/// Returns every dotted name that gives one of `askers` something, each
/// once, with every file that it gives one of them: for the files that
/// ask alike, a walk from the roots through each package, which asks
/// each part that one of its folders holds, on the orders that count for
/// them with their own project first; and, from the first name that
/// passes through a namespace package of which several roots hold an
/// `__init__.py`, on those that count with the projects in any order
/// (2.59). The files for which every allowed order counts ask first:
/// a name that they read on every order needs no reading on fewer.
/// A name with no file gives a package with no file.
pub(super) fn given(
    lookups: &mut Lookups<'_, '_>,
    askers: &[Asker],
) -> BTreeMap<String, BTreeSet<usize>> {
    let mut classes: BTreeMap<(Group, Option<u32>), Vec<&Asker>> = BTreeMap::new();
    for asker in askers {
        let class = classes.entry((asker.own, asker.first)).or_default();
        class.push(asker);
    }
    let mut table = Table::default();
    for ((own, first), class) in &classes {
        table.any = None;
        let top = Visit {
            name: String::new(),
            state: lookups.top(*first, *own),
            any: first.is_none().then_some(*own),
            under: None,
        };
        table.pending.push(top);
        while let Some(visit) = table.pending.pop() {
            table.read_below(lookups, class, &visit);
        }
    }
    table.given
}
