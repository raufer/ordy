// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a dotted name gives in a codebase, part by part, and every dotted name that gives something (2.19 and 2.20 of `docs/spec/graph.md`).

use std::collections::{BTreeMap, BTreeSet};

use super::codebase::{Codebase, TOP};
use super::names::writable;

/// What a dotted name gives: a file, by its place in the codebase's list,
/// a package with no file, or nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Given {
    /// A file: a package's `__init__.py`, or a module.
    File(usize),
    /// A package with no file: folders with no `__init__.py`.
    Package,
    /// Nothing: some part of the name is held nowhere.
    Nothing,
}

/// A dotted name looked up: what it gives, and what was met on the way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Looked {
    /// The file of each shorter prefix of the name that gives one, from
    /// the first part on: the packages that Python loads on the way.
    pub(super) on_the_way: Vec<usize>,
    /// What the whole name gives.
    pub(super) gives: Given,
    /// Whether the name's first part gives something: where it gives
    /// nothing, the name is an external package's. A first part that is
    /// empty, which no statement writes, is no package's.
    pub(super) first: bool,
}

/// What one part of a dotted name is, in the places where it is looked up.
enum Part {
    /// A package: its folders, and its `__init__.py` where it has one.
    Package(Vec<String>, Option<usize>),
    /// A module, which is no package.
    Module(usize),
}

/// The files and the folders of a codebase, by their paths, and its roots:
/// what a dotted name is looked up in.
pub(super) struct Lookup<'given> {
    /// Each file's place in the codebase's list, by its path: the first
    /// place of a path given twice.
    files: BTreeMap<&'given str, usize>,
    /// For each folder under which a file stands, and for the top under
    /// the empty path, the parts that may be looked up in it: the names of
    /// its folders, and of its files that end in `.py`, less that ending.
    folders: BTreeMap<&'given str, BTreeSet<&'given str>>,
    /// The roots, in their order.
    roots: Vec<&'given str>,
}

/// Returns the path of `part` in the folder `place`.
fn joined(place: &str, part: &str) -> String {
    if place == TOP {
        part.to_owned()
    } else {
        format!("{place}/{part}")
    }
}

impl<'given> Lookup<'given> {
    /// Returns the lookup of `codebase`.
    pub(super) fn of(codebase: &Codebase<'given>) -> Self {
        let mut files = BTreeMap::new();
        let mut folders: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
        for (place, file) in codebase.files.iter().enumerate() {
            files.entry(file.path).or_insert(place);
            let mut folder = "";
            let mut rest = file.path;
            while let Some((name, after)) = rest.split_once('/') {
                folders.entry(folder).or_default().insert(name);
                let length = file.path.len() - after.len() - 1;
                folder = file.path.get(..length).unwrap_or_default();
                rest = after;
            }
            let module = rest.strip_suffix(".py").unwrap_or_default();
            let parts = folders.entry(folder).or_default();
            if !module.is_empty() {
                parts.insert(module);
            }
        }
        Self {
            files,
            folders,
            roots: codebase.roots.clone(),
        }
    }

    /// Returns the place in the codebase's list of the file at `path`:
    /// the first place of a path given twice.
    pub(super) fn first(&self, path: &str) -> Option<usize> {
        self.files.get(path).copied()
    }

    /// Returns the roots, in their order.
    pub(super) fn roots(&self) -> &[&'given str] {
        &self.roots
    }

    /// Returns what `part` is in `places`, in their order: in the first
    /// place that holds one, the package `part/__init__.py`, or else the
    /// module `part.py`; where no place holds either, the folders `part`
    /// under which a file stands, together a package with no file; and
    /// none where no place holds any of the three, or the part is
    /// `__init__` or one that no import statement can write: so what the
    /// lookup gives, a dotted name of the graph gives.
    fn part_in(&self, places: &[String], part: &str) -> Option<Part> {
        if part == "__init__" || !writable(part) {
            return None;
        }
        let mut folders = Vec::new();
        for place in places {
            let folder = joined(place, part);
            if let Some(init) = self.files.get(format!("{folder}/__init__.py").as_str()) {
                return Some(Part::Package(vec![folder], Some(*init)));
            }
            if let Some(module) = self.files.get(format!("{folder}.py").as_str()) {
                return Some(Part::Module(*module));
            }
            if self.folders.contains_key(folder.as_str()) {
                folders.push(folder);
            }
        }
        (!folders.is_empty()).then_some(Part::Package(folders, None))
    }

    /// Returns the roots as the places in which a first part is looked up.
    fn top(&self) -> Vec<String> {
        self.roots.iter().map(|root| (*root).to_owned()).collect()
    }

    /// Returns what the dotted `name` gives: its first part looked up in
    /// the roots, in their order, and each later part in the package that
    /// the part before it gave; a part looked up in a module, or after a
    /// part that gave nothing, gives nothing.
    pub(super) fn look_up(&self, name: &str) -> Looked {
        let mut places = self.top();
        let mut on_the_way = Vec::new();
        let mut gives = Given::Nothing;
        for (at, part) in name.split('.').enumerate() {
            if let Given::File(file) = std::mem::replace(&mut gives, Given::Nothing) {
                on_the_way.push(file);
            }
            match self.part_in(&places, part) {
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

    /// Returns every dotted name that an import statement can write and
    /// that gives something, each once, with what it gives: a walk from
    /// the roots through each package, a package with no file among them,
    /// that asks each part that one of its folders holds.
    pub(super) fn names(&self) -> Vec<(String, Given)> {
        let mut names = Vec::new();
        let mut packages = vec![(String::new(), self.top())];
        while let Some((package, places)) = packages.pop() {
            let parts: BTreeSet<&str> = places
                .iter()
                .map(|place| if place == TOP { "" } else { place.as_str() })
                .filter_map(|place| self.folders.get(place))
                .flatten()
                .copied()
                .collect();
            for part in parts {
                let name = if package.is_empty() {
                    part.to_owned()
                } else {
                    format!("{package}.{part}")
                };
                match self.part_in(&places, part) {
                    Some(Part::Package(folders, init)) => {
                        names.push((name.clone(), init.map_or(Given::Package, Given::File)));
                        packages.push((name, folders));
                    }
                    Some(Part::Module(file)) => names.push((name, Given::File(file))),
                    None => {}
                }
            }
        }
        names
    }
}
