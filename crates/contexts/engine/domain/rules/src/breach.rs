// SPDX-License-Identifier: MIT OR Apache-2.0
//! A breach: its identity, its proof and its certainty (sections 2 and 3 of `docs/spec/rules.md`).

use graph::{Certainty, Edge, Role, Witness};

/// A member of a subject, by its file's path or its unit's name (1.4).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Member {
    /// A member at the grain of files, by its file's path.
    File(String),
    /// A member at the grain of units, by its unit's name.
    Unit(String),
}

impl Member {
    /// Returns the member's name: its file's path or its unit's name.
    #[must_use]
    pub fn name(&self) -> &str {
        match self {
            Self::File(name) | Self::Unit(name) => name,
        }
    }
}

/// What names a breach, one form each (2.1): text alone, no id of a graph,
/// so that the breaches of two graphs compare by it. It holds no proof, no
/// number and no certainty (2.3).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Identity {
    /// A forbid's breach: the member, and the file of the second set that
    /// it reaches, or names.
    Forbid {
        /// The rule's id.
        rule: String,
        /// The member.
        member: Member,
        /// The path of the file that it reaches or names.
        reached: String,
    },
    /// An acyclic rule's breach: two members, each reaching the other.
    Acyclic {
        /// The rule's id.
        rule: String,
        /// The member whose name comes first by code point.
        first: Member,
        /// The other member.
        second: Member,
    },
}

impl Identity {
    /// Returns the id of the rule that the breach breaks.
    #[must_use]
    pub fn rule(&self) -> &str {
        match self {
            Self::Forbid { rule, .. } | Self::Acyclic { rule, .. } => rule,
        }
    }

    /// Returns what names the breach within its rule, in the order of 2.1's
    /// table: a forbid's member and the file that it reaches; an acyclic
    /// rule's two members, the first first. With the rule's id, it is the
    /// breach's identity.
    #[must_use]
    pub fn fingerprint(&self) -> [&str; 2] {
        match self {
            Self::Forbid {
                member, reached, ..
            } => [member.name(), reached],
            Self::Acyclic { first, second, .. } => [first.name(), second.name()],
        }
    }
}

/// What proves a breach, one form each (3.1), read on the graph of the
/// reading that found it (3.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Proof<R: Role> {
    /// A forbid's: the chain from the member's files to the file.
    Chain(Witness<R>),
    /// A forbid's with `direct = true`: the edge by which a file of the
    /// member names the file, of the member's files that name it the one
    /// whose path comes first, and of its edges to the file the one that
    /// comes first (3.11 of `docs/spec/graph.md`).
    Hop(Edge<R>),
    /// An acyclic rule's: the chain from the first member's files to the
    /// second's, and the chain back.
    Cycle {
        /// The chain from the first member to the second.
        there: Witness<R>,
        /// The chain from the second member back to the first.
        back: Witness<R>,
    },
}

/// A breach: its identity, its proof, and whether it is certain or possible
/// (5.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Breach<R: Role> {
    /// What names the breach.
    pub identity: Identity,
    /// What proves it, on the reading that found it.
    pub proof: Proof<R>,
    /// Certain where the lenient reading finds it; possible where the
    /// strict reading alone does.
    pub certainty: Certainty,
}
