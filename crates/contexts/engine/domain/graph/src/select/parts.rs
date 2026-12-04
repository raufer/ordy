// SPDX-License-Identifier: MIT OR Apache-2.0
//! The parts of a selector, each with the sign of its place, read from the selector alone: the atoms that it names, the member in hand and its walks (4.4 and 1.23 of `docs/spec/rules.md`).

use super::selector::{Call, Node, Operator, Selector};
use crate::kind::Kind;

/// A part of a selector: an atom, the member in hand, or a walk of the
/// graph's edges.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part<'s> {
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

/// The sign of a part's place, against the selector's own (4.4 of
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

impl Part<'_> {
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
    /// Returns each part of the selector, at any depth and in the order
    /// written, with the [`Sign`] of its place. A walk stands at the place
    /// of its call, and the parts of its set at the same place; those of
    /// the set that it avoids at the other sign.
    #[must_use]
    pub fn parts(&self) -> Vec<(Part<'_>, Sign)> {
        let mut parts = Vec::new();
        gather(self.node(), Sign::Same, &mut parts);
        parts
    }

    /// Returns whether the selector holds `self` or `siblings(self)`, and so
    /// names a set only with a member in hand (4.3 of
    /// `docs/spec/selector.md`).
    #[must_use]
    pub fn names_a_member(&self) -> bool {
        self.parts()
            .iter()
            .any(|(part, _)| matches!(part, Part::Member | Part::Siblings))
    }
}

/// Adds the parts of `node` to `parts`, `sign` the sign of its place.
fn gather<'s>(node: &'s Node, sign: Sign, parts: &mut Vec<(Part<'s>, Sign)>) {
    match node {
        Node::Path(path) => parts.push((Part::Path(path), sign)),
        Node::Unit(name) => parts.push((Part::Unit(name), sign)),
        Node::External(name) => parts.push((Part::External(name), sign)),
        Node::Kind(kind) => parts.push((Part::Kind(*kind), sign)),
        Node::Member => parts.push((Part::Member, sign)),
        Node::Siblings => parts.push((Part::Siblings, sign)),
        Node::Operation(operator, first, rest) => {
            gather(first, sign, parts);
            let rest_sign = match operator {
                Operator::Union | Operator::Intersect => sign,
                Operator::Except => sign.flipped(),
            };
            for part in rest {
                gather(part, rest_sign, parts);
            }
        }
        Node::Call(call, set) => match call {
            Call::Reach(routes) | Call::Dependents(routes) => {
                parts.push((Part::Walk, sign));
                gather(set, sign, parts);
                if let Some(avoided) = &routes.avoiding {
                    gather(avoided, sign.flipped(), parts);
                }
            }
            Call::Imports(_) | Call::Importers(_) => {
                parts.push((Part::Walk, sign));
                gather(set, sign, parts);
            }
            Call::Units | Call::Files => gather(set, sign, parts),
        },
    }
}
