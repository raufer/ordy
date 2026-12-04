// SPDX-License-Identifier: MIT OR Apache-2.0
//! The positions of a selector, each with the sign of its place, read from the selector alone: the atoms that it names, the member in hand and its walks (4.4 and 1.23 of `docs/spec/rules.md`).

use super::selector::{Call, Node, Operator, Selector};
use crate::kind::Kind;

/// A position of a selector: an atom, the member in hand, or a walk of the
/// graph's edges.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Position<'s> {
    /// A path or a glob, from the codebase's top.
    Path(&'s str),
    /// A unit, by its name or by a glob.
    Unit(&'s str),
    /// An external package, by its dotted name.
    External(&'s str),
    /// A kind.
    Kind(Kind),
    /// `self`.
    Member,
    /// `siblings(self)`.
    Siblings,
    /// A reach, a dependents, an imports or an importers: a call that
    /// reads the graph's edges.
    Walk,
}

/// The sign of a position's place, against the selector's own (4.4 of
/// `docs/spec/rules.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    /// The selector's own: outside any second part of a difference and
    /// any set to avoid, or inside an even number of them.
    Same,
    /// The other: inside an odd number of them.
    Other,
}

impl Sign {
    /// Returns the other sign.
    #[must_use]
    pub const fn flipped(self) -> Self {
        match self {
            Self::Same => Self::Other,
            Self::Other => Self::Same,
        }
    }
}

impl Position<'_> {
    /// Returns the selector of this atom alone, so that the files that it
    /// names may be asked of a graph; none for the member in hand and for a
    /// walk, which are no atom.
    #[must_use]
    pub fn selector(&self) -> Option<Selector> {
        let node = match *self {
            Self::Path(path) => Node::Path(path.to_owned()),
            Self::Unit(name) => Node::Unit(name.to_owned()),
            Self::External(name) => Node::External(name.to_owned()),
            Self::Kind(kind) => Node::Kind(kind),
            Self::Member | Self::Siblings | Self::Walk => return None,
        };
        Some(Selector::of_node(node))
    }
}

impl Selector {
    /// Returns each position of the selector, at any depth and in the order
    /// written, with the [`Sign`] of its place. A walk stands at the place
    /// of its call, and the positions of its set at the same place; those of
    /// the set that it avoids at the other sign.
    #[must_use]
    pub fn positions(&self) -> Vec<(Position<'_>, Sign)> {
        let mut positions = Vec::new();
        gather(self.node(), Sign::Same, &mut positions);
        positions
    }

    /// Returns whether the selector holds `self` or `siblings(self)`, and so
    /// names a set only with a member in hand (4.3 of
    /// `docs/spec/selector.md`).
    #[must_use]
    pub fn names_a_member(&self) -> bool {
        self.positions()
            .iter()
            .any(|(position, _)| matches!(position, Position::Member | Position::Siblings))
    }
}

/// Adds the positions of `node` to `positions`, `sign` the sign of its place.
fn gather<'s>(node: &'s Node, sign: Sign, positions: &mut Vec<(Position<'s>, Sign)>) {
    match node {
        Node::Path(path) => positions.push((Position::Path(path), sign)),
        Node::Unit(name) => positions.push((Position::Unit(name), sign)),
        Node::External(name) => positions.push((Position::External(name), sign)),
        Node::Kind(kind) => positions.push((Position::Kind(*kind), sign)),
        Node::Member => positions.push((Position::Member, sign)),
        Node::Siblings => positions.push((Position::Siblings, sign)),
        Node::Operation(operator, first, rest) => {
            gather(first, sign, positions);
            let rest_sign = match operator {
                Operator::Union | Operator::Intersect => sign,
                Operator::Except => sign.flipped(),
            };
            for one in rest {
                gather(one, rest_sign, positions);
            }
        }
        Node::Call(call, set) => match call {
            Call::Reach(routes) | Call::Dependents(routes) => {
                positions.push((Position::Walk, sign));
                gather(set, sign, positions);
                if let Some(avoided) = &routes.avoiding {
                    gather(avoided, sign.flipped(), positions);
                }
            }
            Call::Imports(_) | Call::Importers(_) => {
                positions.push((Position::Walk, sign));
                gather(set, sign, positions);
            }
            Call::Units | Call::Files => gather(set, sign, positions),
        },
    }
}
