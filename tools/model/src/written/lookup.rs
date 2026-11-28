// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a dotted name gives a file, looked up part by part in the file's search order and then in each package, by the kind of each part (2.19, 2.20 and 2.36 to 2.39 of `docs/spec/graph.md`).

use crate::graph::{File, Files};

use super::codebase::{Codebase, TOP};
use super::names::under;
use super::roots::{Found, Rooted, joined};

/// The name that an `__init__.py` binds where it extends its path (2.37).
const PATH: &str = "__path__";

/// What a dotted name gives (2.19, 2.20, 2.39).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Given {
    /// One file: a package's `__init__.py`, or a module.
    File(File),
    /// The several `__init__.py` files that bear a namespace package's
    /// name, in the order of its portions: Python runs one of them, and
    /// the codebase does not say which (2.39).
    Several(Vec<File>),
    /// A package with no file: a namespace package that no `__init__.py`
    /// bears.
    Package,
    /// Nothing: some part of the name is held nowhere.
    Nothing,
}

/// A dotted name looked up for a file, as one reading takes it: what it
/// gives, and what was met on the way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Looked {
    /// The files of each shorter prefix of the name that gives any, from
    /// the first part on: the packages that Python loads on the way
    /// (2.22). A prefix gives one file, or the several that bear a
    /// namespace package's name (2.39).
    pub on_the_way: Vec<Vec<File>>,
    /// What the whole name gives.
    pub gives: Given,
    /// Whether the name's first part gives something: where it gives
    /// nothing, the name is an external package's (2.26). A first part
    /// that is empty, which no statement writes, is no package's.
    pub first: bool,
    /// The external package that the name is of, where it gives nothing at
    /// a later part that is looked up in a namespace package: the dotted
    /// name down to that part, the first that the codebase lacks (2.26).
    pub outside: Option<String>,
}

/// One place in which a part is looked up: a root or a package's folder,
/// with the project that gives the root that it stands under, by its
/// place among the projects.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Place {
    /// The folder.
    folder: String,
    /// The project that gives its root.
    project: usize,
}

/// The search order of one file (2.36).
struct Order {
    /// The roots, in the order in which they are tried.
    places: Vec<Place>,
    /// The file's own project, where a project holds the file.
    own: Option<usize>,
    /// Whether the order was given, and so is the whole search order of
    /// every file.
    stated: bool,
}

/// What a part is in one place (2.19).
#[derive(Clone, Debug, PartialEq, Eq)]
enum Stands {
    /// A package whose `__init__.py` does not extend its path.
    Regular(File),
    /// A package whose `__init__.py` extends its path (2.37).
    Extends(File),
    /// A module, which is no package.
    Module(File),
    /// A folder with no `__init__.py`, under which a file stands.
    Folder,
}

/// One part of a dotted name, as one reading takes it (2.20, 2.38, 2.39).
#[derive(Clone, Debug, PartialEq, Eq)]
struct Part {
    /// Where the next part is looked up: a regular package's folder, a
    /// namespace package's portions in their order, and nowhere for a
    /// module.
    places: Vec<Place>,
    /// The files that the part gives.
    files: Vec<File>,
    /// Whether the part is a namespace package.
    namespace: bool,
}

/// A name being looked up, in one reading: still going, or ended.
enum Walk {
    /// The parts taken so far, the next to be looked up in the places.
    Live(Vec<Place>, Vec<Part>),
    /// What the name gives.
    Ended(Looked),
}

/// Returns each root that `rooted` gives, in its order (1.17).
fn given_by(rooted: &Rooted) -> Vec<&String> {
    match rooted {
        Rooted::Stated { root, more, .. } => std::iter::once(root).chain(more).collect(),
        Rooted::Inferred { root, .. } | Rooted::PassedOver { root, .. } => vec![root],
    }
}

/// Returns the search order of the file `from` in `codebase` (2.36): the
/// roots that its own project gives, the deepest project that it stands
/// under, and then every other root in the codebase's order, each once;
/// or the roots in the order given, read as one project's.
fn order(from: &str, codebase: &Codebase) -> Order {
    let mut places: Vec<Place> = Vec::new();
    let mut tried = |folder: &String, project: usize| {
        if places.iter().all(|place| place.folder != *folder) {
            places.push(Place {
                folder: folder.clone(),
                project,
            });
        }
    };
    match &codebase.found {
        Found::Given(folders) => {
            for folder in folders {
                tried(folder, 0);
            }
            Order {
                places,
                own: Some(0),
                stated: true,
            }
        }
        Found::Projects(projects) => {
            let depth = |folder: &String| if folder == TOP { 0 } else { folder.len() + 1 };
            let own = projects
                .iter()
                .enumerate()
                .filter(|(_, (folder, _))| under(folder, from).is_some())
                .max_by_key(|(_, (folder, _))| depth(folder))
                .map(|(at, _)| at);
            if let Some((at, (_, rooted))) = own.and_then(|at| Some((at, projects.get(at)?))) {
                for root in given_by(rooted) {
                    tried(root, at);
                }
            }
            for (at, (_, rooted)) in projects.iter().enumerate() {
                for root in given_by(rooted) {
                    tried(root, at);
                }
            }
            Order {
                places,
                own,
                stated: false,
            }
        }
    }
}

/// Returns what `part` is in `place` (2.19): the package `part/__init__.py`,
/// regular or one that extends its path, by whether the codebase gives
/// `__path__` among the names that the file binds (2.37); or else the
/// module `part.py`; or else a folder under which a file stands; and
/// `None` where the place holds none of them.
fn stands(
    codebase: &Codebase,
    files: &Files,
    place: &Place,
    part: &str,
) -> Option<(Place, Stands)> {
    let folder = joined(&place.folder, part);
    let init = format!("{folder}/__init__.py");
    let module = format!("{folder}.py");
    let inside = format!("{folder}/");
    let stands = if files.contains(&init) {
        if codebase.binds.contains(&(init.clone(), PATH.to_owned())) {
            Stands::Extends(init)
        } else {
            Stands::Regular(init)
        }
    } else if files.contains(&module) {
        Stands::Module(module)
    } else if files.iter().any(|file| file.starts_with(&inside)) {
        Stands::Folder
    } else {
        return None;
    };
    let place = Place {
        folder,
        project: place.project,
    };
    Some((place, stands))
}

/// Returns the part that closes its name in the one place `held` (2.20):
/// a module, or a package read as its one folder.
fn closed(held: &(Place, Stands)) -> Part {
    let (place, stands) = held;
    match stands {
        Stands::Regular(init) | Stands::Extends(init) => Part {
            places: vec![place.clone()],
            files: vec![init.clone()],
            namespace: false,
        },
        Stands::Module(module) => Part {
            places: Vec::new(),
            files: vec![module.clone()],
            namespace: false,
        },
        Stands::Folder => Part {
            places: vec![place.clone()],
            files: Vec::new(),
            namespace: true,
        },
    }
}

/// Returns the namespace package whose `__init__.py` in `decides` extends
/// its path (2.38): its portion there first, and then its portion in each
/// other place of `seen` where the part is a package or a folder with no
/// `__init__.py`, in their order. It gives each `__init__.py` of its
/// portions; or, where the search order `order` is stated, the one that
/// decides alone, which Python runs on that path (2.36, 2.39).
fn namespace(decides: &(Place, Stands), seen: &[(Place, Stands)], order: &Order) -> Part {
    let mut places = vec![decides.0.clone()];
    let mut files = Vec::new();
    for (place, stands) in
        std::iter::once(decides).chain(seen.iter().filter(|held| *held != decides))
    {
        match stands {
            Stands::Regular(init) | Stands::Extends(init) => files.push(init.clone()),
            Stands::Folder => {}
            Stands::Module(_) => continue,
        }
        if place != &decides.0 {
            places.push(place.clone());
        }
    }
    if order.stated {
        files.truncate(1);
    }
    Part {
        places,
        files,
        namespace: true,
    }
}

/// Returns what `part` is in `places`, in their order, one part for each
/// reading (2.19, 2.20, 2.38, 2.39). The first place that holds a package
/// or a module decides, the own project's before another's: a module and a
/// regular package close the name there, and a package that extends its
/// path is a namespace package over its portions. Where the own project
/// holds none and several projects hold a regular package or a module,
/// there is one reading for each, in the order of the places. Where no
/// place holds either, the folders are one package with no file; and
/// where no place holds anything, or the part is `__init__`, there is no
/// reading.
fn part_in(
    codebase: &Codebase,
    files: &Files,
    order: &Order,
    places: &[Place],
    part: &str,
) -> Vec<Part> {
    if part.is_empty() || part == "__init__" {
        return Vec::new();
    }
    let seen: Vec<(Place, Stands)> = places
        .iter()
        .filter_map(|place| stands(codebase, files, place, part))
        .collect();
    let holders: Vec<&(Place, Stands)> = seen
        .iter()
        .filter(|(_, stands)| *stands != Stands::Folder)
        .collect();
    let Some(first) = holders.first().copied() else {
        return if seen.is_empty() {
            Vec::new()
        } else {
            vec![Part {
                places: seen.iter().map(|(place, _)| place.clone()).collect(),
                files: Vec::new(),
                namespace: true,
            }]
        };
    };
    let own = holders
        .iter()
        .copied()
        .find(|(place, _)| Some(place.project) == order.own);
    let mut copies: Vec<&(Place, Stands)> = Vec::new();
    for held in &holders {
        if copies.iter().all(|copy| copy.0.project != held.0.project) {
            copies.push(held);
        }
    }
    let decides = own.unwrap_or(first);
    let extends = matches!(decides.1, Stands::Extends(_));
    if own.is_none() && copies.len() > 1 && !extends {
        return copies.into_iter().map(closed).collect();
    }
    if extends {
        vec![namespace(decides, &seen, order)]
    } else {
        vec![closed(decides)]
    }
}

/// Returns the files of each part of `trail` that gives any.
fn met(trail: &[Part]) -> Vec<Vec<File>> {
    trail
        .iter()
        .filter(|part| !part.files.is_empty())
        .map(|part| part.files.clone())
        .collect()
}

/// Returns what a name gives whose every part was taken, the last of them
/// the last of `trail`.
fn whole(mut trail: Vec<Part>) -> Looked {
    let gives = match trail.pop().map(|part| part.files) {
        Some(files) if files.len() > 1 => Given::Several(files),
        Some(mut files) => files.pop().map_or(Given::Package, Given::File),
        None => Given::Nothing,
    };
    Looked {
        on_the_way: met(&trail),
        gives,
        first: true,
        outside: None,
    }
}

/// Returns what the dotted `name` gives the file `from` in `codebase`, one
/// reading or several: its first part looked up in the roots, in the
/// file's search order (2.36), and each later part in the package that the
/// part before it gave; a part looked up in a module, or after a part that
/// gave nothing, gives nothing (2.19, 2.20). There is one reading, save
/// where the file's own project holds none of a part and several projects
/// each hold a regular package or a module of it: then one for each, in
/// the codebase's order (2.39). A `from` that no project holds, the empty
/// path among them, is a file of no project.
#[must_use]
pub fn look_up(name: &str, from: &str, codebase: &Codebase) -> Vec<Looked> {
    let files: Files = codebase.files.iter().cloned().collect();
    let order = order(from, codebase);
    let mut walks = vec![Walk::Live(order.places.clone(), Vec::new())];
    let parts: Vec<&str> = name.split('.').collect();
    for (at, part) in parts.iter().enumerate() {
        let mut next = Vec::new();
        for walk in walks {
            let (places, trail) = match walk {
                Walk::Ended(_) => {
                    next.push(walk);
                    continue;
                }
                Walk::Live(places, trail) => (places, trail),
            };
            let taken = part_in(codebase, &files, &order, &places, part);
            if taken.is_empty() {
                let lacking = at > 0 && trail.last().is_some_and(|last| last.namespace);
                next.push(Walk::Ended(Looked {
                    on_the_way: met(&trail),
                    gives: Given::Nothing,
                    first: at > 0 || part.is_empty(),
                    outside: lacking.then(|| {
                        parts
                            .iter()
                            .take(at + 1)
                            .copied()
                            .collect::<Vec<_>>()
                            .join(".")
                    }),
                }));
            }
            for part in taken {
                let mut trail = trail.clone();
                let places = part.places.clone();
                trail.push(part);
                next.push(Walk::Live(places, trail));
            }
        }
        walks = next;
    }
    walks
        .into_iter()
        .map(|walk| match walk {
            Walk::Ended(looked) => looked,
            Walk::Live(_, trail) => whole(trail),
        })
        .collect()
}
