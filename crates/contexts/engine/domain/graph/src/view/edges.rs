// SPDX-License-Identifier: MIT OR Apache-2.0
//! A view: a frozen graph read as the certain graph or the possible one, followed up to a point and of a set of mechanisms.

use super::followed::Followed;
use super::point::Point;
use crate::edge::{Certainty, Edge, Loads, Manner};
use crate::graph::Graph;
use crate::id::{FileId, MechanismId, Role};
use crate::kind::Kind;

/// A view of a frozen graph: the certain graph or the possible one,
/// followed up to a point and of a set of mechanisms.
///
/// The view holds the graph's files, all of them, and follows some of its
/// edges: on the certain graph the certain edges alone, on the possible
/// graph every edge; of those, the edges whose hop word the point includes
/// and whose mechanism is named, or of any mechanism where none is named.
/// A view of the source files alone follows an edge only between two
/// source files.
#[derive(Clone, Debug)]
pub struct View<'bytes, R: Role> {
    /// The graph.
    graph: Graph<'bytes, R>,
    /// Which of the two graphs is read.
    certainty: Certainty,
    /// The point that the edges are followed up to.
    point: Point,
    /// The mechanisms named that the graph holds, in their order; none
    /// where every mechanism is followed.
    named: Option<Vec<MechanismId<R>>>,
    /// Which files an edge is followed between.
    among: Among,
}

/// The files that a view follows an edge between.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Among {
    /// Every file of the graph.
    Files,
    /// The source files alone.
    Sources,
}

impl<'bytes, R: Role> Graph<'bytes, R> {
    /// Returns the view of the graph read at `certainty`, the certain
    /// graph or the possible one, that follows what `followed` says. A
    /// label named that no edge of the graph is known by names no edge.
    #[must_use]
    pub fn view(&self, certainty: Certainty, followed: &Followed) -> View<'bytes, R> {
        let labels = followed.labels();
        let named =
            (labels.len() > 0).then(|| labels.filter_map(|label| self.mechanism(label)).collect());
        View {
            graph: *self,
            certainty,
            point: followed.point(),
            named,
            among: Among::Files,
        }
    }
}

impl<'bytes, R: Role> View<'bytes, R> {
    /// Returns the same view of the graph's source files alone: it follows
    /// an edge only where both its files are source files, so a test file
    /// reaches itself and nothing else, and nothing else reaches it.
    #[must_use]
    pub fn sources(self) -> Self {
        Self {
            among: Among::Sources,
            ..self
        }
    }

    /// Returns the graph that the view reads.
    #[must_use]
    pub const fn graph(&self) -> Graph<'bytes, R> {
        self.graph
    }

    /// Returns the graph that the view reads, borrowed: a walk asks it of
    /// each file that it meets, and a graph is some hundreds of bytes to
    /// copy.
    pub(crate) const fn graph_borrowed(&self) -> &Graph<'bytes, R> {
        &self.graph
    }

    /// Returns whether the view follows `edge`, an edge of its graph.
    #[must_use]
    pub fn follows(&self, edge: &Edge<R>) -> bool {
        self.reads(edge.certainty, edge.loads, edge.mechanism)
            && self.holds(edge.from)
            && self.holds(edge.to)
    }

    /// Returns whether the view follows an edge of `manner` between two
    /// files that it holds.
    pub(crate) fn reads_manner(&self, manner: Manner) -> bool {
        let mechanism = MechanismId::new(u32::from(manner.mechanism));
        self.reads(manner.certainty, manner.loads, mechanism)
    }

    /// Returns whether the view follows an edge of `certainty`, `loads` and
    /// `mechanism` between two files that it holds.
    fn reads(&self, certainty: Certainty, loads: Loads, mechanism: MechanismId<R>) -> bool {
        let read = match self.certainty {
            Certainty::Certain => certainty == Certainty::Certain,
            Certainty::Possible => true,
        };
        let named = self
            .named
            .as_ref()
            .is_none_or(|named| named.binary_search(&mechanism).is_ok());
        read && self.point.includes(loads) && named
    }

    /// Returns whether the view follows edges from and to `file`: any file,
    /// or a source file alone in a view of the source files.
    pub(crate) fn holds(&self, file: FileId<R>) -> bool {
        match self.among {
            Among::Files => true,
            Among::Sources => self.graph.kind(file) == Some(Kind::Source),
        }
    }

    /// Returns the edges that the view follows from `file`, in the graph's
    /// order, that of its edge rows.
    pub fn edges_from(
        &self,
        file: FileId<R>,
    ) -> impl Iterator<Item = Edge<R>> + use<'_, 'bytes, R> {
        self.graph
            .edges_from(file)
            .filter(|edge| self.follows(edge))
    }

    /// Returns the edges that the view follows to `file`, in the graph's
    /// order, that of the target sets that hold it and of their edge rows.
    pub fn edges_to(&self, file: FileId<R>) -> impl Iterator<Item = Edge<R>> + use<'_, 'bytes, R> {
        self.graph.edges_to(file).filter(|edge| self.follows(edge))
    }
}
