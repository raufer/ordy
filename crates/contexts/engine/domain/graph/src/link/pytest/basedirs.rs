// SPDX-License-Identifier: MIT OR Apache-2.0
//! The basedirs that a file's statements are read through: the one that the file stands in, where it holds a package or a module of a name's first part, and each other that holds one, or the file's own where it holds only a folder of that name; and what a statement gives through them (2.77 to 2.81 of `docs/spec/graph.md`).

use std::collections::{BTreeMap, BTreeSet};

use super::folders::Folders;
use crate::link::codebase::Codebase;
use crate::link::fold::Folded;
use crate::link::lookup::Lookup;

/// The mechanism of an edge that a statement gives through a basedir,
/// which pytest's path finds, and not Python's look-up on the roots alone
/// (2.7, 2.79).
pub const BASEDIR: &str = "basedir";

/// The basedirs of a codebase as its statements are read, each by its
/// folder's number, those that are roots left out (2.79): the one that
/// each file stands in, and those that hold a package or a module of
/// each name.
pub(in crate::link) struct Basedirs<'given> {
    /// For each file, by its place in the codebase's list, the basedir
    /// that it stands in (2.78), by its number and its folder's path.
    own: Vec<Option<(u32, &'given str)>>,
    /// For each name, the basedirs that hold a package or a module of it,
    /// in the order of their numbers.
    holding: BTreeMap<&'given str, Vec<u32>>,
}

/// The basedirs that one statement is read through (2.79, 2.80).
pub(in crate::link) struct Through {
    /// The basedir that the file stands in, where it holds a package or
    /// a module of the name's first part: its edges are read with their
    /// own certainty (2.79).
    own: Option<u32>,
    /// The basedir that the file stands in, where it holds only a folder
    /// with no `__init__.py` of that first part: each edge read through
    /// it alone is possible (2.80).
    portion: Option<u32>,
    /// Each other basedir that holds a package or a module of that first
    /// part: each edge read through one alone is possible, where that
    /// reading names a file for the whole name (2.80).
    others: Vec<u32>,
}

impl Through {
    /// Returns the basedir that the file stands in, where it decides the
    /// name's first part (2.79).
    pub(in crate::link) const fn own(&self) -> Option<u32> {
        self.own
    }

    /// Returns what a statement gives through these basedirs, `reading`
    /// giving what it gives through one, and with none on the roots alone:
    /// through the file's own, each edge by [`BASEDIR`] with its
    /// certainty, and no external package and no missing import, where it
    /// decides (2.79), and else on the roots alone; and each edge that a
    /// reading through the folder of the file's own or through another
    /// gives as possible, through another only where it names a file for
    /// the whole name, since Python's import fails there otherwise (2.80).
    pub(in crate::link) fn read(self, mut reading: impl FnMut(Option<u32>) -> Folded) -> Folded {
        let mut gives = reading(self.own);
        if self.own.is_some() {
            gives.through_a_basedir();
        }
        if let Some(portion) = self.portion {
            gives.possibly(reading(Some(portion)));
        }
        for other in self.others {
            let also = reading(Some(other));
            if also.names_a_file() {
                gives.possibly(also);
            }
        }
        gives
    }
}

impl<'given> Basedirs<'given> {
    /// Returns the basedirs of `codebase`, whose folders `lookup` holds.
    pub(in crate::link) fn of(codebase: &Codebase<'given>, lookup: &Lookup<'given>) -> Self {
        let paths: BTreeSet<&str> = codebase.files.iter().map(|file| file.path).collect();
        let folders = Folders::of(&paths);
        let basedirs = folders.basedirs(&paths);
        let number = |folder: &str| basedirs.contains(folder).then(|| lookup.basedir(folder));
        let own = codebase.files.iter().map(|file| {
            let folder = folders.basedir(file.path);
            number(folder).flatten().map(|number| (number, folder))
        });
        let mut holding: BTreeMap<&str, Vec<u32>> = BTreeMap::new();
        for folder in basedirs.iter().filter_map(|folder| lookup.basedir(folder)) {
            for name in lookup.names_in(folder) {
                let held = lookup.in_basedir(folder, name);
                if held.is_some_and(|held| held.file().is_some()) {
                    holding.entry(name).or_default().push(folder);
                }
            }
        }
        for held in holding.values_mut() {
            held.sort_unstable();
        }
        Self {
            own: own.collect(),
            holding,
        }
    }

    /// Returns the basedir that the file at `file` stands in (2.78), by
    /// its number and its folder's path, the top's being the empty path;
    /// none for a file that stands in no basedir.
    pub(in crate::link) fn stands_in(&self, file: usize) -> Option<(u32, &'given str)> {
        self.own.get(file).copied().flatten()
    }

    /// Returns the basedirs that a statement of the file at `file`, which
    /// asks the dotted `name`, is read through (2.79, 2.80): none for a
    /// file that stands in no basedir, and none for a name that no
    /// basedir holds.
    pub(in crate::link) fn through(&self, file: usize, name: &str, lookup: &Lookup<'_>) -> Through {
        let Some((own, _)) = self.stands_in(file) else {
            return Through {
                own: None,
                portion: None,
                others: Vec::new(),
            };
        };
        let first = name.split('.').next().unwrap_or(name);
        let held = lookup.in_basedir(own, first);
        let decides = held.is_some_and(|held| held.file().is_some());
        let others = self.holding.get(first).into_iter().flatten().copied();
        Through {
            own: decides.then_some(own),
            portion: (held.is_some() && !decides).then_some(own),
            others: others.filter(|other| *other != own).collect(),
        }
    }
}
