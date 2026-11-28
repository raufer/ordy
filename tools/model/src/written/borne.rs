// SPDX-License-Identifier: MIT OR Apache-2.0
//! The dotted names that several files of a codebase bear, each with its files and with which of the two ways it is (2.39 and 2.40 of `docs/spec/graph.md`).

use std::collections::{BTreeMap, BTreeSet};

use crate::graph::File;

use super::codebase::Codebase;
use super::lookup::{Given, look_up};
use super::names::module_name;

/// How several files come to bear one name (2.39).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Way {
    /// They are the `__init__.py` files of one namespace package.
    NamespacePackage,
    /// They are a regular package or a module that several projects each
    /// hold.
    SeveralProjects,
}

/// A dotted name that several files bear (2.40).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Borne {
    /// Which of the two ways of 2.39 it is.
    pub way: Way,
    /// The files that bear the name, in the order of their paths.
    pub files: Vec<File>,
}

/// Returns each dotted name that several files of `codebase` bear, with
/// those files in the order of their paths and with which way it is
/// (2.39, 2.40): a file bears its module name (1.10, 1.11), and the files
/// of one name are the `__init__.py` files of a namespace package where
/// the lookup gives them together, and a regular package or a module of
/// several projects otherwise.
pub(super) fn borne(codebase: &Codebase) -> BTreeMap<String, Borne> {
    let mut bearers: BTreeMap<String, BTreeSet<&File>> = BTreeMap::new();
    for file in &codebase.files {
        if let Some(name) = module_name(file, codebase) {
            bearers.entry(name).or_default().insert(file);
        }
    }
    bearers
        .into_iter()
        .filter(|(_, files)| files.len() > 1)
        .map(|(name, files)| {
            let together = files.iter().any(|file| {
                look_up(&name, file, codebase)
                    .iter()
                    .any(|looked| matches!(looked.gives, Given::Several(_)))
            });
            let way = if together {
                Way::NamespacePackage
            } else {
                Way::SeveralProjects
            };
            let files = files.into_iter().cloned().collect();
            (name, Borne { way, files })
        })
        .collect()
}
