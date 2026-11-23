// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a dotted name gives, looked up part by part in the roots and then in each package (2.19 and 2.20 of `docs/spec/graph.md`).

use crate::graph::{File, Files};

use super::codebase::{Codebase, TOP};

/// What a dotted name gives (2.19, 2.20).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Given {
    /// A file: a package's `__init__.py`, or a module.
    File(File),
    /// A package with no file: folders with no `__init__.py`.
    Package,
    /// Nothing: some part of the name is held nowhere.
    Nothing,
}

/// A dotted name looked up: what it gives, and what was met on the way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Looked {
    /// The file of each shorter prefix of the name that gives one, from the
    /// first part on: the packages that Python loads on the way (2.22).
    pub on_the_way: Vec<File>,
    /// What the whole name gives.
    pub gives: Given,
    /// Whether the name's first part gives something: where it gives
    /// nothing, the name is an external package's (2.26). A first part
    /// that is empty, which no statement writes, is no package's.
    pub first: bool,
}

/// What one part of a dotted name is, in the places where it is looked up.
enum Part {
    /// A package: its folders, and its `__init__.py` where it has one.
    Package(Vec<String>, Option<File>),
    /// A module, which is no package.
    Module(File),
}

/// Returns the path of `part` in the folder `place`.
fn joined(place: &str, part: &str) -> String {
    if place == TOP {
        part.to_owned()
    } else {
        format!("{place}/{part}")
    }
}

/// Returns what `part` is in `places`, in their order (2.19, 2.20): in the
/// first place that holds one, the package `part/__init__.py`, or else the
/// module `part.py`; where no place holds either, the folders `part` under
/// which a file stands, together a package with no file; and `None` where
/// no place holds any of the three, or the part is `__init__`.
fn part_in(files: &Files, places: &[String], part: &str) -> Option<Part> {
    if part.is_empty() || part == "__init__" {
        return None;
    }
    let mut folders = Vec::new();
    for place in places {
        let folder = joined(place, part);
        let init = format!("{folder}/__init__.py");
        if files.contains(&init) {
            return Some(Part::Package(vec![folder], Some(init)));
        }
        let module = format!("{folder}.py");
        if files.contains(&module) {
            return Some(Part::Module(module));
        }
        let inside = format!("{folder}/");
        if files.iter().any(|file| file.starts_with(&inside)) {
            folders.push(folder);
        }
    }
    (!folders.is_empty()).then_some(Part::Package(folders, None))
}

/// Returns what the dotted `name` gives in `codebase`: its first part
/// looked up in the roots, in their order, and each later part in the
/// package that the part before it gave; a part looked up in a module, or
/// after a part that gave nothing, gives nothing (2.19, 2.20).
#[must_use]
pub fn look_up(name: &str, codebase: &Codebase) -> Looked {
    let files: Files = codebase.files.iter().cloned().collect();
    let mut places = codebase.roots.clone();
    let mut on_the_way = Vec::new();
    let mut gives = Given::Nothing;
    for (at, part) in name.split('.').enumerate() {
        if let Given::File(file) = std::mem::replace(&mut gives, Given::Nothing) {
            on_the_way.push(file);
        }
        match part_in(&files, &places, part) {
            Some(Part::Package(folders, init)) => {
                places = folders;
                gives = init.map_or(Given::Package, Given::File);
            }
            Some(Part::Module(file)) => {
                places = Vec::new();
                gives = Given::File(file);
            }
            None => {
                return Looked {
                    on_the_way,
                    gives: Given::Nothing,
                    first: at > 0 || part.is_empty(),
                };
            }
        }
    }
    Looked {
        on_the_way,
        gives,
        first: true,
    }
}
