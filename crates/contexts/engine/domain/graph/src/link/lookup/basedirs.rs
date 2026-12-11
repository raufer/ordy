// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a codebase's lookup gives of pytest's basedirs: the number of a folder that is one, the path of a name read through one before the roots, and what one holds under each name (2.77 to 2.80 of `docs/spec/graph.md`).

use std::collections::BTreeMap;

use super::super::order::Place;
use super::{Lookup, Path, Stands};

/// The root that a basedir's places stand under: none, since a basedir
/// is a folder that pytest puts on a run's path and no root (2.79).
const UNROOTED: u32 = u32::MAX;

impl<'given> Lookup<'given> {
    /// Returns the number of the folder at `path` from the top, the top's
    /// being the empty path, where a file of the codebase stands under
    /// it; and none where that folder is a root, which a basedir that is
    /// one adds nothing to (2.79).
    pub(in crate::link) fn basedir(&self, path: &str) -> Option<u32> {
        let number = self.numbers.get(path).copied()?;
        let root = self.places.iter().any(|place| place.folder == number);
        (!root).then_some(number)
    }

    /// Returns the path in which a first part is looked up where a run's
    /// path holds the basedir numbered `folder` before the roots (2.79):
    /// that folder, known to stand first, and then the roots that hold a
    /// file, as Python takes them.
    pub(in crate::link) fn before_the_roots(&self, folder: u32) -> Path {
        let basedir = Place {
            folder,
            root: UNROOTED,
        };
        Path::of(vec![basedir], self.places.to_vec())
    }

    /// Returns what the basedir numbered `folder` holds under `part`
    /// (2.19): a package, a module or a folder with no `__init__.py`.
    pub(in crate::link) fn in_basedir(&self, folder: u32, part: &str) -> Option<Stands> {
        let basedir = Place {
            folder,
            root: UNROOTED,
        };
        self.stands(basedir, part).map(|(_, stands)| stands)
    }

    /// Returns each name that the folder numbered `folder` holds
    /// something under, in order.
    pub(in crate::link) fn names_in(&self, folder: u32) -> impl Iterator<Item = &'given str> {
        let at = usize::try_from(folder).ok();
        let held = at.and_then(|at| self.folders.get(at));
        held.into_iter().flat_map(BTreeMap::keys).copied()
    }
}
