// SPDX-License-Identifier: MIT OR Apache-2.0
//! A rule: its id, its form, its subject and its grain, the edges that it follows, and its universe (section 1 of `docs/spec/rules.md`).

use graph::{Followed, Position, Selector};

/// A rule: an id, a form, the edges that it follows, and the files that it
/// judges (1.1, 1.2, 1.9, 1.10).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rule {
    /// The rule's id: short, scoped to the unit that declares it, and never
    /// a file's path (1.1).
    pub id: String,
    /// What the rule says.
    pub form: Form,
    /// The edges that the rule follows: up to its point, and of the
    /// mechanisms that it names, or of every one where it names none (1.9).
    pub followed: Followed,
    /// The files that the rule judges (1.10, 1.11, 1.18).
    pub universe: Universe,
}

/// What a forbid says that no member does (1.5, 1.13).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Forbids {
    /// Reach a file of the second set, by a route: what a member loads.
    Reaching,
    /// Name a file of the second set, by one edge of an import statement: a
    /// forbid with `direct = true`.
    Naming,
}

/// The forms of a rule that this crate judges: a forbid and an acyclic
/// rule (1.2, 1.5, 1.6). A bound is the third form of the page.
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
        /// The set to avoid, where the forbid has one: a member breaches only
        /// by a route no step of which is in it (1.32).
        avoiding: Option<Selector>,
    },
    /// No two members of `subject` reach each other (1.6).
    Acyclic {
        /// The members.
        subject: Subject,
    },
}

impl Form {
    /// Returns the rule's subject.
    #[must_use]
    pub const fn subject(&self) -> &Subject {
        match self {
            Self::Forbid { subject, .. } | Self::Acyclic { subject } => subject,
        }
    }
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

/// A rule's universe: the files that it judges (1.10, 1.11, 1.18).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Universe {
    /// The source files alone: what a rule judges where it says nothing of
    /// tests.
    Sources,
    /// The files of both kinds: what a rule judges where it says that it
    /// judges the tests too.
    WithTests,
    /// The files that a selector names, of either kind: what a rule judges
    /// where it names its universe.
    Named(Named),
}

/// The selector that names a universe: one that follows no edge, names no
/// member and no external package, so that the universe is one set on both
/// readings and on every graph of the same files, kinds and units (1.19).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Named(Selector);

impl Named {
    /// Returns `selector` as one that names a universe, or `None` where it
    /// holds a reach, a dependents, an imports or an importers, which follow
    /// edges, an external package, which is no file, or `self` or
    /// `siblings(self)`, which name a member.
    #[must_use]
    pub fn of(selector: Selector) -> Option<Self> {
        let plain = selector
            .positions()
            .iter()
            .all(|(position, _)| match position {
                Position::Path(_) | Position::Unit(_) | Position::Kind(_) => true,
                Position::External(_) | Position::Member | Position::Siblings | Position::Walk => {
                    false
                }
            });
        plain.then_some(Self(selector))
    }

    /// Returns the selector.
    #[must_use]
    pub const fn selector(&self) -> &Selector {
        &self.0
    }
}
