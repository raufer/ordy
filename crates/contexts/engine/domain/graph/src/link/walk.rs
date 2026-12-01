// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a dotted name gives, looked up part by part as a tree of choices, with no order of the roots gone over: each way carries what it assumes of the order, and the ways that came to one place are one way, with the files that each of them met and those that some met (2.19, 2.20, 2.36, 2.38, 2.54 and 2.59 of `docs/spec/graph.md`).

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use super::lookup::{Lookup, Path, Stands, Taken};
use super::order::{Group, NOTHING, Orders};

/// One way in which the orders of a group take a prefix of a dotted name
/// (2.54): what the last part taken is, where the next is looked up, and
/// what was met on the way.
#[derive(Clone, Debug)]
pub(super) struct Way {
    /// Where the part after the last one taken is looked up.
    pub(super) path: Path,
    /// What the last part taken is; none before any is taken.
    pub(super) part: Option<Stands>,
    /// How many parts were taken, where the part after them gave
    /// nothing; none while every part gives something.
    pub(super) lacks: Option<usize>,
    /// Whether every part taken is a namespace package, so that a folder
    /// outside the codebase may hold a part that the last one lacks
    /// (2.26, 2.55).
    pub(super) open: bool,
    /// Whether the name passes through a namespace package of which
    /// several roots hold an `__init__.py`, which several projects give
    /// (2.59).
    pub(super) passes: bool,
    /// The file of the longest prefix that gives one.
    pub(super) last: Option<usize>,
    /// The files that every order of the way loads, in their order.
    pub(super) every: Rc<[usize]>,
    /// The files that some of its orders load and others do not.
    pub(super) some: Rc<[usize]>,
    /// The orders of the way: what each assumes.
    pub(super) group: Group,
}

/// What tells two ways of one prefix apart: all but the files met and
/// the orders.
type Alike = (
    Option<usize>,
    Path,
    Option<Stands>,
    (bool, bool),
    Option<usize>,
);

impl Way {
    /// Returns the file that the last part taken is, where it is one:
    /// also where the part after it gave nothing.
    pub(super) fn file(&self) -> Option<usize> {
        self.part.and_then(Stands::file)
    }

    /// Returns the file that the last part taken is, where the name gives
    /// one on this way: none where a part gave nothing.
    pub(super) fn gives(&self) -> Option<usize> {
        self.file().filter(|_| self.lacks.is_none())
    }

    /// Returns whether every order of the way loads `file`.
    pub(super) fn loads(&self, file: usize) -> bool {
        self.every.binary_search(&file).is_ok()
    }

    /// Returns what tells this way from another of its prefix.
    fn alike(&self) -> Alike {
        let known = (self.open, self.passes);
        let path = self.path.clone();
        (self.lacks, path, self.part, known, self.last)
    }

    /// Returns this way with the part that `stands` taken on the orders
    /// of `group`, the next looked up in `path`.
    fn taking(&self, stands: Stands, path: Path, group: Group) -> Self {
        let file = stands.file();
        let mut every = self.every.to_vec();
        every.extend(file);
        every.sort_unstable();
        Self {
            path,
            part: Some(stands),
            lacks: None,
            open: self.open && stands.namespace(),
            passes: self.passes,
            last: file.or(self.last),
            every: every.into(),
            some: Rc::clone(&self.some),
            group,
        }
    }
}

/// Returns the ways of `ways` that are alike as one way each: with the
/// files that each of them loads on every order, those that some of them
/// load, and the orders of them all.
fn merged(ways: Vec<Way>, orders: &mut Orders) -> Vec<Way> {
    if ways.len() < 2 {
        return ways;
    }
    let mut alike: BTreeMap<Alike, Vec<Way>> = BTreeMap::new();
    for way in ways {
        alike.entry(way.alike()).or_default().push(way);
    }
    let one = |same: Vec<Way>| {
        let mut ways = same.iter();
        let first = ways.next()?;
        if same.len() == 1 {
            return Some(first.clone());
        }
        let mut every: Vec<usize> = first.every.to_vec();
        every.retain(|file| same.iter().all(|way| way.loads(*file)));
        let mut some: BTreeSet<usize> = BTreeSet::new();
        for way in &same {
            some.extend(way.every.iter().chain(way.some.iter()));
        }
        let some = some.into_iter().filter(|file| !every.contains(file));
        let groups: Vec<Group> = same.iter().map(|way| way.group).collect();
        Some(Way {
            every: every.clone().into(),
            some: some.collect(),
            group: orders.union(&groups),
            ..first.clone()
        })
    };
    alike.into_values().filter_map(one).collect()
}

/// A name read after each way of a prefix, apart for each of them: with
/// each way of the longer name, the file that the last part of the prefix
/// is on the way that it comes from, where it is one.
pub(super) type After = Rc<[(Option<usize>, Way)]>;

/// An import as the orders of a group take the name that it is looked up
/// by (2.54): each way of the whole name; or, for `from a.b import c`,
/// each way of `a.b.c` apart for each way of `a.b`.
pub(super) struct Outcomes {
    /// The project that stands first on those orders, or none where the
    /// projects stand in any order.
    pub(super) first: Option<u32>,
    /// The ways of the whole name, for an import that is no `from a.b
    /// import c`.
    whole: Rc<[Way]>,
    /// The ways of `a.b.c`, each with the file of `a.b` on it.
    after: After,
}

impl Outcomes {
    /// Returns each way, with the file that it gives for the name less
    /// its last part where the import is `from a.b import c`.
    pub(super) fn ways(&self) -> impl Iterator<Item = (Option<usize>, &Way)> {
        let whole = self.whole.iter().map(|way| (None, way));
        whole.chain(self.after.iter().map(|(module, way)| (*module, way)))
    }
}

/// How the ways of a prefix are kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Kept {
    /// Those that are alike as one way, with the files that each of them
    /// met and those that some met.
    AsOne,
    /// Each apart, one for each thing that an order assumes.
    Apart,
}

/// How far a name is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Until {
    /// To its last part.
    TheEnd,
    /// To the first prefix of which a way passes through a namespace
    /// package of which several roots hold an `__init__.py` (2.59).
    ItPasses,
}

/// A prefix of a dotted name, looked up on the orders of one group: each
/// way that they take it, and each longer prefix that was read from it.
struct State {
    /// The project that stands first on those orders, or none where the
    /// projects stand in any order.
    first: Option<u32>,
    /// The orders that the name is read on.
    group: Group,
    /// How its ways are kept.
    kept: Kept,
    /// How many parts the prefix holds.
    parts: usize,
    /// The ways.
    ways: Rc<[Way]>,
    /// Whether one of the ways passes through a namespace package of
    /// which several roots hold an `__init__.py` (2.59).
    passes: bool,
    /// The prefix with one more part, by that part.
    next: BTreeMap<Box<str>, usize>,
}

/// The names looked up in one codebase, each prefix read once for each
/// project that stands first and each group of orders that it is read
/// on.
pub(super) struct Lookups<'index, 'given> {
    /// What the names are looked up in.
    index: &'index Lookup<'given>,
    /// What is known and assumed of the order of the roots.
    pub(super) orders: Orders,
    /// The roots: where a first part is looked up.
    roots: Path,
    /// The prefixes read.
    states: Vec<State>,
    /// The name of no part, by the project that stands first, the group
    /// of orders, and how the ways are kept.
    starts: BTreeMap<(Option<u32>, Group, Kept), usize>,
    /// What each first part is in the roots.
    firsts: BTreeMap<Box<str>, Taken>,
    /// Each name read after each way of a prefix, apart for each of
    /// them, by the prefix and the name.
    afters: BTreeMap<(usize, Box<str>), After>,
    /// Whether several roots hold an `__init__.py` of each prefix asked,
    /// which several projects give (2.59).
    through: BTreeMap<Box<str>, bool>,
}

impl<'index, 'given> Lookups<'index, 'given> {
    /// Returns the names of `index`, none looked up, with `orders` known
    /// of the order of its roots.
    pub(super) fn new(index: &'index Lookup<'given>, orders: Orders) -> Self {
        Self {
            index,
            orders,
            roots: index.at_the_roots(),
            states: Vec::new(),
            starts: BTreeMap::new(),
            firsts: BTreeMap::new(),
            afters: BTreeMap::new(),
            through: BTreeMap::new(),
        }
    }

    /// Returns what the codebase is looked up in.
    pub(super) const fn index(&self) -> &'index Lookup<'given> {
        self.index
    }

    /// Returns the ways of the prefix `state`.
    pub(super) fn ways(&self, state: usize) -> Rc<[Way]> {
        let ways = self.states.get(state).map(|state| &state.ways);
        ways.map_or_else(|| Rc::from([]), Rc::clone)
    }

    /// Returns the name of no part, read on the orders of `group` with
    /// the project `first` first: one way, which looks the first part up
    /// in the roots.
    fn start(&mut self, first: Option<u32>, group: Group, kept: Kept) -> usize {
        let fresh = self.states.len();
        let state = *self.starts.entry((first, group, kept)).or_insert(fresh);
        if state == fresh {
            let way = Way {
                path: self.roots.clone(),
                part: None,
                lacks: None,
                open: true,
                passes: false,
                last: None,
                every: Rc::from([]),
                some: Rc::from([]),
                group,
            };
            self.states.push(State {
                first,
                group,
                kept,
                parts: 0,
                ways: Rc::from([way]),
                passes: false,
                next: BTreeMap::new(),
            });
        }
        state
    }

    /// Returns whether the dotted `prefix` is one of which at least two
    /// roots hold an `__init__.py` at its path under them, and at least
    /// two projects each give one of those roots (2.59).
    fn through(&mut self, prefix: &str) -> bool {
        if let Some(known) = self.through.get(prefix) {
            return *known;
        }
        let roots = self.index.bearing(prefix);
        let through = roots.len() > 1 && self.orders.givers_of(&roots) > 1;
        self.through.insert(prefix.into(), through);
        through
    }

    /// Returns whether a name passes, at the part that `stands` after
    /// `way`, the part that ends the dotted `prefix`, through a namespace
    /// package of which several roots hold an `__init__.py` (2.59): the
    /// part is an `__init__.py` that extends its path, every part before
    /// it is a namespace package, and several roots that several projects
    /// give hold an `__init__.py` of the prefix.
    fn passes_at(&mut self, way: &Way, stands: Stands, prefix: &str) -> bool {
        matches!(stands, Stands::Extends(_)) && way.open && self.through(prefix)
    }

    /// Returns what `part` is in the places of `path`, the roots read
    /// once for each part.
    fn part_in(&mut self, path: &Path, part: &str) -> Taken {
        if !path.same(&self.roots) {
            return self.index.part_in(path, part);
        }
        if let Some(known) = self.firsts.get(part) {
            return known.clone();
        }
        let taken = self.index.part_in(path, part);
        self.firsts.insert(part.into(), taken.clone());
        taken
    }

    /// Returns each way in which the orders of `way`, which took `parts`
    /// parts, take `part` after them, the part that ends the dotted
    /// `prefix`: one where one holder decides, one for each holder that
    /// some of its orders may take first, and the way itself, lacking the
    /// part, where nothing holds it (2.20, 2.36).
    fn taken(
        &mut self,
        first: Option<u32>,
        way: &Way,
        parts: usize,
        part: &str,
        prefix: &str,
    ) -> Vec<Way> {
        if way.lacks.is_some() {
            return vec![way.clone()];
        }
        match self.part_in(&way.path, part) {
            Taken::Nothing => vec![Way {
                path: Path::nowhere(),
                lacks: Some(parts),
                ..way.clone()
            }],
            Taken::One(stands, path) => {
                let mut taken = way.taking(stands, path, way.group);
                taken.passes |= self.passes_at(way, stands, prefix);
                vec![taken]
            }
            Taken::Choices(choices) => {
                let mut holders: Vec<u32> = choices.iter().map(|(root, _, _)| *root).collect();
                holders.sort_unstable();
                let mut ways = Vec::new();
                for (root, stands, path) in choices {
                    let chosen = self.orders.choose(first, way.group, root, &holders);
                    let Some(group) = chosen else {
                        continue;
                    };
                    let mut taken = way.taking(stands, path, group);
                    taken.passes |= self.passes_at(way, stands, prefix);
                    ways.push(taken);
                }
                ways
            }
        }
    }

    /// Returns the prefix `prefix`, which is the one at `from` and then
    /// `part`, read: each way that lacks a part stays as it is, and each
    /// other takes the part in its places.
    fn step(&mut self, from: usize, part: &str, prefix: &str) -> usize {
        let Some(state) = self.states.get(from) else {
            return from;
        };
        if let Some(next) = state.next.get(part) {
            return *next;
        }
        let (first, kept, parts) = (state.first, state.kept, state.parts);
        let group = state.group;
        let before = Rc::clone(&state.ways);
        let passes = state.passes;
        let ways = if before.iter().all(|way| way.lacks.is_some()) {
            before
        } else {
            let mut ways = Vec::new();
            for way in before.iter() {
                ways.extend(self.taken(first, way, parts, part, prefix));
            }
            if kept == Kept::AsOne {
                ways = merged(ways, &mut self.orders);
            }
            // The ways of a prefix part the orders that it is read on
            // among them: one way alone is taken on every one of them.
            if let [only] = ways.as_mut_slice() {
                only.group = group;
            }
            ways.into()
        };
        let read = State {
            first,
            group,
            kept,
            parts: parts + 1,
            passes: passes || ways.iter().any(|way| way.passes),
            ways,
            next: BTreeMap::new(),
        };
        let next = self.states.len();
        self.states.push(read);
        if let Some(state) = self.states.get_mut(from) {
            state.next.insert(part.into(), next);
        }
        next
    }

    /// Returns the dotted `name` read on the orders of `group`, with the
    /// project `first` first, or the projects in any order where there
    /// is none: its first part looked up in the roots, and each later
    /// part where the part before it says (2.19, 2.20). The ways are
    /// kept as `start` says; a reading until a prefix passes ends there,
    /// with none.
    fn read(
        &mut self,
        start: (Option<u32>, Group, Kept),
        name: &str,
        until: Until,
    ) -> Option<usize> {
        let mut state = self.start(start.0, start.1, start.2);
        let mut end = 0;
        for part in name.split('.') {
            end += part.len();
            state = self.step(state, part, name.get(..end).unwrap_or(name));
            end += 1;
            let passes = self.states.get(state).is_some_and(|state| state.passes);
            if until == Until::ItPasses && passes {
                return None;
            }
        }
        Some(state)
    }

    /// Returns each way in which the orders of the prefix `state` take
    /// `name` after it, the part that ends the dotted `whole`, kept
    /// apart for each way of the prefix: so that `from a.b import c` is
    /// read with the file that each way gives for `a.b` (2.52).
    pub(super) fn after(&mut self, state: usize, name: &str, whole: &str) -> After {
        if let Some(known) = self.afters.get(&(state, name.into())) {
            return Rc::clone(known);
        }
        let read = self
            .states
            .get(state)
            .map(|state| (state.first, state.parts));
        let (first, parts) = read.unwrap_or_default();
        let mut after = Vec::new();
        for way in self.ways(state).iter() {
            let taken = self.taken(first, way, parts, name, whole);
            after.extend(taken.into_iter().map(|taken| (way.file(), taken)));
        }
        let after: After = after.into();
        self.afters.insert((state, name.into()), Rc::clone(&after));
        after
    }

    /// Returns the dotted `name` read on the orders of `group`, with the
    /// project `first` first, the ways that are alike as one.
    pub(super) fn look_up(&mut self, first: Option<u32>, group: Group, name: &str) -> usize {
        let read = self.read((first, group, Kept::AsOne), name, Until::TheEnd);
        read.unwrap_or_default()
    }

    /// Returns the dotted `name` read on the orders of `group`, with the
    /// project `first` first, each way of it kept apart: one for each
    /// thing that an order assumes.
    pub(super) fn each_way(&mut self, first: Option<u32>, group: Group, name: &str) -> usize {
        let read = self.read((first, group, Kept::Apart), name, Until::TheEnd);
        read.unwrap_or_default()
    }

    /// Returns the import that is looked up by the dotted `name`, `from`
    /// being the name that it imports where it is `from a.b import c`,
    /// as the orders of `start` take it, read as far as `until` says:
    /// none where a reading until a prefix passes meets one that does.
    fn import(
        &mut self,
        start: (Option<u32>, Group, Kept),
        name: &str,
        from: Option<&str>,
        until: Until,
    ) -> Option<Outcomes> {
        let Some(last) = from else {
            let state = self.read(start, name, until)?;
            return Some(Outcomes {
                first: start.0,
                whole: self.ways(state),
                after: Rc::from([]),
            });
        };
        let module = name.rsplit_once('.').map_or(name, |(module, _)| module);
        let state = self.read(start, module, until)?;
        let after = self.after(state, last, name);
        if until == Until::ItPasses && after.iter().any(|(_, way)| way.passes) {
            return None;
        }
        Some(Outcomes {
            first: start.0,
            whole: Rc::from([]),
            after,
        })
    }

    /// Returns the import that is looked up by the dotted `name`, as the
    /// orders of `group` take it with the project `first` first, or the
    /// projects in any order where there is none.
    pub(super) fn imported(
        &mut self,
        first: Option<u32>,
        group: Group,
        name: &str,
        from: Option<&str>,
    ) -> Outcomes {
        let start = (first, group, Kept::AsOne);
        let read = self.import(start, name, from, Until::TheEnd);
        read.unwrap_or_else(|| Outcomes {
            first,
            whole: Rc::from([]),
            after: Rc::from([]),
        })
    }

    /// Returns the import that is looked up by the dotted `name`, as the
    /// orders of `group` that have the project `first` first take it;
    /// none where on one of them the name passes through a namespace
    /// package of which several roots hold an `__init__.py`, so that it
    /// is read with the projects in any order (2.59).
    pub(super) fn imported_own_first(
        &mut self,
        first: u32,
        group: Group,
        name: &str,
        from: Option<&str>,
    ) -> Option<Outcomes> {
        let start = (Some(first), group, Kept::AsOne);
        self.import(start, name, from, Until::ItPasses)
    }

    /// Returns the orders that count for the file at `file` in the
    /// codebase's list, whose module name is `module`, among those that
    /// have the project `first` first, or the projects in any order
    /// (2.56): those on which the lookup gives the file for that name;
    /// and every one for a file that has no module name.
    pub(super) fn counted(
        &mut self,
        first: Option<u32>,
        file: usize,
        module: Option<&str>,
    ) -> Group {
        let Some(module) = module else {
            return NOTHING;
        };
        let state = self.look_up(first, NOTHING, module);
        let ways = self.ways(state);
        // The ways part the allowed orders among them: where each gives
        // the file, every allowed order counts.
        if ways.iter().all(|way| way.gives() == Some(file)) {
            return NOTHING;
        }
        let gives = ways.iter().filter(|way| way.gives() == Some(file));
        let groups: Vec<Group> = gives.map(|way| way.group).collect();
        self.orders.union(&groups)
    }

    /// Returns each part that a place of a way of `state` holds, where
    /// the way lacks no part: what a longer name may give something by.
    pub(super) fn held_below(&self, state: usize) -> BTreeSet<&'given str> {
        let ways = self.ways(state);
        let live = ways.iter().filter(|way| way.lacks.is_none());
        live.flat_map(|way| self.index.held_in(&way.path)).collect()
    }

    /// Returns the prefix at `state` with `part` after it, read, where
    /// `name` is the dotted name that it ends; with whether one of its
    /// ways passes through a namespace package of which several roots
    /// hold an `__init__.py` (2.59).
    pub(super) fn longer(&mut self, state: usize, part: &str, name: &str) -> (usize, bool) {
        let next = self.step(state, part, name);
        let passes = self.states.get(next).is_some_and(|state| state.passes);
        (next, passes)
    }

    /// Returns the name of no part as the orders of `group` read it with
    /// the project `first` first.
    pub(super) fn top(&mut self, first: Option<u32>, group: Group) -> usize {
        self.start(first, group, Kept::AsOne)
    }
}
