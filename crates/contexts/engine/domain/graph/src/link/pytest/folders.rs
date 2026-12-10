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
            if name == kind::CONFTEST {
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
    /// loads on the way to the file at `path` (2.65): none for a file
    /// that is neither a test module nor a conftest; else its own
    /// folder's, and each folder's above it, up to the first folder that
    /// holds none, whose name is no identifier, or that is the top.
    pub(super) fn packages(&self, path: &str) -> Vec<&'given str> {
        let (folder, name) = split(path);
        let loaded = name == kind::CONFTEST
            || name.starts_with(kind::PREFIX)
            || name.ends_with(kind::SUFFIX);
        if !loaded {
            return Vec::new();
        }
        let named = |folder: &&str| !folder.is_empty() && facts::identifier(split(folder).1);
        let walked = upward(folder).take_while(named);
        walked
            .map_while(|folder| self.packages.get(folder).copied())
            .collect()
    }
}
