// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a codebase holds in each folder, each file's search order, and what one part of a dotted name is in the places where it is looked up, by its kind (2.19, 2.20 and 2.36 to 2.39 of `docs/spec/graph.md`).

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use facts::{Defined, Facts, Guard, Within};

use super::codebase::{Codebase, TOP};
use super::names::writable;
use crate::roots::{Found, Rooted};

/// The name that an `__init__.py` binds where it extends its path (2.37).
const PATH: &str = "__path__";

/// One place in which a part is looked up: a root or a package's folder,
/// by its number among the folders, with the project that gives the root
/// that it stands under, by its place among the projects.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Place {
    /// The folder.
    folder: u32,
    /// The project that gives its root.
    project: u32,
}

/// The search order of the files of one project (2.36).
#[derive(Clone, Debug)]
pub(super) struct Order {
    /// The roots that hold a file, in the order in which they are tried.
    places: Rc<[Place]>,
    /// The project whose files search so; none for a file that no project
    /// holds.
    own: Option<u32>,
    /// Whether the order was given, and so is the whole search order of
    /// every file.
    stated: bool,
}

/// What a folder holds under one name: the three things that a part may
/// be there (2.19).
#[derive(Clone, Copy, Debug, Default)]
struct Held {
    /// The `__init__.py` of the folder of that name.
    init: Option<usize>,
    /// The module of that name.
    module: Option<usize>,
    /// The folder of that name, under which a file stands.
    folder: Option<u32>,
}

/// What a part is in one place (2.19).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stands {
    /// A package whose `__init__.py` does not extend its path.
    Regular(usize),
    /// A package whose `__init__.py` extends its path (2.37).
    Extends(usize),
    /// A module, which is no package.
    Module(usize),
    /// A folder with no `__init__.py`, under which a file stands.
    Folder,
}

/// One part of a dotted name, as one reading takes it (2.20, 2.38, 2.39).
#[derive(Clone, Debug)]
pub(super) struct Part {
    /// Where the next part is looked up: a regular package's folder, a
    /// namespace package's portions in their order, and nowhere for a
    /// module.
    pub(super) places: Rc<[Place]>,
    /// The files that the part gives, by their places in the codebase's
    /// list.
    pub(super) files: Rc<[usize]>,
    /// Whether the part is a namespace package.
    pub(super) namespace: bool,
}

/// The files and the folders of a codebase, and each file's search order:
/// what a dotted name is looked up in.
pub(super) struct Lookup<'given> {
    /// Each file's place in the codebase's list, by its path: the first
    /// place of a path given twice.
    files: BTreeMap<&'given str, usize>,
    /// For each folder under which a file stands, the top first, what it
    /// holds under each name.
    folders: Vec<BTreeMap<&'given str, Held>>,
    /// Whether each file, by its place, binds `__path__` at its top level
    /// by an assignment (2.37).
    extends: Vec<bool>,
    /// The codebase's roots, in their order.
    roots: Vec<String>,
    /// The search orders: one where roots are given, and else one for
    /// each project that holds a file.
    orders: Vec<Order>,
    /// Each file's search order, by the file's place.
    own: Vec<usize>,
}

/// Returns whether the file of `facts` binds `__path__` at its top level
/// by an assignment, plain, annotated or augmented, outside the body of a
/// function, of a class and of an `if TYPE_CHECKING:` (2.37).
fn extends(facts: &Facts) -> bool {
    facts.definitions.iter().any(|definition| {
        definition.name == PATH
            && definition.defined == Defined::Assignment
            && !facts.within(definition.within).iter().any(|around| {
                matches!(around, Within::Body(_) | Within::Guard(Guard::TypeChecking))
            })
    })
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

/// The folders of a codebase while they are numbered: each folder's
/// number by its path, the top's under the empty path, and what each
/// holds.
#[derive(Default)]
struct Folders<'given> {
    /// Each folder's number, by its path.
    numbers: BTreeMap<&'given str, u32>,
    /// What each folder holds under each name.
    held: Vec<BTreeMap<&'given str, Held>>,
}

impl<'given> Folders<'given> {
    /// Returns what the folder numbered `folder` holds under `name`, to be
    /// changed.
    fn held(&mut self, folder: u32, name: &'given str) -> Option<&mut Held> {
        let at = usize::try_from(folder).ok()?;
        Some(self.held.get_mut(at)?.entry(name).or_default())
    }

    /// Puts the file at `path`, the file `place` of the codebase, in its
    /// folders: each folder on its path under its name in the folder
    /// above, and the file as its folder's `__init__.py` or as a module.
    fn put(&mut self, path: &'given str, place: usize) {
        let (mut folder, mut above) = (0_u32, None);
        let mut rest = path;
        while let Some((name, after)) = rest.split_once('/') {
            let length = path.len() - after.len() - 1;
            let here = path.get(..length).unwrap_or_default();
            let fresh = u32::try_from(self.held.len()).unwrap_or(u32::MAX);
            let number = *self.numbers.entry(here).or_insert(fresh);
            if number == fresh {
                self.held.push(BTreeMap::new());
            }
            if let Some(held) = self.held(folder, name) {
                held.folder = Some(number);
            }
            above = Some((folder, name));
            folder = number;
            rest = after;
        }
        if rest == "__init__.py" {
            if let Some(held) = above.and_then(|(above, name)| self.held(above, name)) {
                held.init = Some(place);
            }
        } else if let Some(module) = rest.strip_suffix(".py").filter(|name| !name.is_empty())
            && let Some(held) = self.held(folder, module)
        {
            held.module = Some(place);
        }
    }
}

impl<'given> Lookup<'given> {
    /// Returns the lookup of `codebase`.
    pub(super) fn of(codebase: &Codebase<'given>) -> Self {
        let mut files = BTreeMap::new();
        let mut folders = Folders::default();
        folders.numbers.insert("", 0);
        folders.held.push(BTreeMap::new());
        for (place, file) in codebase.files.iter().enumerate() {
            if *files.entry(file.path).or_insert(place) == place {
                folders.put(file.path, place);
            }
        }
        let number = |root: &str| {
            let path = if root == TOP { "" } else { root };
            folders.numbers.get(path).copied()
        };
        let (orders, own) = orders(codebase, &number);
        Self {
            files,
            extends: codebase
                .files
                .iter()
                .map(|file| extends(file.facts))
                .collect(),
            roots: codebase
                .found
                .roots()
                .into_iter()
                .map(|root| root.folder)
                .collect(),
            orders,
            own,
            folders: folders.held,
        }
    }

    /// Returns the place in the codebase's list of the file at `path`:
    /// the first place of a path given twice.
    pub(super) fn first(&self, path: &str) -> Option<usize> {
        self.files.get(path).copied()
    }

    /// Returns the codebase's roots, in their order.
    pub(super) fn roots(&self) -> &[String] {
        &self.roots
    }

    /// Returns the search orders, each the order of one project's files,
    /// or the one order given.
    pub(super) fn orders(&self) -> &[Order] {
        &self.orders
    }

    /// Returns which of the search orders is that of the file at `place`
    /// in the codebase's list.
    pub(super) fn order_of(&self, place: usize) -> usize {
        self.own.get(place).copied().unwrap_or_default()
    }

    /// Returns the names that the folders of `places` hold, each once, in
    /// order: every part that may be something in one of them.
    pub(super) fn held_in(&self, places: &[Place]) -> BTreeSet<&'given str> {
        places
            .iter()
            .filter_map(|place| self.folders.get(usize::try_from(place.folder).ok()?))
            .flat_map(BTreeMap::keys)
            .copied()
            .collect()
    }

    /// Returns what `part` is in `place` (2.19): the package
    /// `part/__init__.py`, regular or one that extends its path; or else
    /// the module `part.py`; or else a folder under which a file stands;
    /// and none where the place holds none of them. With it stands the
    /// place of the part's own folder.
    fn stands(&self, place: Place, part: &str) -> Option<(Place, Stands)> {
        let held = self
            .folders
            .get(usize::try_from(place.folder).ok()?)?
            .get(part)?;
        let stands = if let Some(init) = held.init {
            if self.extends.get(init).copied().unwrap_or_default() {
                Stands::Extends(init)
            } else {
                Stands::Regular(init)
            }
        } else if let Some(module) = held.module {
            Stands::Module(module)
        } else {
            held.folder.map(|_| Stands::Folder)?
        };
        let folder = held.folder.unwrap_or(u32::MAX);
        Some((
            Place {
                folder,
                project: place.project,
            },
            stands,
        ))
    }

    /// Returns what `part` is in `places`, in their order, one part for
    /// each reading (2.19, 2.20, 2.38, 2.39). The first place that holds a
    /// package or a module decides, the own project's before another's: a
    /// module and a regular package close the name there, and a package
    /// that extends its path is a namespace package over its portions.
    /// Where the own project holds none and several projects hold a
    /// regular package or a module, there is one reading for each, in the
    /// order of the places. Where no place holds either, the folders are
    /// one package with no file; and where no place holds anything, or
    /// the part is `__init__` or one that no import statement can write,
    /// there is no reading.
    pub(super) fn part_in(&self, order: &Order, places: &[Place], part: &str) -> Vec<Part> {
        if part == "__init__" || !writable(part) {
            return Vec::new();
        }
        let seen: Vec<(Place, Stands)> = places
            .iter()
            .filter_map(|place| self.stands(*place, part))
            .collect();
        let holders: Vec<usize> = (0..seen.len())
            .filter(|at| seen.get(*at).is_some_and(|held| held.1 != Stands::Folder))
            .collect();
        let project = |at: &usize| seen.get(*at).map(|held| held.0.project);
        let Some(first) = holders.first().copied() else {
            let places: Rc<[Place]> = seen.iter().map(|held| held.0).collect();
            let folders = Part {
                places,
                files: Rc::from([]),
                namespace: true,
            };
            return if seen.is_empty() {
                Vec::new()
            } else {
                vec![folders]
            };
        };
        let own = holders
            .iter()
            .copied()
            .find(|at| order.own.is_some() && project(at) == order.own);
        let mut copies: Vec<usize> = Vec::new();
        for held in &holders {
            if copies.iter().all(|copy| project(copy) != project(held)) {
                copies.push(*held);
            }
        }
        let decides = own.unwrap_or(first);
        let extends = matches!(seen.get(decides), Some((_, Stands::Extends(_))));
        if own.is_none() && copies.len() > 1 && !extends {
            return copies
                .into_iter()
                .filter_map(|at| closed(&seen, at))
                .collect();
        }
        if extends {
            vec![namespace(&seen, decides, order)]
        } else {
            closed(&seen, decides).into_iter().collect()
        }
    }
}

/// Returns the part that closes its name in the one place at `at` of
/// `seen` (2.20): a module, or a package read as its one folder.
fn closed(seen: &[(Place, Stands)], at: usize) -> Option<Part> {
    let (place, stands) = seen.get(at)?;
    Some(match stands {
        Stands::Regular(init) | Stands::Extends(init) => Part {
            places: Rc::from([*place]),
            files: Rc::from([*init]),
            namespace: false,
        },
        Stands::Module(module) => Part {
            places: Rc::from([]),
            files: Rc::from([*module]),
            namespace: false,
        },
        Stands::Folder => Part {
            places: Rc::from([*place]),
            files: Rc::from([]),
            namespace: true,
        },
    })
}

/// Returns the namespace package whose `__init__.py` at `decides` of
/// `seen` extends its path (2.38): its portion there first, and then its
/// portion in each other place where the part is a package or a folder
/// with no `__init__.py`, in their order. It gives each `__init__.py` of
/// its portions; or, where the search order `order` is stated, the one
/// that decides alone, which Python runs on that path (2.36, 2.39).
fn namespace(seen: &[(Place, Stands)], decides: usize, order: &Order) -> Part {
    let mut places = Vec::new();
    let mut files = Vec::new();
    let others = (0..seen.len()).filter(|at| *at != decides);
    for at in std::iter::once(decides).chain(others) {
        let Some((place, stands)) = seen.get(at) else {
            continue;
        };
        match stands {
            Stands::Regular(init) | Stands::Extends(init) => files.push(*init),
            Stands::Folder => {}
            Stands::Module(_) => continue,
        }
        places.push(*place);
    }
    if order.stated {
        files.truncate(1);
    }
    Part {
        places: places.into(),
        files: files.into(),
        namespace: true,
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

/// Returns the search orders of `codebase`, and each file's among them
/// (2.36): where roots are given, the one order given, read as one
/// project's; and else, for each project that holds a file, the roots
/// that it gives and then every other root in the codebase's order, each
/// once, a file's own project being the deepest that it stands under.
/// `number` gives a root's folder, where a file stands under it.
fn orders(
    codebase: &Codebase<'_>,
    number: &dyn Fn(&str) -> Option<u32>,
) -> (Vec<Order>, Vec<usize>) {
    let ordered = |own: Option<u32>, projects: &[(usize, &[&str])], stated: bool| {
        let mut tried = BTreeSet::new();
        let mut places = Vec::new();
        for (project, roots) in projects {
            for root in roots.iter().filter(|root| tried.insert(**root)) {
                let project = u32::try_from(*project).unwrap_or(u32::MAX);
                places.extend(number(root).map(|folder| Place { folder, project }));
            }
        }
        Order {
            places: places.into(),
            own,
            stated,
        }
    };
    let projects = match codebase.found {
        Found::Given(folders) => {
            let roots: Vec<&str> = folders.iter().map(String::as_str).collect();
            let order = ordered(Some(0), &[(0, &roots)], true);
            return (vec![order], vec![0; codebase.files.len()]);
        }
        Found::Projects(projects) => projects,
    };
    let given: Vec<Vec<&str>> = projects
        .iter()
        .map(|(_, rooted)| given_by(rooted))
        .collect();
    let all: Vec<(usize, &[&str])> = given.iter().map(Vec::as_slice).enumerate().collect();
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
            let tried: Vec<(usize, &[&str])> =
                first.into_iter().chain(all.iter().copied()).collect();
            orders.push(ordered(project, &tried, false));
        }
        own.push(at);
    }
    (orders, own)
}

impl Order {
    /// Returns the roots that hold a file, in the order in which they are
    /// tried.
    pub(super) fn places(&self) -> &Rc<[Place]> {
        &self.places
    }
}
