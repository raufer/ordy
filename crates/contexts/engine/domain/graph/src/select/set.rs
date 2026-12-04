// SPDX-License-Identifier: MIT OR Apache-2.0
//! The set that a selector names: some files and external packages of a graph, or some of its units (1.1, 2.1 to 2.6 and 7.1 to 7.5 of `docs/spec/selector.md`).

use crate::algo::Nodes;
use crate::graph::Graph;
use crate::id::{ExternalId, FileId, Role, UnitId};
use crate::row::Row;

/// The set that a selector names on a graph, of one of two sorts: a set of
/// files, some files of the graph and some of its external packages; or a set
/// of units, some of its units. It is read beside the graph that it is of.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Set<R: Role>(Sort<R>);

/// The two sorts of a set.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Sort<R: Role> {
    /// A set of files, with its external packages.
    Files(Row<FileId<R>>, Row<ExternalId<R>>),
    /// A set of units.
    Units(Row<UnitId<R>>),
}

/// An operator that joins two sets.
#[derive(Clone, Copy)]
enum Join {
    Union,
    Intersection,
    Difference,
}

impl Join {
    /// Returns what the operator makes of two rows.
    fn of<I: crate::id::Id>(self, one: Row<I>, other: &Row<I>) -> Row<I> {
        match self {
            Self::Union => one.union(other),
            Self::Intersection => one.intersection(other),
            Self::Difference => one.difference(other),
        }
    }
}

impl<R: Role> Set<R> {
    /// Returns the set of files that holds `files` and `externals`.
    pub fn of_files(
        files: impl IntoIterator<Item = FileId<R>>,
        externals: impl IntoIterator<Item = ExternalId<R>>,
    ) -> Self {
        Self(Sort::Files(
            files.into_iter().collect(),
            externals.into_iter().collect(),
        ))
    }

    /// Returns the set of files that holds `nodes`.
    pub(super) fn of_nodes(nodes: Nodes<R>) -> Self {
        Self(Sort::Files(nodes.0, nodes.1))
    }

    /// Returns the set of units that holds `units`.
    pub fn of_units(units: impl IntoIterator<Item = UnitId<R>>) -> Self {
        Self(Sort::Units(units.into_iter().collect()))
    }

    /// Returns whether it is a set of units.
    #[must_use]
    pub const fn is_of_units(&self) -> bool {
        match self.0 {
            Sort::Units(_) => true,
            Sort::Files(..) => false,
        }
    }

    /// Returns the files of the set on `graph`, in the order of their paths:
    /// its own, or those of its units.
    pub fn files(&self, graph: &Graph<'_, R>) -> impl Iterator<Item = FileId<R>> {
        self.nodes(graph).0.iter().collect::<Vec<_>>().into_iter()
    }

    /// Returns the external packages of the set, in the order of their
    /// names; none of a set of units.
    pub fn externals(&self) -> impl Iterator<Item = ExternalId<R>> {
        match &self.0 {
            Sort::Files(_, externals) => Some(externals.iter()),
            Sort::Units(_) => None,
        }
        .into_iter()
        .flatten()
    }

    /// Returns the units of the set on `graph`, in the order of their names:
    /// its own, or those that hold a file of it.
    pub fn units(&self, graph: &Graph<'_, R>) -> impl Iterator<Item = UnitId<R>> {
        let row: Row<UnitId<R>> = match &self.0 {
            Sort::Units(units) => units.clone(),
            Sort::Files(files, _) => files
                .iter()
                .filter_map(|file| graph.unit_of(file))
                .collect(),
        };
        row.iter().collect::<Vec<_>>().into_iter()
    }

    /// Returns whether the set on `graph` holds `file`, or a unit of it does.
    #[must_use]
    pub fn holds_file(&self, graph: &Graph<'_, R>, file: FileId<R>) -> bool {
        match &self.0 {
            Sort::Files(files, _) => files.contains(file),
            Sort::Units(units) => graph.unit_of(file).is_some_and(|unit| units.contains(unit)),
        }
    }

    /// Returns what is in this set or in `other`, both of `graph`.
    #[must_use]
    pub fn union(self, other: Self, graph: &Graph<'_, R>) -> Self {
        self.joined(Join::Union, other, graph)
    }

    /// Returns what is in this set and in `other`, both of `graph`.
    #[must_use]
    pub fn intersection(self, other: Self, graph: &Graph<'_, R>) -> Self {
        self.joined(Join::Intersection, other, graph)
    }

    /// Returns what is in this set and not in `other`, both of `graph`.
    #[must_use]
    pub fn difference(self, other: Self, graph: &Graph<'_, R>) -> Self {
        self.joined(Join::Difference, other, graph)
    }

    /// Returns what `join` makes of this set and `other`: of two sets of
    /// units a set of units, and otherwise a set of files.
    fn joined(self, join: Join, other: Self, graph: &Graph<'_, R>) -> Self {
        Self(match (self.0, other.0) {
            (Sort::Units(one), Sort::Units(other)) => Sort::Units(join.of(one, &other)),
            (one @ Sort::Files(..), other @ (Sort::Files(..) | Sort::Units(_)))
            | (one @ Sort::Units(_), other @ Sort::Files(..)) => {
                let (files, externals) = Self(one).into_nodes(graph);
                let (others, beyond) = Self(other).into_nodes(graph);
                Sort::Files(join.of(files, &others), join.of(externals, &beyond))
            }
        })
    }

    /// Returns the set of files with those of `files` alone, and its
    /// external packages; a set of units as it is.
    pub(super) fn held(self, files: &Row<FileId<R>>) -> Self {
        match self.0 {
            Sort::Files(own, externals) => Self(Sort::Files(own.intersection(files), externals)),
            Sort::Units(units) => Self(Sort::Units(units)),
        }
    }

    /// Returns the files and the external packages of the set on `graph`:
    /// its own, or the files of its units, for which it stands.
    fn nodes(&self, graph: &Graph<'_, R>) -> Nodes<R> {
        self.clone().into_nodes(graph)
    }

    /// Returns what [`Set::nodes`] returns, of a set that is no longer read.
    pub(super) fn into_nodes(self, graph: &Graph<'_, R>) -> Nodes<R> {
        match self.0 {
            Sort::Files(files, externals) => (files, externals),
            Sort::Units(units) => (
                units
                    .iter()
                    .flat_map(|unit| graph.unit_files(unit))
                    .collect(),
                Row::none(),
            ),
        }
    }
}
