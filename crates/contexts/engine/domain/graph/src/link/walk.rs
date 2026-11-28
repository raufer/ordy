// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a dotted name gives a file, looked up part by part in the file's search order, each prefix read once for each order; and every dotted name that gives some file of the codebase something (2.19, 2.20 and 2.39 to 2.50 of `docs/spec/graph.md`).

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use super::lookup::{Lookup, Part};
use super::order::{Order, Place};

/// The files of each part of a name that gives any, from the first part
/// on.
pub(super) type Met = Rc<[Rc<[usize]>]>;

/// What a dotted name gives a file: a file, by its place in the codebase's
/// list, several, a package with no file, or nothing (2.19, 2.20, 2.41).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Given {
    /// One file: a package's `__init__.py`, or a module.
    File(usize),
    /// The several `__init__.py` files that bear a namespace package's
    /// name, in the order of its portions.
    Several(Rc<[usize]>),
    /// A package with no file: a namespace package that no `__init__.py`
    /// bears.
    Package,
    /// Nothing: some part of the name is held nowhere.
    Nothing,
}

/// A dotted name looked up for a file, as one reading takes it: what it
/// gives, and what was met on the way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Looked {
    /// The files of each shorter prefix of the name that gives any, from
    /// the first part on: the packages that Python loads on the way.
    pub(super) on_the_way: Met,
    /// What the whole name gives.
    pub(super) gives: Given,
    /// Whether the name's first part gives something: where it gives
    /// nothing, the name is an external package's. A first part that is
    /// empty, which no statement writes, is no package's.
    pub(super) first: bool,
    /// The external package that the name is of, where it gives nothing
    /// at a later part and each package above that part is a namespace
    /// package: the dotted name down to that part (2.26).
    /// `a_part_lacking_under_a_regular_package_is_a_missing_import` of
    /// `tests/bounds.rs` holds that a regular package above ends it.
    pub(super) outside: Option<Rc<str>>,
}

impl Looked {
    /// Returns the files that the name gives: one, several, or none.
    pub(super) fn given(&self) -> &[usize] {
        match &self.gives {
            Given::File(file) => std::slice::from_ref(file),
            Given::Several(files) => files,
            Given::Package | Given::Nothing => &[],
        }
    }

    /// Returns whether the name gives nothing at a later part that no
    /// portion outside the codebase may hold, a part looked up in a
    /// module or under a regular package: what a missing import is
    /// written for (2.27).
    pub(super) fn lacks(&self) -> bool {
        self.gives == Given::Nothing && self.first && self.outside.is_none()
    }
}

/// A name being looked up, in one reading: still going, or ended.
#[derive(Clone, Debug)]
enum Walk {
    /// The last part taken, and the files met before it.
    Live(Part, Met),
    /// What the name gives: nothing.
    Ended(Looked),
}

/// A prefix of a dotted name, read in one search order: each of its
/// readings, and each longer prefix that was read from it.
#[derive(Debug)]
struct State {
    /// The search order.
    order: usize,
    /// How many parts the prefix holds.
    parts: usize,
    /// The readings.
    walks: Vec<Walk>,
    /// The prefix with one more part, by that part.
    next: BTreeMap<Box<str>, usize>,
}

/// The names looked up in one codebase, each prefix read once for each
/// search order.
pub(super) struct Lookups<'index, 'given> {
    /// What the names are looked up in.
    index: &'index Lookup<'given>,
    /// The prefixes read: first, at each order's own number, the name of
    /// no part in that order.
    states: Vec<State>,
}

impl<'index, 'given> Lookups<'index, 'given> {
    /// Returns the names of `index`, none looked up.
    pub(super) fn new(index: &'index Lookup<'given>) -> Self {
        let none: Met = Rc::from([]);
        let start = |(order, searched): (usize, &Order)| {
            let roots = Part::roots(Rc::clone(searched.places()));
            State {
                order,
                parts: 0,
                walks: vec![Walk::Live(roots, Rc::clone(&none))],
                next: BTreeMap::new(),
            }
        };
        Self {
            index,
            states: index.orders().iter().enumerate().map(start).collect(),
        }
    }

    /// Returns what the codebase is looked up in.
    pub(super) const fn index(&self) -> &'index Lookup<'given> {
        self.index
    }

    /// Returns the prefix `prefix`, which is the one at `from` and then
    /// `part`, read: each reading that has ended stays as it is, and each
    /// other takes the part in its places, once for each reading of the
    /// part, or ends where the part is nothing there.
    fn step(&mut self, from: usize, part: &str, prefix: &str) -> usize {
        let Some(state) = self.states.get(from) else {
            return from;
        };
        if let Some(next) = state.next.get(part) {
            return *next;
        }
        if state
            .walks
            .iter()
            .all(|walk| matches!(walk, Walk::Ended(_)))
        {
            return from;
        }
        let Some(order) = self.index.orders().get(state.order) else {
            return from;
        };
        let mut walks = Vec::new();
        for walk in &state.walks {
            let (last, before) = match walk {
                Walk::Ended(_) => {
                    walks.push(walk.clone());
                    continue;
                }
                Walk::Live(last, before) => (last, before),
            };
            let met: Met = if last.files.is_empty() {
                Rc::clone(before)
            } else {
                let files = std::iter::once(Rc::clone(&last.files));
                before.iter().cloned().chain(files).collect()
            };
            let taken = self.index.part_in(order, last, part);
            if taken.is_empty() {
                let lacking = state.parts > 0 && last.reaches_outside;
                walks.push(Walk::Ended(Looked {
                    on_the_way: Rc::clone(&met),
                    gives: Given::Nothing,
                    first: state.parts > 0 || part.is_empty(),
                    outside: lacking.then(|| Rc::from(prefix)),
                }));
            }
            let live = |part| Walk::Live(part, Rc::clone(&met));
            walks.extend(taken.into_iter().map(live));
        }
        let read = State {
            order: state.order,
            parts: state.parts + 1,
            walks,
            next: BTreeMap::new(),
        };
        let next = self.states.len();
        self.states.push(read);
        if let Some(state) = self.states.get_mut(from) {
            state.next.insert(part.into(), next);
        }
        next
    }

    /// Returns what the dotted `name` gives a file whose search order is
    /// `order`, one reading or several: its first part looked up in the
    /// roots, in that order, and each later part in the package that the
    /// part before it gave; a part looked up in a module, or after a part
    /// that gave nothing, gives nothing (2.19, 2.20). There is one
    /// reading, save where several places hold a module or a regular
    /// package of a part and it is not known which Python takes: where
    /// the file's own project holds none and several projects do, and
    /// where several portions do of a namespace package whose first
    /// portion is not known; then one for each (2.44, 2.45, 2.48). Each such reading
    /// takes a module or a regular package there, so none names an
    /// external package: a part lacking further on stands under a
    /// regular package, which
    /// `no_reading_of_a_statement_read_in_several_projects_names_an_external_package`
    /// of `tests/bounds.rs` holds.
    pub(super) fn look_up(&mut self, order: usize, name: &str) -> Vec<Looked> {
        let mut state = order;
        let mut end = 0;
        for part in name.split('.') {
            end += part.len();
            state = self.step(state, part, name.get(..end).unwrap_or(name));
            end += 1;
        }
        let walks = self.states.get(state).map(|state| state.walks.as_slice());
        let looked = |walk: &Walk| match walk {
            Walk::Ended(looked) => looked.clone(),
            Walk::Live(last, before) => Looked {
                on_the_way: Rc::clone(before),
                gives: match *last.files {
                    [] => Given::Package,
                    [file] => Given::File(file),
                    _ => Given::Several(Rc::clone(&last.files)),
                },
                first: true,
                outside: None,
            },
        };
        walks.unwrap_or_default().iter().map(looked).collect()
    }

    /// Returns every dotted name that gives some file of the codebase
    /// something, each once, with every file that it gives one of them:
    /// a walk in each search order, from the roots through each package,
    /// that asks each part that one of its folders holds. A name with no
    /// file gives a package with no file. What stands under one folder
    /// alone is the same in every order, and is walked once.
    pub(super) fn names(&mut self) -> BTreeMap<String, BTreeSet<usize>> {
        let mut names: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
        let mut walked: BTreeSet<(String, Vec<Place>)> = BTreeSet::new();
        let orders = self.index.orders().len();
        let mut packages: Vec<(String, usize)> =
            (0..orders).map(|at| (String::new(), at)).collect();
        while let Some((package, state)) = packages.pop() {
            let live = |walk: &Walk| match walk {
                Walk::Live(last, _) => Some(last.clone()),
                Walk::Ended(_) => None,
            };
            let lasts = |state: &State| state.walks.iter().filter_map(live).collect::<Vec<Part>>();
            let here = self.states.get(state).map_or_default(lasts);
            let parts: BTreeSet<&str> = here
                .iter()
                .flat_map(|last| self.index.held_in(&last.places))
                .collect();
            for part in parts {
                let name = if package.is_empty() {
                    part.to_owned()
                } else {
                    format!("{package}.{part}")
                };
                let next = self.step(state, part, &name);
                let taken = self.states.get(next).map_or_default(lasts);
                if taken.is_empty() {
                    continue;
                }
                let given = names.entry(name.clone()).or_default();
                given.extend(taken.iter().flat_map(|last| last.files.iter().copied()));
                let alone = match taken.as_slice() {
                    [last] if last.places.len() == 1 => Some(last.places.to_vec()),
                    _ => None,
                };
                let again = alone.is_some_and(|places| !walked.insert((name.clone(), places)));
                if !again && taken.iter().any(|last| !last.places.is_empty()) {
                    packages.push((name, next));
                }
            }
        }
        names
    }
}
