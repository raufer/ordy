// SPDX-License-Identifier: MIT OR Apache-2.0
//! An edge, its certainty, its when and its mechanism, a point and what a rule or a question counts, and a graph read as one set of edges (2.1 to 2.4 and 2.6 to 2.11 of `docs/spec/graph.md`).

use std::collections::BTreeSet;

use super::given::File;

/// Says how sure the graph is of an edge: surely there, or perhaps there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Certainty {
    /// The edge is surely there.
    Certain,
    /// The edge may be there.
    Possible,
}

/// Says when the file that an edge loads is loaded, by its hop word (2.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum When {
    /// At import: while the file that loads it is itself being loaded.
    AtImport,
    /// Later: when code of that file runs after it has loaded.
    Later,
    /// For types only: never while the program runs.
    ForTypes,
}

/// A point that a rule or a question counts the edges up to, each including
/// what the one before it includes (2.8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Point {
    /// `at-import`: the edges that load at import.
    AtImport,
    /// `loaded`: the edges that load at import or later.
    Loaded,
    /// `mentioned`: every edge, those for types only among them.
    Mentioned,
}

impl Point {
    /// Returns whether the point includes an edge of `when` (2.8).
    #[must_use]
    pub fn includes(self, when: When) -> bool {
        #[cfg(test)]
        {
            use crate::rules::fault::{Fault, carries};
            if carries(Fault::CountsLaterAtImport) && (self, when) == (Self::AtImport, When::Later)
            {
                return true;
            }
            if carries(Fault::PointIsASet) {
                return matches!(
                    (self, when),
                    (Self::AtImport, When::AtImport)
                        | (Self::Loaded, When::Later)
                        | (Self::Mentioned, When::ForTypes)
                );
            }
        }
        match (self, when) {
            (Self::AtImport | Self::Loaded | Self::Mentioned, When::AtImport)
            | (Self::Loaded | Self::Mentioned, When::Later)
            | (Self::Mentioned, When::ForTypes) => true,
            (Self::AtImport, When::Later | When::ForTypes) | (Self::Loaded, When::ForTypes) => {
                false
            }
        }
    }
}

/// The label of an edge's mechanism: how the edge is known (2.7). The labels
/// are an open set.
pub type Mechanism = String;

/// The label that [`Edge::new`] gives an edge: an import statement.
pub const IMPORT_STATEMENT: &str = "import statement";

/// What a rule or a question counts: the edges up to a point, of the
/// mechanisms named, or of every mechanism where none is named (2.9).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Counted {
    /// The point.
    pub up_to: Point,
    /// The mechanisms named, or `None` for every mechanism.
    pub mechanisms: Option<BTreeSet<Mechanism>>,
}

/// What a question outside a rule counts: every edge, up to `mentioned` and
/// of every mechanism (3.7 of `docs/spec/selector.md`).
pub static EVERY: Counted = Counted::up_to(Point::Mentioned);

impl Counted {
    /// Returns what counts the edges up to `point`, of every mechanism.
    #[must_use]
    pub const fn up_to(point: Point) -> Self {
        Self {
            up_to: point,
            mechanisms: None,
        }
    }

    /// Returns what counts the edges up to `point`, of the mechanisms
    /// `named` alone.
    #[must_use]
    pub fn naming(point: Point, named: &[&str]) -> Self {
        Self {
            up_to: point,
            mechanisms: Some(named.iter().map(|&label| label.to_owned()).collect()),
        }
    }

    /// Returns whether `edge` is counted: its when included by the point,
    /// and its mechanism named, or none named (2.9).
    #[must_use]
    pub fn counts(&self, edge: &Edge) -> bool {
        self.up_to.includes(edge.when)
            && self
                .mechanisms
                .as_ref()
                .is_none_or(|named| named.contains(&edge.mechanism))
    }
}

impl Default for Counted {
    fn default() -> Self {
        EVERY.clone()
    }
}

/// An edge: the file `from` can load the file `to`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Edge {
    /// The file that can load.
    pub from: File,
    /// The file that it can load.
    pub to: File,
    /// How sure the graph is of the edge.
    pub certainty: Certainty,
    /// When the file `to` is loaded.
    pub when: When,
    /// How the edge is known.
    pub mechanism: Mechanism,
}

impl Edge {
    /// Returns an edge from `from` to `to` of `certainty`, that loads at
    /// import and is known by an import statement.
    #[must_use]
    pub fn new(from: &str, to: &str, certainty: Certainty) -> Self {
        Self::known(from, to, certainty, When::AtImport, IMPORT_STATEMENT)
    }

    /// Returns an edge from `from` to `to` of `certainty`, `when` and
    /// `mechanism`.
    #[must_use]
    pub fn known(from: &str, to: &str, certainty: Certainty, when: When, mechanism: &str) -> Self {
        Self {
            from: from.to_owned(),
            to: to.to_owned(),
            certainty,
            when,
            mechanism: mechanism.to_owned(),
        }
    }
}

/// A graph read as one set of edges, each a pair of files from the first to
/// the second: the certain graph or the possible graph (2.4), as counted
/// (2.11).
pub type Edges = BTreeSet<(File, File)>;
