// SPDX-License-Identifier: MIT OR Apache-2.0
//! One way in which the orders of a group take a prefix of a dotted name, and the ways that are alike made one (2.54 of `docs/spec/graph.md`).

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use super::super::lookup::{Path, Stands};
use super::super::order::{Group, Orders};

/// One way in which the orders of a group take a prefix of a dotted name
/// (2.54): what the last part taken is, where the next is looked up, and
/// what was met on the way.
#[derive(Clone, Debug)]
pub(in crate::link) struct Way {
    /// Where the part after the last one taken is looked up.
    pub(in crate::link) path: Path,
    /// What the last part taken is; none before any is taken.
    pub(in crate::link) part: Option<Stands>,
    /// How many parts were taken, where the part after them gave
    /// nothing; none while every part gives something.
    pub(in crate::link) lacks: Option<usize>,
    /// Whether every part taken is a namespace package, so that a folder
    /// outside the codebase may hold a part that the last one lacks
    /// (2.26, 2.55).
    pub(in crate::link) open: bool,
    /// Whether the name passes through a namespace package of which
    /// several roots hold an `__init__.py`, which several projects give
    /// (2.59).
    pub(in crate::link) passes: bool,
    /// The file of the longest prefix that gives one.
    pub(in crate::link) last: Option<usize>,
    /// The files that every order of the way loads, in their order: one
    /// for each prefix that gives a file on every order, so that a file
    /// that two prefixes give stands twice.
    pub(in crate::link) every: Rc<[usize]>,
    /// The files that some of its orders load and others do not, or
    /// load for one prefix more than the others.
    pub(in crate::link) some: Rc<[usize]>,
    /// The orders of the way: what each assumes.
    pub(in crate::link) group: Group,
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
    pub(in crate::link) fn file(&self) -> Option<usize> {
        self.part.and_then(Stands::file)
    }

    /// Returns the file that the last part taken is, where the name gives
    /// one on this way: none where a part gave nothing.
    pub(in crate::link) fn gives(&self) -> Option<usize> {
        self.file().filter(|_| self.lacks.is_none())
    }

    /// Returns whether every order of the way loads `file`.
    pub(in crate::link) fn loads(&self, file: usize) -> bool {
        self.every.binary_search(&file).is_ok()
    }

    /// Returns whether every order of the way loads `file` before the
    /// last part of the name: for a part other than the one that the
    /// whole name gives.
    pub(in crate::link) fn loads_before_the_last(&self, file: usize) -> bool {
        let given = usize::from(self.gives() == Some(file));
        let times = self.every.iter().filter(|loaded| **loaded == file);
        times.count() > given
    }

    /// Returns what tells this way from another of its prefix.
    fn alike(&self) -> Alike {
        let known = (self.open, self.passes);
        let path = self.path.clone();
        (self.lacks, path, self.part, known, self.last)
    }

    /// Returns this way with the part that `stands` taken on the orders
    /// of `group`, the next looked up in `path`.
    pub(super) fn taking(&self, stands: Stands, path: Path, group: Group) -> Self {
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
/// files that each of them loads on every order, each as many times as
/// the fewest of them, those that some of them load, or load once more,
/// and the orders of them all.
pub(super) fn merged(ways: Vec<Way>, orders: &mut Orders) -> Vec<Way> {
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
        let mut files: BTreeSet<usize> = BTreeSet::new();
        for way in &same {
            files.extend(way.every.iter().chain(way.some.iter()));
        }
        let (mut every, mut some) = (Vec::new(), Vec::new());
        for file in files {
            let times = |way: &Way| way.every.iter().filter(|met| **met == file).count();
            let least = same.iter().map(times).min().unwrap_or_default();
            every.extend(std::iter::repeat_n(file, least));
            let more = |way: &Way| times(way) > least || way.some.contains(&file);
            some.extend(same.iter().any(more).then_some(file));
        }
        let groups: Vec<Group> = same.iter().map(|way| way.group).collect();
        Some(Way {
            every: every.into(),
            some: some.into(),
            group: orders.union(&groups),
            ..first.clone()
        })
    };
    alike.into_values().filter_map(one).collect()
}
