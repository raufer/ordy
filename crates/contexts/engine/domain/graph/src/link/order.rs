// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each file's search order: the roots in the order in which they are tried for a name that the file writes, and the projects that give each root (2.36 of `docs/spec/graph.md`).

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use super::codebase::{Codebase, TOP};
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

/// The search order of the files of one project (2.36).
#[derive(Clone, Debug)]
pub(super) struct Order {
    /// The roots that hold a file, each once, in the order in which they
    /// are tried.
    places: Rc<[Place]>,
    /// The project whose files search so; none for a file that no project
    /// holds.
    pub(super) own: Option<u32>,
    /// Whether the roots were given, so that the order is the whole search
    /// order of every file.
    pub(super) given: bool,
}

impl Order {
    /// Returns the roots that hold a file, in the order in which they are
    /// tried.
    pub(super) fn places(&self) -> &Rc<[Place]> {
        &self.places
    }
}

/// For each root, by its place among those given at all, each project that
/// gives it, by its place among the projects, with the root's place among
/// the roots of that project: a root that two projects give is each one's
/// own, where its own order of roots has it (2.36, 2.48).
pub(super) type Givers = Vec<Vec<(u32, u32)>>;

/// The search orders of a codebase: one where roots are given, and else
/// one for each project that holds a file; each file's among them, by the
/// file's place; and who gives each root.
pub(super) struct Searched {
    /// The search orders.
    pub(super) orders: Vec<Order>,
    /// Each file's search order, by the file's place.
    pub(super) own: Vec<usize>,
    /// Who gives each root.
    pub(super) givers: Givers,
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

/// Returns the place among `projects` of the own project of the file at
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

/// Returns the search orders of `codebase`, and each file's among them
/// (2.36): where roots are given, the one order given, read as one
/// project's; and else, for each project that holds a file, the roots
/// that it gives and then every other root in the codebase's order, each
/// once, a file's own project being the deepest that it stands under.
/// `number` gives a root's folder, where a file stands under it.
pub(super) fn orders(codebase: &Codebase<'_>, number: &dyn Fn(&str) -> Option<u32>) -> Searched {
    let given: Vec<Vec<&str>> = match codebase.found {
        Found::Given(folders) => vec![folders.iter().map(String::as_str).collect()],
        Found::Projects(projects) => projects
            .iter()
            .map(|(_, rooted)| given_by(rooted))
            .collect(),
    };
    let (roots, givers) = givers(&given);
    let ordered = |own: Option<u32>, tried: &[&[&str]], given: bool| {
        let mut seen = BTreeSet::new();
        let mut places = Vec::new();
        let each = tried.iter().flat_map(|roots| roots.iter());
        for root in each.filter(|root| seen.insert(**root)) {
            let place = number(root).zip(roots.get(root).copied());
            places.extend(place.map(|(folder, root)| Place { folder, root }));
        }
        Order {
            places: places.into(),
            own,
            given,
        }
    };
    let all: Vec<&[&str]> = given.iter().map(Vec::as_slice).collect();
    let Found::Projects(projects) = codebase.found else {
        return Searched {
            orders: vec![ordered(Some(0), &all, true)],
            own: vec![0; codebase.files.len()],
            givers,
        };
    };
    let mut deepest = BTreeMap::new();
    for (at, (folder, _)) in projects.iter().enumerate() {
        deepest.insert(folder.as_str(), u32::try_from(at).unwrap_or(u32::MAX));
    }
    let mut places: BTreeMap<Option<u32>, usize> = BTreeMap::new();
    let mut orders = Vec::new();
    let mut own = Vec::with_capacity(codebase.files.len());
    for file in &codebase.files {
        let project = own_project(file.path, &deepest);
        let fresh = orders.len();
        let at = *places.entry(project).or_insert(fresh);
        if at == fresh {
            let first = project.and_then(|own| all.get(usize::try_from(own).ok()?).copied());
            let tried: Vec<&[&str]> = first.into_iter().chain(all.iter().copied()).collect();
            orders.push(ordered(project, &tried, false));
        }
        own.push(at);
    }
    Searched {
        orders,
        own,
        givers,
    }
}
