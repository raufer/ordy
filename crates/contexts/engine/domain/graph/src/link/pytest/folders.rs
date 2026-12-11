// SPDX-License-Identifier: MIT OR Apache-2.0
//! The folders of a codebase that pytest's loading reads, and what each file loads by them (2.64, 2.65 of `docs/spec/graph.md`).

use std::collections::{BTreeMap, BTreeSet};

use crate::kind;

/// The name of a package's file.
const INIT: &str = "__init__.py";

/// The folders of a codebase that pytest's loading reads, each by its
/// path from the top, the top itself the empty path: those that hold a
/// conftest, and those that hold an `__init__.py`, each with that file's
/// path.
pub(super) struct Folders<'given> {
    /// Each folder that holds a conftest, with the conftest's path.
    conftests: BTreeMap<&'given str, &'given str>,
    /// Each folder that holds an `__init__.py`, with that file's path.
    packages: BTreeMap<&'given str, &'given str>,
}

/// Returns the folder that holds the file at `path`, and the file's own
/// name: the empty path for a file in the top.
fn split(path: &str) -> (&str, &str) {
    path.rsplit_once('/').unwrap_or(("", path))
}

/// Returns `folder` and each folder above it, the nearest first, the top
/// last.
fn upward(folder: &str) -> impl Iterator<Item = &str> {
    std::iter::successors(Some(folder), |below| {
        (!below.is_empty()).then(|| split(below).0)
    })
}

impl<'given> Folders<'given> {
    /// Returns the folders of the files at `paths` that hold a conftest
    /// or an `__init__.py`.
    pub(super) fn of(paths: &BTreeSet<&'given str>) -> Self {
        let mut conftests = BTreeMap::new();
        let mut packages = BTreeMap::new();
        for path in paths {
            let (folder, name) = split(path);
            if name == kind::CONFTEST_FILE {
                conftests.insert(folder, *path);
            } else if name == INIT {
                packages.insert(folder, *path);
            }
        }
        Self {
            conftests,
            packages,
        }
    }

    /// Returns each conftest whose scope holds the file at `path`: the
    /// conftest of its own folder and of each folder above it, itself
    /// apart (2.64).
    pub(super) fn conftests(&self, path: &str) -> Vec<&'given str> {
        let mine = upward(split(path).0).filter_map(|folder| self.conftests.get(folder).copied());
        mine.filter(|conftest| *conftest != path).collect()
    }

    /// Returns the `__init__.py` of each folder whose package pytest
    /// imports for the file at `path` (2.65). For a test module, that of
    /// each folder above it that holds one, its own among them, whatever
    /// the folder's name and whatever stands between, the top apart: pytest
    /// imports each as it sets up the tests beneath it. For a conftest,
    /// that of its own folder and of each folder above it, up to the first
    /// folder that holds none or whose name is no identifier, the top's
    /// being none: the packages of the name by which pytest imports it.
    /// None for any other file.
    pub(super) fn packages(&self, path: &str) -> Vec<&'given str> {
        let (folder, name) = split(path);
        let held = |folder| self.packages.get(folder).copied();
        if name == kind::CONFTEST_FILE {
            let named = |folder: &&str| facts::identifier(split(folder).1);
            upward(folder).take_while(named).map_while(held).collect()
        } else if name.starts_with(kind::PREFIX) || name.ends_with(kind::SUFFIX) {
            let below_top = |folder: &&str| !folder.is_empty();
            upward(folder).filter(below_top).filter_map(held).collect()
        } else {
            Vec::new()
        }
    }
}
