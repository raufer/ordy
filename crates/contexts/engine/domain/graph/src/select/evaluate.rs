// SPDX-License-Identifier: MIT OR Apache-2.0
//! The set that a selector names on a graph, read at each sign, with the member in hand (sections 1 to 4 and 7 of `docs/spec/selector.md`, 5.1 of `docs/spec/rules.md`).

use std::error::Error;
use std::fmt;

use super::among;
use super::path;
use super::selector::{Call, Node, Operator, Routes, Selector};
use super::set::Set;
use crate::algo::{Nodes, Ways, dependents, importers, imports, reach};
use crate::edge::Certainty;
use crate::graph::Graph;
use crate::id::{FileId, Role};
use crate::link::IMPORT_STATEMENT;
use crate::row::Row;
use crate::view::{Followed, Point};

/// The graph that a selector reads at each sign: the one read at every
/// positive place, and the one read at every negative place, the second
/// part of a difference and a set to avoid (section 4 of
/// `docs/spec/rules.md`), with what a reach or a dependents follows where it
/// is given no point, and the point of an imports or an importers given
/// none (3.7 and 3.11 of `docs/spec/selector.md`).
#[derive(Clone, Copy, Debug)]
pub struct Signs<'f> {
    /// The graph read at a positive place: the certain one or the possible
    /// one.
    pub positive: Certainty,
    /// The graph read at a negative place.
    pub negative: Certainty,
    /// What a reach or a dependents follows where it is given no point, and
    /// the point of an imports or an importers given none.
    pub followed: &'f Followed,
}

impl Signs<'_> {
    /// Returns the signs with their two graphs swapped: those of a place of
    /// the other sign.
    #[must_use]
    pub const fn flipped(self) -> Self {
        Self {
            positive: self.negative,
            negative: self.positive,
            followed: self.followed,
        }
    }
}

/// The member in hand: the files that `self` names, and those that
/// `siblings(self)` names, as the subject is read at each sign: as the
/// signs of the place where the name stands give it, and as the flipped
/// signs do (4.7 of `docs/spec/rules.md`). Each is files alone, so that
/// `self` never names a unit or an external package.
#[derive(Clone, Copy, Debug)]
pub struct Binding<'s, R: Role> {
    /// The files of the member in hand.
    pub member: &'s [FileId<R>],
    /// The files of every other member.
    pub siblings: &'s [FileId<R>],
    /// The files of the member in hand, as the flipped signs give them.
    pub member_flipped: &'s [FileId<R>],
    /// The files of every other member, as the flipped signs give them.
    pub siblings_flipped: &'s [FileId<R>],
}

impl<R: Role> Binding<'_, R> {
    /// Returns the binding with the subject's two readings swapped.
    #[must_use]
    pub const fn flipped(self) -> Self {
        Self {
            member: self.member_flipped,
            siblings: self.siblings_flipped,
            member_flipped: self.member,
            siblings_flipped: self.siblings,
        }
    }
}

/// Says that a selector names `self` or `siblings(self)` where no member is
/// in hand, so that it names no set (4.3 of `docs/spec/selector.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unbound;

impl fmt::Display for Unbound {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(
            "The selector names `self` or `siblings(self)`, and no member is in hand. Ask it with a member in hand, or name the member's files instead.",
        )
    }
}

impl Error for Unbound {}

impl Selector {
    /// Returns the set that the selector names on `graph`, read at
    /// `signs`, with `binding` as the member in hand.
    ///
    /// # Errors
    ///
    /// Returns [`Unbound`] where the selector names `self` or
    /// `siblings(self)` and `binding` is `None`.
    pub fn set<R: Role>(
        &self,
        graph: &Graph<'_, R>,
        signs: Signs<'_>,
        binding: Option<Binding<'_, R>>,
    ) -> Result<Set<R>, Unbound> {
        let asked = Asked {
            graph: *graph,
            signs,
            binding,
        };
        asked.set(self.node())
    }
}

/// A selector asked of a graph: the graph, the signs of the place asked,
/// and the member in hand.
#[derive(Clone, Copy)]
struct Asked<'a, 'bytes, R: Role> {
    /// The graph.
    graph: Graph<'bytes, R>,
    /// The signs of the place.
    signs: Signs<'a>,
    /// The member in hand, where one is.
    binding: Option<Binding<'a, R>>,
}

impl<'bytes, R: Role> Asked<'_, 'bytes, R> {
    /// Returns the same asked at a place of the other sign.
    fn flipped(self) -> Self {
        Self {
            signs: self.signs.flipped(),
            binding: self.binding.map(Binding::flipped),
            ..self
        }
    }

    /// Returns the set that `node` names.
    fn set(self, node: &Node) -> Result<Set<R>, Unbound> {
        Ok(match node {
            Node::Path(path) => Set::of_files(among::named(&self.graph, path), []),
            Node::Unit(name) => Set::of_units(self.graph.units().filter(|unit| {
                self.graph
                    .unit_name(*unit)
                    .is_some_and(|unit| path::is_named(name, unit))
            })),
            Node::External(name) => Set::of_files(
                [],
                self.graph.externals().filter(|package| {
                    self.graph
                        .external_name(*package)
                        .is_some_and(|package| path::holds_package(name, package))
                }),
            ),
            Node::Kind(kind) => Set::of_files(
                self.graph
                    .files()
                    .filter(|file| self.graph.kind(*file) == Some(*kind)),
                [],
            ),
            Node::Member => Set::of_files(self.binding.ok_or(Unbound)?.member.iter().copied(), []),
            Node::Siblings => {
                Set::of_files(self.binding.ok_or(Unbound)?.siblings.iter().copied(), [])
            }
            Node::Operation(operator, first, rest) => self.operation(*operator, first, rest)?,
            Node::Call(call, part) => self.call(call, part)?,
        })
    }

    /// Returns the set that `operator` makes of `first` and of each of `rest`
    /// after it, from the left; each of `rest` read at the other sign where
    /// it is the second part of a difference.
    fn operation(self, operator: Operator, first: &Node, rest: &[Node]) -> Result<Set<R>, Unbound> {
        let graph = &self.graph;
        rest.iter().try_fold(self.set(first)?, |made, part| {
            Ok(match operator {
                Operator::Union => made.union(self.set(part)?, graph),
                Operator::Intersect => made.intersection(self.set(part)?, graph),
                Operator::Except => made.difference(self.flipped().set(part)?, graph),
            })
        })
    }

    /// Returns the set that `call` makes of the set that `part` names.
    fn call(self, call: &Call, part: &Node) -> Result<Set<R>, Unbound> {
        let (set, graph) = (self.set(part)?, &self.graph);
        Ok(match call {
            Call::Reach(routes) => Set::of_nodes(reach(
                &self.routed(routes),
                set.into_nodes(graph),
                &self.avoided(routes)?,
            )),
            Call::Dependents(routes) => Set::of_nodes(dependents(
                &self.routed(routes),
                set.into_nodes(graph),
                &self.avoided(routes)?,
            )),
            Call::Imports(point) => {
                Set::of_nodes(imports(&self.naming(*point), &set.into_nodes(graph)))
            }
            Call::Importers(point) => {
                Set::of_nodes(importers(&self.naming(*point), &set.into_nodes(graph)))
            }
            Call::Units => Set::of_units(set.units(graph)),
            Call::Files => Set::of_nodes((set.into_nodes(graph).0, Row::none())),
        })
    }

    /// Returns the files and the external packages of the set that `routes`
    /// avoid, read at the other sign; none where they avoid none.
    fn avoided(self, routes: &Routes) -> Result<Nodes<R>, Unbound> {
        routes.avoiding.as_deref().map_or_else(
            || Ok((Row::none(), Row::none())),
            |avoided| Ok(self.flipped().set(avoided)?.into_nodes(&self.graph)),
        )
    }

    /// Returns what a reach or a dependents follows on the graph read at a
    /// positive place: the edges up to its own point, or the signs' where
    /// it is given none, of the mechanisms that the signs name; and the
    /// edges into external packages, as an edge by an import statement is
    /// (3.7 and 3.17 of `docs/spec/selector.md`).
    fn routed(self, routes: &Routes) -> Ways<'bytes, R> {
        let around = self.signs.followed;
        let point = routes.when.unwrap_or(around.point());
        let labels: Vec<&str> = around.labels().collect();
        let outward = labels.is_empty() || labels.contains(&IMPORT_STATEMENT);
        let followed = Followed::naming(point, &labels);
        Ways {
            view: self.graph.view(self.signs.positive, &followed),
            outward: outward.then_some(point),
        }
    }

    /// Returns what an imports or an importers follows on the graph read at
    /// a positive place: the edges by an import statement up to `own`, or
    /// the signs' point where it is none, and the edges into external
    /// packages up to the same point (3.11 and 3.20 of
    /// `docs/spec/selector.md`).
    fn naming(self, own: Option<Point>) -> Ways<'bytes, R> {
        let point = own.unwrap_or(self.signs.followed.point());
        let followed = Followed::naming(point, &[IMPORT_STATEMENT]);
        Ways {
            view: self.graph.view(self.signs.positive, &followed),
            outward: Some(point),
        }
    }
}
