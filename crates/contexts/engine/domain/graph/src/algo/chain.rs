// SPDX-License-Identifier: MIT OR Apache-2.0
//! The witness from one set to another: the chain on the certain graph followed, and else on the possible one, each hop the first edge that joins its two nodes (3.5, 3.6 and 3.11 to 3.18 of `docs/spec/graph.md`).

use crate::edge::{Certainty, Edge, Loads};
use crate::graph::{External, Graph};
use crate::id::{ExternalId, FileId, Role};
use crate::row::Row;
use crate::select::Set;
use crate::view::Followed;

use super::walk::{Nodes, Ways};

/// A node of a graph: a file, or an external package (2.26 of
/// `docs/spec/graph.md`). A file comes before a package, and two of one
/// sort compare by their ids, which is the order of their paths or of their
/// names (3.18).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Node<R: Role> {
    /// A file.
    File(FileId<R>),
    /// An external package.
    External(ExternalId<R>),
}

/// One hop of a chain: the edge that it shows (3.11, 3.17).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hop<R: Role> {
    /// An edge from a file to a file.
    File(Edge<R>),
    /// An edge from a file into an external package, which is certain and
    /// by an import statement.
    External(External<R>),
}

impl<R: Role> Hop<R> {
    /// Returns the file that the hop leaves.
    #[must_use]
    pub const fn from(&self) -> FileId<R> {
        match self {
            Self::File(edge) => edge.from,
            Self::External(edge) => edge.from,
        }
    }

    /// Returns the node that the hop reaches.
    #[must_use]
    pub const fn to(&self) -> Node<R> {
        match self {
            Self::File(edge) => Node::File(edge.to),
            Self::External(edge) => Node::External(edge.package),
        }
    }

    /// Returns how sure the graph is of the edge that the hop shows.
    #[must_use]
    pub const fn certainty(&self) -> Certainty {
        match self {
            Self::File(edge) => edge.certainty,
            Self::External(_) => Certainty::Certain,
        }
    }

    /// Returns the hop word of the edge that the hop shows.
    #[must_use]
    pub const fn loads(&self) -> Loads {
        match self {
            Self::File(edge) => edge.loads,
            Self::External(edge) => edge.loads,
        }
    }
}

/// The witness from one set to another: a chain, as its first node and its
/// hops (3.14).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Witness<R: Role> {
    /// The first node of the chain, in the first set.
    pub start: Node<R>,
    /// Its hops, in the route's order: none where the start is in the
    /// second set.
    pub hops: Vec<Hop<R>>,
}

impl<R: Role> Witness<R> {
    /// Returns the last node of the chain, in the second set.
    #[must_use]
    pub fn end(&self) -> Node<R> {
        self.hops.last().map_or(self.start, Hop::to)
    }

    /// Returns whether the chain is certain, each of its hops showing a
    /// certain edge, or possible (3.13).
    #[must_use]
    pub fn certainty(&self) -> Certainty {
        if self
            .hops
            .iter()
            .all(|hop| hop.certainty() == Certainty::Certain)
        {
            Certainty::Certain
        } else {
            Certainty::Possible
        }
    }

    /// Returns the chain's weakest hop word: the last, at import before
    /// later before for types only, of those that its hops show; none for
    /// a chain of no hop (3.13).
    #[must_use]
    pub fn weakest(&self) -> Option<Loads> {
        self.hops.iter().map(Hop::loads).max()
    }
}

impl<R: Role> Graph<'_, R> {
    /// Returns the witness from `from` to `to`, following what `followed`
    /// follows and avoiding `avoided`: the chain on the certain graph so
    /// followed where there is one, else on the possible graph so
    /// followed, else none (3.14 of `docs/spec/graph.md`). A route takes no
    /// step in `avoided`, a node between its first and its last (3.16),
    /// and ends at an external package by the edge into it, never passing
    /// through one (3.17). Of a set of units, its files are asked.
    #[must_use]
    pub fn witness(
        &self,
        from: &Set<R>,
        to: &Set<R>,
        followed: &Followed,
        avoided: &Set<R>,
    ) -> Option<Witness<R>> {
        let nodes =
            |set: &Set<R>| -> Nodes<R> { (set.files(self).collect(), set.externals().collect()) };
        let (from, to, avoided) = (nodes(from), nodes(to), nodes(avoided));
        [Certainty::Certain, Certainty::Possible]
            .into_iter()
            .find_map(|certainty| {
                let ways = Ways::following(self, certainty, followed);
                Search::new(&ways, &from, &to, &avoided).witness()
            })
    }
}

/// The breadth-first search of one view: for each file the layer at which
/// a route from the first set first reaches it, the layer of each external
/// package so, and the files of each layer.
struct Search<'s, 'bytes, R: Role> {
    /// The edges followed.
    ways: &'s Ways<'bytes, R>,
    /// The second set.
    to: &'s Nodes<R>,
    /// The set avoided.
    avoided: &'s Nodes<R>,
    /// The layer of each file reached, by its index, from 1; 0 for one not
    /// reached.
    file_layer: Vec<u32>,
    /// The layer of each external package reached, by its index, from 1.
    package_layer: Vec<u32>,
    /// The files of each layer, the first set's in the first.
    layers: Vec<Vec<FileId<R>>>,
    /// The external packages of the first set.
    packages: Vec<ExternalId<R>>,
}

impl<'s, 'bytes, R: Role> Search<'s, 'bytes, R> {
    /// Returns the search from `from` to `to` on `ways`, avoiding
    /// `avoided`, walked layer by layer until a layer holds a node of `to`.
    fn new(
        ways: &'s Ways<'bytes, R>,
        from: &Nodes<R>,
        to: &'s Nodes<R>,
        avoided: &'s Nodes<R>,
    ) -> Self {
        let graph = ways.view.graph();
        let mut search = Self {
            ways,
            to,
            avoided,
            file_layer: vec![0; graph.files().len()],
            package_layer: vec![0; graph.externals().len()],
            layers: vec![from.0.iter().collect()],
            packages: from.1.iter().collect(),
        };
        for file in from.0.iter() {
            search.mark(Node::File(file), 1);
        }
        for package in from.1.iter() {
            search.mark(Node::External(package), 1);
        }
        let mut ended = search.ends(0);
        while !ended && search.layers.last().is_some_and(|layer| !layer.is_empty()) {
            search.grow();
            ended = search.ends(search.layers.len() - 1);
        }
        search
    }

    /// Marks `node` as reached at `layer`, counted from 1, where it is not
    /// yet; returns whether it was not.
    fn mark(&mut self, node: Node<R>, layer: u32) -> bool {
        let slot = match node {
            Node::File(file) => self.file_layer.get_mut(at(file.index())),
            Node::External(package) => self.package_layer.get_mut(at(package.index())),
        };
        match slot {
            Some(slot) if *slot == 0 => {
                *slot = layer;
                true
            }
            Some(_) | None => false,
        }
    }

    /// Returns the layer, counted from 1, at which `node` was reached; 0
    /// where it was not.
    fn layer(&self, node: Node<R>) -> u32 {
        match node {
            Node::File(file) => self.file_layer.get(at(file.index())),
            Node::External(package) => self.package_layer.get(at(package.index())),
        }
        .copied()
        .unwrap_or(0)
    }

    /// Adds the next layer: the files that a file of the last reaches by
    /// one followed edge and that no layer holds, and marks the external
    /// packages that it has a followed edge into. A file avoided goes on
    /// only from the first layer.
    fn grow(&mut self) {
        let depth = self.layers.len();
        let next_layer = u32::try_from(depth + 1).unwrap_or(u32::MAX);
        let last = self.layers.last().cloned().unwrap_or_default();
        let mut next = Vec::new();
        for file in last {
            if depth > 1 && self.avoided.0.contains(file) {
                continue;
            }
            for edge in self.ways.view.edges_from(file) {
                if self.mark(Node::File(edge.to), next_layer) {
                    next.push(edge.to);
                }
            }
            for package in self.ways.out_of(file) {
                self.mark(Node::External(package), next_layer);
            }
        }
        next.sort_unstable();
        self.layers.push(next);
    }

    /// Returns whether the layer at `depth`, counted from 0, holds a node of
    /// the second set.
    fn ends(&self, depth: usize) -> bool {
        let layer = u32::try_from(depth + 1).unwrap_or(u32::MAX);
        self.to
            .0
            .iter()
            .any(|file| self.layer(Node::File(file)) == layer)
            || self
                .to
                .1
                .iter()
                .any(|package| self.layer(Node::External(package)) == layer)
    }

    /// Returns the nodes that a node of the layer at `depth` steps to on a
    /// followed edge, which the next layer holds.
    fn steps(&self, file: FileId<R>, depth: usize) -> Vec<Node<R>> {
        let next = u32::try_from(depth + 2).unwrap_or(u32::MAX);
        let files = self
            .ways
            .view
            .edges_from(file)
            .map(|edge| Node::File(edge.to));
        let packages = self.ways.out_of(file).map(Node::External);
        let mut steps: Vec<Node<R>> = files
            .chain(packages)
            .filter(|node| self.layer(*node) == next)
            .collect();
        steps.sort_unstable();
        steps.dedup();
        steps
    }

    /// Returns the nodes of the second set that the layer at `last`, the
    /// search's last, holds, in their order.
    fn ends_at(&self, last: usize) -> Vec<Node<R>> {
        let ending = |node: &Node<R>| match node {
            Node::File(file) => self.to.0.contains(*file),
            Node::External(package) => self.to.1.contains(*package),
        };
        let files = self
            .layers
            .get(last)
            .into_iter()
            .flatten()
            .map(|file| Node::File(*file));
        let packages: Vec<Node<R>> = if last == 0 {
            self.packages
                .iter()
                .map(|package| Node::External(*package))
                .collect()
        } else {
            self.to
                .1
                .iter()
                .filter(|package| self.layer(Node::External(*package)) == layer_of(last))
                .map(Node::External)
                .collect()
        };
        files.chain(packages).filter(ending).collect()
    }

    /// Returns, back from `ends`, the nodes of the second set in the layer
    /// at `last`, the files of each layer that lie on a shortest route,
    /// none avoided past the first layer.
    fn useful(&self, last: usize, ends: &[Node<R>]) -> Option<Useful<R>> {
        let mut useful = Useful {
            files: vec![Row::none(); last + 1],
            packages: Row::none(),
        };
        for node in ends {
            match node {
                Node::File(file) => {
                    useful.files.get_mut(last)?.insert(*file);
                }
                Node::External(package) => {
                    useful.packages.insert(*package);
                }
            }
        }
        for depth in (0..last).rev() {
            let on: Vec<FileId<R>> = self
                .layers
                .get(depth)?
                .iter()
                .copied()
                .filter(|file| depth == 0 || !self.avoided.0.contains(*file))
                .filter(|file| {
                    self.steps(*file, depth)
                        .iter()
                        .any(|node| useful.holds(*node, depth + 1))
                })
                .collect();
            let row = useful.files.get_mut(depth)?;
            for file in on {
                row.insert(file);
            }
        }
        Some(useful)
    }

    /// Returns the witness that the search found: from the least node of
    /// the first layer that lies on a shortest route, at each layer the
    /// least that the one before steps to and that lies on one (3.5, 3.6,
    /// 3.18); each hop the first edge that joins its two nodes (3.11).
    fn witness(&self) -> Option<Witness<R>> {
        let last = self.layers.len().checked_sub(1)?;
        let ends = self.ends_at(last);
        if ends.is_empty() {
            return None;
        }
        let useful = self.useful(last, &ends)?;
        let start = if last == 0 {
            ends.iter().min().copied()?
        } else {
            Node::File(useful.files.first()?.iter().next()?)
        };
        let mut hops = Vec::with_capacity(last);
        let mut at = start;
        for depth in 0..last {
            let Node::File(file) = at else {
                return None;
            };
            let next = self
                .steps(file, depth)
                .into_iter()
                .find(|node| useful.holds(*node, depth + 1))?;
            hops.push(self.shown(file, next)?);
            at = next;
        }
        Some(Witness { start, hops })
    }

    /// Returns the hop from `file` to `next`: of the followed edges that
    /// join them, the first, a certain one before a possible one, then by
    /// hop word, then by the mechanism's label; into a package, the edge of
    /// the first hop word (3.11, 3.17).
    fn shown(&self, file: FileId<R>, next: Node<R>) -> Option<Hop<R>> {
        match next {
            Node::File(to) => self
                .ways
                .view
                .edges_from(file)
                .filter(|edge| edge.to == to)
                .min_by_key(|edge| (edge.certainty, edge.loads, edge.mechanism))
                .map(Hop::File),
            Node::External(package) => self
                .ways
                .followed_out(file)
                .filter(|edge| edge.package == package)
                .min_by_key(|edge| edge.loads)
                .map(Hop::External),
        }
    }
}

/// The nodes of each layer of a search that lie on a shortest route.
struct Useful<R: Role> {
    /// The files, of each layer by its depth.
    files: Vec<Row<FileId<R>>>,
    /// The external packages, each of the last layer.
    packages: Row<ExternalId<R>>,
}

impl<R: Role> Useful<R> {
    /// Returns whether `node`, of the layer at `depth`, lies on a shortest
    /// route.
    fn holds(&self, node: Node<R>, depth: usize) -> bool {
        match node {
            Node::File(file) => self.files.get(depth).is_some_and(|row| row.contains(file)),
            Node::External(package) => self.packages.contains(package),
        }
    }
}

/// Returns the layer, counted from 1, of the layer at `depth`, counted
/// from 0.
fn layer_of(depth: usize) -> u32 {
    u32::try_from(depth + 1).unwrap_or(u32::MAX)
}

/// Returns `index` as a place in a list.
fn at(index: u32) -> usize {
    usize::try_from(index).unwrap_or(usize::MAX)
}
