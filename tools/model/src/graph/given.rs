// SPDX-License-Identifier: MIT OR Apache-2.0
//! A graph as it is given: its files, edges and units in the order given, what makes no graph, and the graph followed up to a point (1.1, 2.3, 2.4, 2.11, 4.1 and 4.2 of `docs/spec/graph.md`).

use std::collections::{BTreeMap, BTreeSet};

use super::edges::{Certainty, EVERY, Edge, Edges, Followed};

/// A file, by its path from the codebase's top, its parts joined by `/`.
pub type File = String;

/// A set of files: each at most once, in the order of their paths.
pub type Files = BTreeSet<File>;

/// A unit: some of the graph's files, under a name.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Unit {
    /// The unit's name.
    pub name: String,
    /// The unit's files, in the order given.
    pub files: Vec<File>,
}

impl Unit {
    /// Returns the unit `name` that holds `files`.
    #[must_use]
    pub fn new(name: &str, files: &[&str]) -> Self {
        Self {
            name: name.to_owned(),
            files: files.iter().map(|&file| file.to_owned()).collect(),
        }
    }
}

/// What makes no graph (4.2, 4.5): the first fault found, in the order given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Malformed {
    /// An edge goes from or to a path that is no file of the graph.
    Edge(File),
    /// A unit, by its name, holds a path that is no file of the graph.
    Unit(String, File),
    /// A file is in two units, the second named.
    Shared(File, String),
    /// Two units have this one name.
    Named(String),
}

/// A graph: its files, edges and units, each list kept in the order given,
/// so that an implementation that reads the order can be told from one that
/// does not; and, for a unit graph, that each file is joined to every file
/// of its own unit, whatever is followed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Graph {
    files: Vec<File>,
    edges: Vec<Edge>,
    units: Vec<Unit>,
    joined: bool,
}

impl Graph {
    /// Returns the graph of `files`, `edges` and `units`.
    ///
    /// # Errors
    ///
    /// Returns what makes no graph: an edge whose end is no file, a unit
    /// that holds a path that is no file, a file in two units, or two units
    /// of one name.
    pub fn new(files: Vec<File>, edges: Vec<Edge>, units: Vec<Unit>) -> Result<Self, Malformed> {
        let known: Files = files.iter().cloned().collect();
        for edge in &edges {
            for end in [&edge.from, &edge.to] {
                if !known.contains(end) {
                    return Err(Malformed::Edge(end.clone()));
                }
            }
        }
        let mut names = Files::new();
        for unit in &units {
            if !names.insert(unit.name.clone()) {
                return Err(Malformed::Named(unit.name.clone()));
            }
        }
        let mut held: BTreeMap<&str, &str> = BTreeMap::new();
        for unit in &units {
            for file in &unit.files {
                if !known.contains(file) {
                    return Err(Malformed::Unit(unit.name.clone(), file.clone()));
                }
                if held
                    .insert(file, &unit.name)
                    .is_some_and(|other| other != unit.name)
                {
                    return Err(Malformed::Shared(file.clone(), unit.name.clone()));
                }
            }
        }
        Ok(Self::unchecked(files, edges, units))
    }

    /// Returns the graph of parts already known to make one.
    pub(crate) const fn unchecked(files: Vec<File>, edges: Vec<Edge>, units: Vec<Unit>) -> Self {
        Self {
            files,
            edges,
            units,
            joined: false,
        }
    }

    /// Returns the graph of parts already known to make one, each file
    /// joined to every file of its own unit at every point and with every
    /// set of mechanisms: a unit graph (4.3, 4.6).
    pub(crate) const fn joined(files: Vec<File>, edges: Vec<Edge>, units: Vec<Unit>) -> Self {
        Self {
            files,
            edges,
            units,
            joined: true,
        }
    }

    /// Returns the files, in the order given.
    #[must_use]
    pub fn files(&self) -> &[File] {
        &self.files
    }

    /// Returns the edges, in the order given.
    #[must_use]
    pub fn edges(&self) -> &[Edge] {
        &self.edges
    }

    /// Returns the units, in the order given.
    #[must_use]
    pub fn units(&self) -> &[Unit] {
        &self.units
    }

    /// Returns the set of the graph's files.
    #[must_use]
    pub fn file_set(&self) -> Files {
        self.files.iter().cloned().collect()
    }

    /// Returns the files of the unit `name`, and none where no unit has the
    /// name.
    #[must_use]
    pub fn unit_files(&self, name: &str) -> Files {
        self.units
            .iter()
            .filter(|unit| unit.name == name)
            .flat_map(|unit| unit.files.iter().cloned())
            .collect()
    }

    /// Returns the graph read at `certainty`, every edge followed: the
    /// certain graph's edges, or the possible graph's (2.4). An edge given as
    /// certain and as possible is in both (2.3).
    #[must_use]
    pub fn view(&self, certainty: Certainty) -> Edges {
        self.followed(certainty, &EVERY)
    }

    /// Returns the graph read at `certainty`, following the edges that
    /// `followed` follows: the certain or the possible graph of those edges
    /// (2.11), and on
    /// a unit graph each file joined to every file of its own unit (4.6).
    #[must_use]
    pub fn followed(&self, certainty: Certainty, followed: &Followed) -> Edges {
        let mut edges: Edges = self
            .edges
            .iter()
            .filter(|edge| certainty == Certainty::Possible || edge.certainty == Certainty::Certain)
            .filter(|edge| followed.follows(edge))
            .map(|edge| (edge.from.clone(), edge.to.clone()))
            .collect();
        if self.joined {
            for unit in &self.units {
                for from in &unit.files {
                    edges.extend(unit.files.iter().map(|to| (from.clone(), to.clone())));
                }
            }
        }
        edges
    }
}
