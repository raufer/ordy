// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a dotted name gives a file, looked up part by part in the file's search order and then in each package, by what each part is there (2.19, 2.20 and 2.36 to 2.50 of `docs/spec/graph.md`).

use std::collections::BTreeSet;

use crate::graph::{File, Files};

use super::codebase::Codebase;
use super::order::{Order, Place, order};
use super::roots::joined;

/// The name that an `__init__.py` binds where it extends its path (2.37).
const PATH: &str = "__path__";

/// What a dotted name gives (2.19, 2.20, 2.41).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Given {
    /// One file: a package's `__init__.py`, or a module.
    File(File),
    /// The several `__init__.py` files that bear a namespace package's
    /// name, in the order of its portions: Python runs one of them, by the
    /// order of its path, which this reading does not take (2.41).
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
    /// namespace package's name (2.41).
    pub on_the_way: Vec<Vec<File>>,
    /// What the whole name gives.
    pub gives: Given,
    /// Whether the name's first part gives something: where it gives
    /// nothing, the name is an external package's (2.26). A first part
    /// that is empty, which no statement writes, is no package's.
    pub first: bool,
    /// The external package that the name is of, where it gives nothing at
    /// a later part and every part before that one is a namespace package,
    /// so that a folder outside the codebase may hold the part: the
    /// dotted name down to that part, the first that the codebase lacks
    /// (2.26). A part that is lacking under a regular package is of no
    /// external package, whatever namespace package it is looked up in:
    /// that package's portions all stand in the regular package's one
    /// folder (2.27).
    pub outside: Option<String>,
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

/// What is known of which portion of a namespace package stands first on
/// its path (2.40, 2.43 to 2.46).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum First {
    /// The first of its places: the portion of the one `__init__.py` that
    /// decided the part, which Python puts first whatever its path holds;
    /// and, for folders with no `__init__.py` inside such a package, the
    /// one that stands in that portion.
    Decided,
    /// Not known: several `__init__.py` bear the package's name, or that
    /// of a namespace package that it stands in, and which of them Python
    /// runs depends on the order of its path, which is not taken.
    NotKnown,
    /// The first in the file's search order: no `__init__.py` decides it.
    Searched,
}

/// One part of a dotted name, as one reading takes it (2.20, 2.38, 2.41 to 2.48).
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
    /// What is known of which of its places stands first.
    first: First,
}

/// A name being looked up, in one reading: still going, or ended.
enum Walk {
    /// The parts taken so far, the next to be looked up in the places.
    Live(Vec<Place>, Vec<Part>),
    /// What the name gives.
    Ended(Looked),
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
        givers: place.givers.clone(),
    };
    Some((place, stands))
}

/// Returns the part that closes its name in the one place `held` (2.20):
/// a module, or a package read as its one folder.
fn closed(held: &(Place, Stands)) -> Part {
    let (place, stands) = held;
    let (places, files) = match stands {
        Stands::Regular(init) | Stands::Extends(init) => (vec![place.clone()], vec![init.clone()]),
        Stands::Module(module) => (Vec::new(), vec![module.clone()]),
        Stands::Folder => (vec![place.clone()], Vec::new()),
    };
    Part {
        places,
        files,
        namespace: *stands == Stands::Folder,
        first: First::Searched,
    }
}

/// Returns the namespace package whose `__init__.py` in `decides` extends
/// its path (2.38): its portion there first, and then its portion in each
/// other place of `seen` where the part is a package or a folder with no
/// `__init__.py`, in their order. It gives each `__init__.py` of its
/// portions (2.41), and its first portion is known where one `__init__.py`
/// bears its name.
fn namespace(decides: &(Place, Stands), seen: &[(Place, Stands)]) -> Part {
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
    Part {
        places,
        first: if files.len() == 1 {
            First::Decided
        } else {
            First::NotKnown
        },
        files,
        namespace: true,
    }
}

/// Returns `package`, a namespace package, as Python reads it where the
/// `__init__.py` that decided it is the one that runs, on a path that is
/// given or in a portion that stands first: it gives that one file, and
/// that file's portion is its first (2.40, 2.43).
fn decided(mut package: Part) -> Part {
    package.files.truncate(1);
    package.first = First::Decided;
    package
}

/// Returns the package with no file that the folders of `seen` are, none
/// of which is a package or a module (2.20): one namespace package over
/// them, in their order, which is that of the places that they stand in,
/// `first` saying what is known of it.
fn folders(seen: &[(Place, Stands)], first: First) -> Part {
    Part {
        places: seen.iter().map(|(place, _)| place.clone()).collect(),
        files: Vec::new(),
        namespace: true,
        first,
    }
}

/// Returns, for each project that gives the root of one of `holders`, the
/// one that the project's own roots give first, in their order, each once, in the
/// projects' order (2.48): a root that two projects give is each one's
/// own, where its own order of roots has it.
fn copies<'held>(holders: &[&'held (Place, Stands)]) -> Vec<&'held (Place, Stands)> {
    let projects: BTreeSet<usize> = holders
        .iter()
        .flat_map(|(place, _)| place.givers.iter().map(|(project, _)| *project))
        .collect();
    let mut copies: Vec<&(Place, Stands)> = Vec::new();
    for project in projects {
        let first = holders
            .iter()
            .copied()
            .filter(|(place, _)| place.place_in(project).is_some())
            .min_by_key(|(place, _)| place.place_in(project));
        if let Some(first) = first
            && !copies.contains(&first)
        {
            copies.push(first);
        }
    }
    copies
}

/// Returns what `part` is in `places`, in their order, one part for each
/// reading (2.19, 2.20, 2.38, 2.42 to 2.48); `within` says what is known of which
/// of the places stands first, where they are a namespace package's
/// portions. Where no place holds a package or a module, the folders are
/// one package with no file; and where no place holds anything, or the
/// part is `__init__`, there is no reading. Otherwise, in this order:
/// where the first portion is known and holds the package or the module,
/// that one, alone; where the file's own project holds one, its first,
/// and else the first of the places, decides what the part is, and a
/// package that extends its path is a namespace package over its
/// portions; where which portion stands first is not known, there is one
/// reading for each place that holds a module or a regular package, the
/// own project's first; where the own project holds none, one for each
/// project's own first; and one reading otherwise, of the module or the
/// regular package that decides, closed there.
fn part_in(
    codebase: &Codebase,
    files: &Files,
    order: &Order,
    places: &[Place],
    within: First,
    part: &str,
) -> Vec<Part> {
    if part.is_empty() || part == "__init__" {
        return Vec::new();
    }
    let held = |place: &Place| stands(codebase, files, place, part);
    let seen: Vec<(Place, Stands)> = places.iter().filter_map(held).collect();
    let lead = match (within, places.first()) {
        (First::Decided, Some(place)) => held(place),
        _ => None,
    };
    let holders: Vec<&(Place, Stands)> = seen
        .iter()
        .filter(|(_, stands)| *stands != Stands::Folder)
        .collect();
    // Folders inside a namespace package take its order: their first
    // portion is known where its own is known and holds one of them.
    let known = match within {
        First::Decided if lead.is_none() => First::Searched,
        First::Decided | First::NotKnown | First::Searched => within,
    };
    let Some(first) = holders.first().copied() else {
        return if seen.is_empty() {
            Vec::new()
        } else {
            vec![folders(&seen, known)]
        };
    };
    let extends = |held: &(Place, Stands)| matches!(held.1, Stands::Extends(_));
    if let Some(lead) = lead.filter(|(_, stands)| *stands != Stands::Folder) {
        return vec![if extends(&lead) {
            decided(namespace(&lead, &seen))
        } else {
            closed(&lead)
        }];
    }
    let of_own = |held: &&(Place, Stands)| order.own.and_then(|own| held.0.place_in(own));
    let own = holders
        .iter()
        .copied()
        .filter(|held| of_own(held).is_some())
        .min_by_key(|held| of_own(held));
    let decides = own.unwrap_or(first);
    if extends(decides) {
        let package = namespace(decides, &seen);
        return vec![if order.given {
            decided(package)
        } else {
            package
        }];
    }
    let each = if within == First::NotKnown {
        let (mut each, others): (Vec<_>, Vec<_>) = holders
            .iter()
            .copied()
            .partition(|held| of_own(held).is_some());
        each.extend(others);
        each
    } else if own.is_none() {
        copies(&holders)
    } else {
        Vec::new()
    };
    match each.as_slice() {
        [] | [_] => vec![closed(each.first().copied().unwrap_or(decides))],
        _ => each.into_iter().map(closed).collect(),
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
/// part before it gave, a namespace package's portions in their order
/// (2.38); a part looked up in a module, or after a part that gave
/// nothing, gives nothing (2.19, 2.20). There is one reading, save where
/// several places hold a module or a regular package of a part and which
/// of them Python takes is not known: where the file's own project holds
/// none and several projects do, and where several portions do of a
/// namespace package whose first portion is not known; then one for each
/// (2.44, 2.45, 2.48). Each such reading takes a package or a module at that
/// part, so no reading of several is of an external package: a part that
/// it lacks further on stands under a regular package, and is a missing
/// import's (2.26, 2.27). A `from` that no project holds, the empty path
/// among them, is a file of no project.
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
            let within = trail.last().map_or(First::Searched, |last| last.first);
            let taken = part_in(codebase, &files, &order, &places, within, part);
            if taken.is_empty() {
                let lacking = at > 0 && trail.iter().all(|above| above.namespace);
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
