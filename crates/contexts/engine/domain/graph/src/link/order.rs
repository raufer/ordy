// SPDX-License-Identifier: MIT OR Apache-2.0
//! What is known of the order in which a run's path holds a codebase's roots: the projects that give each root, the project that stands first for each file, and what a lookup assumes of the order, kept while an allowed order stands so (2.36 of `docs/spec/graph.md`).

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use super::codebase::{Codebase, TOP, Written};
use crate::roots::{Found, Rooted};

/// One place in which a part is looked up: a root or a package's folder,
/// by its number among the folders, with the root that it stands under,
/// by that root's place among the roots that are given at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Place {
    /// The folder.
    pub(super) folder: u32,
    /// The root that it is or stands under.
    pub(super) root: u32,
}

/// For each root, by its place among those given at all, each project that
/// gives it, by its place among the projects, with the root's place among
/// the roots of that project: a root that two projects give stands where
/// the first of them on a run's path has it (2.36).
pub(super) type Givers = Vec<Vec<(u32, u32)>>;

/// One root standing before another on a run's path, each by its place
/// among the roots.
pub(super) type Before = (u32, u32);

/// What one way of a lookup assumes of the order of the roots, a set of
/// pairs, by its number among those that the lookups of a codebase came
/// to.
pub(super) type Assumed = usize;

/// The orders on which something is read, as the sets of pairs that the
/// ways to it assume, each an [`Assumed`]: a group, by its number among
/// those that the lookups of a codebase came to.
pub(super) type Group = usize;

/// A set of pairs that a way assumes, twice: in the order of the roots
/// that stand before, and as pairs turned round, in the order of the
/// roots that stand after.
type Pairs = (Rc<[Before]>, Rc<[Before]>);

/// The group of every allowed order: its one member assumes nothing.
pub(super) const NOTHING: Group = 0;

/// What is known of the order of a codebase's roots (2.36), and what the
/// lookups of the codebase assume of it.
pub(super) struct Orders {
    /// Who gives each root.
    givers: Givers,
    /// Each set of pairs that a way assumes.
    assumed: Vec<Pairs>,
    /// The number of each such set.
    numbered: BTreeMap<Rc<[Before]>, Assumed>,
    /// The members of each group, in their order.
    groups: Vec<Rc<[Assumed]>>,
    /// The number of each group.
    grouped: BTreeMap<Rc<[Assumed]>, Group>,
}

/// Returns whether some order of the projects puts the first of each pair
/// of `before` before its second: whether the pairs hold no cycle.
fn ordered(before: &BTreeSet<(u32, u32)>) -> bool {
    let mut waits: BTreeMap<u32, usize> = BTreeMap::new();
    for (earlier, later) in before {
        waits.entry(*earlier).or_default();
        *waits.entry(*later).or_default() += 1;
    }
    let free = waits.iter().filter(|(_, count)| **count == 0);
    let mut free: Vec<u32> = free.map(|(project, _)| *project).collect();
    let mut placed = 0;
    while let Some(project) = free.pop() {
        placed += 1;
        for (_, later) in before.range((project, 0)..=(project, u32::MAX)) {
            if let Some(count) = waits.get_mut(later) {
                *count = count.saturating_sub(1);
                if *count == 0 {
                    free.push(*later);
                }
            }
        }
    }
    placed == waits.len()
}

impl Orders {
    /// Returns what is known of the order where `givers` give the roots,
    /// with nothing assumed yet but the empty set, the one member of
    /// [`NOTHING`].
    fn of(givers: Givers) -> Self {
        let mut orders = Self {
            givers,
            assumed: Vec::new(),
            numbered: BTreeMap::new(),
            groups: Vec::new(),
            grouped: BTreeMap::new(),
        };
        let nothing = orders.assume(Vec::new());
        orders.group(vec![nothing]);
        orders
    }

    /// Returns each project that gives the root at the place `root`, with
    /// the root's place among the roots that the project gives.
    fn givers(&self, root: u32) -> &[(u32, u32)] {
        let at = usize::try_from(root).ok();
        let givers = at.and_then(|at| self.givers.get(at));
        givers.map_or(&[], Vec::as_slice)
    }

    /// Returns how many projects give one of `roots` at least.
    pub(super) fn givers_of(&self, roots: &[u32]) -> usize {
        let givers = roots.iter().flat_map(|root| self.givers(*root));
        let projects: BTreeSet<u32> = givers.map(|(project, _)| *project).collect();
        projects.len()
    }

    /// Returns the number of the set of `pairs`, which stand in their
    /// order, each once.
    fn assume(&mut self, pairs: Vec<Before>) -> Assumed {
        let pairs: Rc<[Before]> = pairs.into();
        if let Some(known) = self.numbered.get(&pairs) {
            return *known;
        }
        let turned = pairs.iter().map(|(first, then)| (*then, *first));
        let mut after: Vec<Before> = turned.collect();
        after.sort_unstable();
        let number = self.assumed.len();
        self.assumed.push((Rc::clone(&pairs), after.into()));
        self.numbered.insert(pairs, number);
        number
    }

    /// Returns the number of the group of `members`.
    fn group(&mut self, mut members: Vec<Assumed>) -> Group {
        members.sort_unstable();
        members.dedup();
        let members: Rc<[Assumed]> = members.into();
        if let Some(known) = self.grouped.get(&members) {
            return *known;
        }
        let number = self.groups.len();
        self.groups.push(Rc::clone(&members));
        self.grouped.insert(members, number);
        number
    }

    /// Returns the members of `group`, in their order.
    pub(super) fn members(&self, group: Group) -> Rc<[Assumed]> {
        let members = self.groups.get(group);
        members.map_or_else(|| Rc::from([]), Rc::clone)
    }

    /// Returns the group whose one member is `assumed`.
    pub(super) fn only(&mut self, assumed: Assumed) -> Group {
        self.group(vec![assumed])
    }

    /// Returns the group that holds each member of each of `groups`, and
    /// [`NOTHING`] where there is none.
    pub(super) fn union(&mut self, groups: &[Group]) -> Group {
        match groups {
            [] => NOTHING,
            [one] => *one,
            _ => {
                let members = |group: &Group| self.members(*group).to_vec();
                let members = groups.iter().flat_map(members).collect();
                self.group(members)
            }
        }
    }

    /// Returns the orders of `group` on which the root `root` stands
    /// before each other of `holders`, which stand in their order, as a
    /// group: each member with those
    /// pairs added, where an allowed order that has the project `first`
    /// first, or the projects in any order where there is none, stands
    /// so; and none where no member does.
    pub(super) fn choose(
        &mut self,
        first: Option<u32>,
        group: Group,
        root: u32,
        holders: &[u32],
    ) -> Option<Group> {
        let mut chosen = Vec::new();
        for assumed in self.members(group).iter() {
            #[cfg(test)]
            counted::count();
            chosen.extend(self.with(first, *assumed, root, holders));
        }
        (!chosen.is_empty()).then(|| self.group(chosen))
    }

    /// Returns `assumed` with the root `root` before each other of
    /// `holders`, where an allowed order stands so. A member that has one
    /// of them before the root stands so on none, and one that holds
    /// each pair already is itself.
    fn with(
        &mut self,
        first: Option<u32>,
        assumed: Assumed,
        root: u32,
        holders: &[u32],
    ) -> Option<Assumed> {
        let (pairs, after) = self.assumed.get(assumed)?;
        let from = after.partition_point(|(later, _)| *later < root);
        let before_it = after.iter().skip(from);
        let mut before_it = before_it.take_while(|(later, _)| *later == root);
        if before_it.any(|(_, earlier)| holders.binary_search(earlier).is_ok()) {
            return None;
        }
        let others = holders.iter().filter(|other| **other != root);
        let more = others.map(|other| (root, *other));
        let more: Vec<Before> = more
            .filter(|pair| pairs.binary_search(pair).is_err())
            .collect();
        if more.is_empty() {
            return Some(assumed);
        }
        let mut all: Vec<Before> = pairs.iter().copied().chain(more).collect();
        all.sort_unstable();
        all.dedup();
        self.admits(first, &all).then(|| self.assume(all))
    }

    /// Returns whether an allowed order puts the first root of each pair
    /// of `pairs` before its second. A root that several projects give
    /// stands where the first of them stands, so each of them is tried as
    /// the one that brings it.
    fn admits(&self, first: Option<u32>, pairs: &[Before]) -> bool {
        let several = |root: &u32| self.givers(*root).len() > 1;
        let named = pairs.iter().flat_map(|(earlier, later)| [*earlier, *later]);
        let shared: BTreeSet<u32> = named.filter(several).collect();
        let shared: Vec<u32> = shared.into_iter().collect();
        let mut brought = vec![0_usize; shared.len()];
        loop {
            let brings = |(root, at): (&u32, &usize)| {
                let (project, _) = self.givers(*root).get(*at)?;
                Some((*root, *project))
            };
            let brings = shared.iter().zip(&brought).filter_map(brings).collect();
            if self.stands(first, pairs, &brings) {
                return true;
            }
            let mut next = shared.iter().zip(brought.iter_mut());
            let turned = next.find_map(|(root, at)| {
                *at += 1;
                if *at < self.givers(*root).len() {
                    return Some(());
                }
                *at = 0;
                None
            });
            if turned.is_none() {
                return false;
            }
        }
    }

    /// Returns whether an allowed order stands as `pairs`, each root of
    /// `brings` brought by its project and every other root by the one
    /// project that gives it. A project brings the roots that no earlier
    /// project gives, together and in its own order: so two roots that
    /// one project brings stand in that project's order, and two that
    /// two projects bring stand as those projects do. The projects can
    /// stand so where no cycle is asked of them: the one that brings a
    /// root before each other that gives it, each pair that `pairs` ask,
    /// and the project `first` before every other, which holds where no
    /// pair asks a project before it.
    fn stands(&self, first: Option<u32>, pairs: &[Before], brings: &BTreeMap<u32, u32>) -> bool {
        let sole = |root: u32| self.givers(root).first().map(|(project, _)| *project);
        let bringer = |root: u32| brings.get(&root).copied().or_else(|| sole(root));
        let place = |root: u32, project: u32| {
            let mut givers = self.givers(root).iter();
            let given = givers.find(|(giver, _)| *giver == project);
            given.map(|(_, at)| *at)
        };
        let mut before: BTreeSet<(u32, u32)> = BTreeSet::new();
        for (root, project) in brings {
            let givers = self.givers(*root).iter();
            let others = givers.filter(|(other, _)| other != project);
            before.extend(others.map(|(other, _)| (*project, *other)));
        }
        for (earlier, later) in pairs {
            let (Some(one), Some(other)) = (bringer(*earlier), bringer(*later)) else {
                return false;
            };
            if one != other {
                before.insert((one, other));
                continue;
            }
            match (place(*earlier, one), place(*later, one)) {
                (Some(earlier), Some(later)) if earlier < later => {}
                _ => return false,
            }
        }
        let before_the_first = |(_, later): &(u32, u32)| Some(*later) == first;
        !before.iter().any(before_the_first) && ordered(&before)
    }
}

/// What a codebase's roots give its lookups: the roots that hold a file,
/// the project that stands first for each file, and what is known of the
/// order.
pub(super) struct Searched {
    /// The roots that hold a file, each once, in the codebase's order.
    pub(super) places: Rc<[Place]>,
    /// For each file, by its place, the project that stands first on
    /// every order that is allowed for it: its own, the one that gives
    /// the roots given, or none for a file that no project holds.
    pub(super) first: Vec<Option<u32>>,
    /// What is known of the order.
    pub(super) orders: Orders,
}

/// Returns each root that `rooted` gives, in its order (1.17).
fn given_by(rooted: &Rooted) -> Vec<&str> {
    match rooted {
        Rooted::Stated { root, more, .. } => std::iter::once(root)
            .chain(more)
            .map(String::as_str)
            .collect(),
        Rooted::Inferred { root, .. } | Rooted::PassedOver { root, .. } => vec![root.as_str()],
    }
}

/// Returns the place among the projects of the own project of the file at
/// `path`: the deepest that it stands under, by `deepest`, each project's
/// place by its folder (2.36).
fn own_project(path: &str, deepest: &BTreeMap<&str, u32>) -> Option<u32> {
    let mut folder = path;
    while let Some((above, _)) = folder.rsplit_once('/') {
        if let Some(project) = deepest.get(above) {
            return Some(*project);
        }
        folder = above;
    }
    deepest.get(TOP).copied()
}

/// Returns the place of each root among those that `given` holds, each
/// list one project's roots in its order, and who gives each: a project
/// that gives one root twice gives it at its first place.
fn givers<'given>(given: &[Vec<&'given str>]) -> (BTreeMap<&'given str, u32>, Givers) {
    let mut roots: BTreeMap<&str, u32> = BTreeMap::new();
    let mut givers: Givers = Vec::new();
    let number = |count: usize| u32::try_from(count).unwrap_or(u32::MAX);
    for (project, own) in given.iter().enumerate() {
        for (at, root) in own.iter().enumerate() {
            let fresh = number(givers.len());
            let place = *roots.entry(root).or_insert(fresh);
            if place == fresh {
                givers.push(Vec::new());
            }
            let listed = usize::try_from(place)
                .ok()
                .and_then(|at| givers.get_mut(at));
            if let Some(listed) = listed
                && listed.iter().all(|(giver, _)| *giver != number(project))
            {
                listed.push((number(project), number(at)));
            }
        }
    }
    (roots, givers)
}

/// Returns what the roots of `codebase` give its lookups (2.36): where
/// roots are given, the order given, read as one project's, which stands
/// first for every file; and else each project with the roots that it
/// gives, a file's own project, the deepest that it stands under,
/// standing first for it. `number` gives a root's folder, where a file
/// stands under it.
pub(super) fn searched(codebase: &Codebase<'_>, number: &dyn Fn(&str) -> Option<u32>) -> Searched {
    let given: Vec<Vec<&str>> = match codebase.found {
        Found::Given(folders) => vec![folders.iter().map(String::as_str).collect()],
        Found::Projects(projects) => projects
            .iter()
            .map(|(_, rooted)| given_by(rooted))
            .collect(),
    };
    let (roots, givers) = givers(&given);
    let mut seen = BTreeSet::new();
    let mut places = Vec::new();
    let each = given.iter().flat_map(|roots| roots.iter());
    for root in each.filter(|root| seen.insert(**root)) {
        let place = number(root).zip(roots.get(root).copied());
        places.extend(place.map(|(folder, root)| Place { folder, root }));
    }
    let first = match codebase.found {
        Found::Given(_) => vec![Some(0); codebase.files.len()],
        Found::Projects(projects) => {
            let mut deepest = BTreeMap::new();
            for (at, (folder, _)) in projects.iter().enumerate() {
                deepest.insert(folder.as_str(), u32::try_from(at).unwrap_or(u32::MAX));
            }
            let own = |file: &Written<'_>| own_project(file.path, &deepest);
            codebase.files.iter().map(own).collect()
        }
    };
    Searched {
        places: places.into(),
        first,
        orders: Orders::of(givers),
    }
}

/// A count of the questions put of the order on this thread, one for each
/// way and each choice that it is asked to take, so that a test can hold
/// the lookups to asking few of them.
#[cfg(test)]
pub(super) mod counted {
    use std::cell::Cell;

    thread_local! {
        /// How many questions were put on this thread.
        static ASKED: Cell<usize> = const { Cell::new(0) };
    }

    /// Counts one question.
    pub(super) fn count() {
        ASKED.with(|asked| asked.set(asked.get() + 1));
    }

    /// Returns how many questions were put on this thread, and starts
    /// the count again.
    pub(in crate::link) fn taken() -> usize {
        ASKED.with(Cell::take)
    }
}
