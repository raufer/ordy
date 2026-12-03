// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reach and the dependents of some files and external packages, by the routes that avoid a set, and the imports and the importers, one edge away (3.1 to 3.4 of `docs/spec/graph.md`, 3.8 to 3.22 of `docs/spec/selector.md`).

use crate::graph::Graph;
use crate::id::{ExternalId, FileId, Role};
use crate::row::Row;
use crate::view::{Point, View};

/// Some files of a graph, and some of its external packages.
pub(crate) type Nodes<R> = (Row<FileId<R>>, Row<ExternalId<R>>);

/// The edges that a walk follows: those between files that a view follows,
/// and, up to a point where one is given, those into external packages,
/// each certain, from which no edge leaves.
#[derive(Clone, Debug)]
pub(crate) struct Ways<'bytes, R: Role> {
    /// The view whose edges between files are followed.
    pub(crate) view: View<'bytes, R>,
    /// The point up to which an edge into an external package is followed,
    /// by its hop word; none where no such edge is.
    pub(crate) outward: Option<Point>,
}

impl<'bytes, R: Role> Ways<'bytes, R> {
    /// Returns the graph that the edges are of.
    fn graph(&self) -> Graph<'bytes, R> {
        self.view.graph()
    }

    /// Returns the external packages that `file` has a followed edge into.
    fn out_of(&self, file: FileId<R>) -> impl Iterator<Item = ExternalId<R>> + use<'bytes, R> {
        let outward = self.outward;
        self.graph()
            .externals_from(file)
            .filter(move |edge| outward.is_some_and(|point| point.includes(edge.loads)))
            .map(|edge| edge.package)
    }

    /// Returns the files that have a followed edge into a package of
    /// `packages`, in the order of their paths.
    fn importing(&self, packages: &Row<ExternalId<R>>) -> Vec<FileId<R>> {
        if packages.iter().next().is_none() {
            return Vec::new();
        }
        self.graph()
            .files()
            .filter(|file| self.out_of(*file).any(|package| packages.contains(package)))
            .collect()
    }
}

/// Returns the reach of `from` on `ways`: `from`, and every file and every
/// external package that a file of it reaches by a route of which no node
/// but the first and the last is in `avoided`. A route that starts at a
/// node of `avoided` goes on from it.
pub(crate) fn reach<R: Role>(ways: &Ways<'_, R>, from: Nodes<R>, avoided: &Nodes<R>) -> Nodes<R> {
    let (mut files, mut externals) = from;
    let mut frontier: Vec<FileId<R>> = files.iter().collect();
    while let Some(file) = frontier.pop() {
        for edge in ways.view.edges_from(file) {
            if files.insert(edge.to) && !avoided.0.contains(edge.to) {
                frontier.push(edge.to);
            }
        }
        for package in ways.out_of(file) {
            externals.insert(package);
        }
    }
    (files, externals)
}

/// Returns the dependents of `to` on `ways`: `to`, and every file that
/// reaches a file or an external package of it by a route of which no node
/// but the first and the last is in `avoided`. A route that ends at a node
/// of `avoided` is walked back from it.
pub(crate) fn dependents<R: Role>(
    ways: &Ways<'_, R>,
    to: Nodes<R>,
    avoided: &Nodes<R>,
) -> Nodes<R> {
    let (mut files, externals) = to;
    let mut frontier: Vec<FileId<R>> = files.iter().collect();
    for file in ways.importing(&externals) {
        if files.insert(file) && !avoided.0.contains(file) {
            frontier.push(file);
        }
    }
    while let Some(file) = frontier.pop() {
        for edge in ways.view.edges_to(file) {
            if files.insert(edge.from) && !avoided.0.contains(edge.from) {
                frontier.push(edge.from);
            }
        }
    }
    (files, externals)
}

/// Returns the imports of `from` on `ways`: every file and every external
/// package that a file of `from` has an edge into, and no other.
pub(crate) fn imports<R: Role>(ways: &Ways<'_, R>, from: &Nodes<R>) -> Nodes<R> {
    let mut found: Nodes<R> = (Row::none(), Row::none());
    for file in from.0.iter() {
        for edge in ways.view.edges_from(file) {
            found.0.insert(edge.to);
        }
        for package in ways.out_of(file) {
            found.1.insert(package);
        }
    }
    found
}

/// Returns the importers of `to` on `ways`: every file that has an edge
/// into a file or an external package of `to`, and no other.
pub(crate) fn importers<R: Role>(ways: &Ways<'_, R>, to: &Nodes<R>) -> Nodes<R> {
    let mut found: Row<FileId<R>> = ways.importing(&to.1).into_iter().collect();
    for file in to.0.iter() {
        for edge in ways.view.edges_to(file) {
            found.insert(edge.from);
        }
    }
    (found, Row::none())
}
