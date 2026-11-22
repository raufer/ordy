// SPDX-License-Identifier: MIT OR Apache-2.0
//! An edge, its certainty, and a graph read as one set of edges (2.1 to 2.4 of `docs/spec/graph.md`).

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

/// An edge: the file `from` can load the file `to`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Edge {
    /// The file that can load.
    pub from: File,
    /// The file that it can load.
    pub to: File,
    /// How sure the graph is of the edge.
    pub certainty: Certainty,
}

impl Edge {
    /// Returns an edge from `from` to `to` of `certainty`.
    #[must_use]
    pub fn new(from: &str, to: &str, certainty: Certainty) -> Self {
        Self {
            from: from.to_owned(),
            to: to.to_owned(),
            certainty,
        }
    }
}

/// A graph read as one set of edges, each a pair of files from the first to
/// the second: the certain graph or the possible graph (2.4).
pub type Edges = BTreeSet<(File, File)>;
