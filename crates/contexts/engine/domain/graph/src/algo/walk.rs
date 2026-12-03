// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reach and the dependents of some files and external packages, by the routes that avoid a set, and the imports and the importers, one edge away (3.1 to 3.4 of `docs/spec/graph.md`, 3.8 to 3.22 of `docs/spec/selector.md`).
//!
//! A reach or a dependents reads each target set once: the files of a
//! target set are what every edge row into it goes to, so a walk that has
//! read them once finds nothing new there again. An edge row into one file
//! is one edge, read as it is met, with no target set and no mark. A walk's
//! time is linear in the files, the edge rows and the target sets' files
//! that it meets, and not in the edges, which on a graph whose files share
//! their targets are many more.

#[cfg(test)]
use std::cell::Cell;

use crate::graph::{Back, Graph, Onward};
use crate::id::{ExternalId, FileId, Role};
use crate::row::Row;
use crate::snapshot::Target;
use crate::view::{Point, View};

#[cfg(test)]
thread_local! {
    /// How many files of target sets and of edge rows into them the walks of
    /// this thread have read.
    static READ: Cell<usize> = const { Cell::new(0) };
}

/// Returns how many files of target sets and of edge rows into them the
/// walks of this thread have read, and starts the count again.
#[cfg(test)]
pub(crate) fn read() -> usize {
    READ.with(Cell::take)
}

/// Counts one file read by a walk.
fn counted() {
    #[cfg(test)]
    READ.with(|read| read.set(read.get() + 1));
}

/// The target sets that a walk has read, one bit each, the list grown as
/// the walk meets a target set further on: a walk that meets few target
/// sets allocates little, whatever the graph holds.
#[derive(Default)]
struct Walked(Vec<u64>);

impl Walked {
    /// Marks `set`; returns whether it was not marked yet.
    fn first(&mut self, set: usize) -> bool {
        let word = set / 64;
        if self.0.len() <= word {
            self.0.resize(word + 1, 0);
        }
        self.0.get_mut(word).is_some_and(|held| {
            let bit = 1 << (set % 64);
            let first = *held & bit == 0;
            *held |= bit;
            first
        })
    }
}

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
    const fn graph(&self) -> &Graph<'bytes, R> {
        self.view.graph_borrowed()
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
    /// `packages`, in the order of their paths: from the edges into each
    /// package, which the graph's snapshot derives on the first ask.
    fn importing(&self, packages: &Row<ExternalId<R>>) -> Row<FileId<R>> {
        let Some(point) = self.outward else {
            return Row::none();
        };
        let graph = self.graph();
        packages
            .iter()
            .flat_map(|package| graph.externals_to(package))
            .filter(|edge| point.includes(edge.loads))
            .map(|edge| edge.from)
            .collect()
    }

    /// Gives `each` the files that `file` has a followed edge into, read
    /// by `rows`: by the edge rows into one file and those whose target sets
    /// `walked` does not mark yet, and marks those: one mark for each target
    /// set of the graph.
    fn onward(
        &self,
        rows: &Onward<'bytes, R>,
        file: FileId<R>,
        walked: &mut Walked,
        mut each: impl FnMut(FileId<R>),
    ) {
        if !self.view.holds(file) {
            return;
        }
        for (manner, target) in rows.rows(file) {
            if !self.view.reads_manner(manner) {
                continue;
            }
            let set = match target {
                Target::Set(set) => set,
                Target::File(to) => {
                    counted();
                    let to = u32::try_from(to).map(FileId::new);
                    if let Some(to) = to.ok().filter(|to| self.view.holds(*to)) {
                        each(to);
                    }
                    continue;
                }
            };
            if !walked.first(set) {
                continue;
            }
            for to in rows.files(set) {
                counted();
                if self.view.holds(to) {
                    each(to);
                }
            }
        }
    }

    /// Gives `each` the files that have a followed edge into `file`, read
    /// by `rows`: by the edge rows into it alone and the target sets that
    /// hold it and that `walked` does not mark yet, and marks those: one mark
    /// for each target set of the graph.
    fn back(
        &self,
        rows: Back<'bytes, R>,
        file: FileId<R>,
        walked: &mut Walked,
        mut each: impl FnMut(FileId<R>),
    ) {
        if !self.view.holds(file) {
            return;
        }
        for (from, manner) in rows.alone(file) {
            counted();
            if self.view.reads_manner(manner) && self.view.holds(from) {
                each(from);
            }
        }
        for set in rows.sets(file) {
            if !walked.first(set) {
                continue;
            }
            for (from, manner) in rows.rows(set) {
                counted();
                if self.view.reads_manner(manner) && self.view.holds(from) {
                    each(from);
                }
            }
        }
    }
}

/// Returns the reach of `from` on `ways`: `from`, and every file and every
/// external package that a file of it reaches by a route of which no node
/// but the first and the last is in `avoided`. A route that starts at a
/// node of `avoided` goes on from it.
pub(crate) fn reach<R: Role>(ways: &Ways<'_, R>, from: Nodes<R>, avoided: &Nodes<R>) -> Nodes<R> {
    let (mut files, mut externals) = from;
    let mut frontier: Vec<FileId<R>> = files.iter().collect();
    let rows = ways.graph().onward();
    let mut walked = Walked::default();
    while let Some(file) = frontier.pop() {
        ways.onward(&rows, file, &mut walked, |to| {
            if files.insert(to) && !avoided.0.contains(to) {
                frontier.push(to);
            }
        });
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
    for file in ways.importing(&externals).iter() {
        if files.insert(file) && !avoided.0.contains(file) {
            frontier.push(file);
        }
    }
    let rows = ways.graph().back();
    let mut walked = Walked::default();
    while let Some(file) = frontier.pop() {
        ways.back(rows, file, &mut walked, |from| {
            if files.insert(from) && !avoided.0.contains(from) {
                frontier.push(from);
            }
        });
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
    let mut found = ways.importing(&to.1);
    for file in to.0.iter() {
        for edge in ways.view.edges_to(file) {
            found.insert(edge.from);
        }
    }
    (found, Row::none())
}
