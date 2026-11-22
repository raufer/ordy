// SPDX-License-Identifier: MIT OR Apache-2.0
//! A rule: its id, its form, its subject and its grain, a bound's two sides as two rules, the edges that a rule follows, and the files that it judges (section 1 of `docs/spec/rules.md`).

use crate::graph::{Followed, Graph};
use crate::selector::Selector;

/// A rule: an id, a form, the edges that it follows, and the files that it
/// judges (1.1, 1.2, 1.9, 1.10).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rule {
    /// The rule's id; for a side of a bound, the bound's id, which the side
    /// completes (1.8).
    pub id: String,
    /// What the rule says.
    pub form: Form,
    /// The edges that the rule follows: up to its point, which its key
    /// `when` names, and of the mechanisms it names (1.9).
    pub followed: Followed,
    /// The files that the rule judges (1.10, 1.11).
    pub universe: Universe,
}

/// A rule's universe: the files that it judges, by their kind (1.10, 1.11).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Universe {
    /// The source files alone: what a rule judges where it says nothing of
    /// tests.
    #[default]
    Sources,
    /// The files of both kinds: what a rule judges where it says that it
    /// judges the tests too.
    WithTests,
}

impl Universe {
    /// Returns the graph that a rule of this universe is judged on: the
    /// graph of its source files alone, or the graph itself (1.10).
    #[must_use]
    pub fn of(self, graph: &Graph) -> Graph {
        #[cfg(test)]
        if super::fault::carries(super::fault::Fault::JudgesTestsByDefault) {
            return graph.clone();
        }
        match self {
            Self::Sources => graph.sources(),
            Self::WithTests => graph.clone(),
        }
    }
}

/// What a forbid says that no member does (1.5, 1.13).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Forbids {
    /// Reach a file of the second set, by a route.
    Reaching,
    /// Name a file of the second set, by one hop: a forbid with
    /// `direct = true`.
    Naming,
}

/// The three forms of a rule (1.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Form {
    /// No member of `subject` reaches a file of `to` (1.5), or, with
    /// `direct = true`, names one (1.13).
    Forbid {
        /// The members.
        subject: Subject,
        /// The second set, which may hold `self` and `siblings(self)`.
        to: Selector,
        /// Whether the forbid judges what its members reach or what they
        /// name.
        forbids: Forbids,
    },
    /// No two members of `subject` reach each other (1.6).
    Acyclic {
        /// The members.
        subject: Subject,
    },
    /// The count holds at most, or at least, `limit` files: for each member
    /// of `subject`, or once where there is none (1.7).
    Bound {
        /// The members, if the bound has any.
        subject: Option<Subject>,
        /// The set counted, which may hold `self` and `siblings(self)` where
        /// the bound has a subject.
        count: Selector,
        /// Which side of the limit the count must stay on.
        side: Side,
        /// The limit, a whole number of files.
        limit: usize,
    },
}

/// A rule's subject: a set, and the grain of its members (1.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Subject {
    /// The set.
    pub set: Selector,
    /// The grain of the members.
    pub grain: Grain,
}

/// The grain of a subject's members (1.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Grain {
    /// Each file of the set is a member, which holds itself.
    Files,
    /// Each unit that holds a file of the set is a member, which holds the
    /// files of the set that are in it.
    Units,
}

/// A side of a bound (1.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Side {
    /// The count holds at most as many files as the limit.
    Upper,
    /// The count holds at least as many files as the limit.
    Lower,
}

impl Rule {
    /// Returns the rules of a bound declared with an upper limit, a lower
    /// limit or both, following the edges that `followed` follows and
    /// judging the source files alone: one rule for each side given, the
    /// lower first (1.8).
    #[must_use]
    pub fn bound(
        id: &str,
        subject: Option<&Subject>,
        count: &Selector,
        at_least: Option<usize>,
        at_most: Option<usize>,
        followed: &Followed,
    ) -> Vec<Self> {
        [(Side::Lower, at_least), (Side::Upper, at_most)]
            .into_iter()
            .filter_map(|(side, limit)| {
                Some(Self {
                    id: id.to_owned(),
                    form: Form::Bound {
                        subject: subject.cloned(),
                        count: count.clone(),
                        side,
                        limit: limit?,
                    },
                    followed: followed.clone(),
                    universe: Universe::Sources,
                })
            })
            .collect()
    }
}
