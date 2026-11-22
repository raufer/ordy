// SPDX-License-Identifier: MIT OR Apache-2.0
//! A selector: its atoms, its operators and the two names of a member in hand (1.2 to 1.4 of `docs/spec/selector.md`).

use crate::graph::File;

/// A selector: an atom, an operator over selectors, or a name of the member
/// in hand. Nothing else builds one (1.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Selector {
    /// The files at these paths, and none where the graph has no file (1.2).
    Paths(Vec<File>),
    /// The files of the unit of this name, and none where no unit has it (1.3).
    Unit(String),
    /// The union of two sets (2.1).
    Union(Box<Self>, Box<Self>),
    /// The intersection of two sets (2.2).
    Intersection(Box<Self>, Box<Self>),
    /// The difference of two sets: the files of the first not in the second (2.3).
    Difference(Box<Self>, Box<Self>),
    /// The reach of a set (3.1).
    Reach(Box<Self>),
    /// The dependents of a set (3.1).
    Dependents(Box<Self>),
    /// `self`: the files of the member in hand (4.1).
    Member,
    /// `siblings(self)`: the files of every other member of the subject (4.2).
    Siblings,
}

impl Selector {
    /// Returns the selector of the files at `paths`.
    #[must_use]
    pub fn paths(paths: &[&str]) -> Self {
        Self::Paths(paths.iter().map(|&path| path.to_owned()).collect())
    }

    /// Returns the selector of the unit `name`.
    #[must_use]
    pub fn unit(name: &str) -> Self {
        Self::Unit(name.to_owned())
    }

    /// Returns the union of `first` and `second`.
    #[must_use]
    pub fn union(first: Self, second: Self) -> Self {
        Self::Union(Box::new(first), Box::new(second))
    }

    /// Returns the intersection of `first` and `second`.
    #[must_use]
    pub fn intersection(first: Self, second: Self) -> Self {
        Self::Intersection(Box::new(first), Box::new(second))
    }

    /// Returns the difference of `first` and `second`.
    #[must_use]
    pub fn difference(first: Self, second: Self) -> Self {
        Self::Difference(Box::new(first), Box::new(second))
    }

    /// Returns the reach of `set`.
    #[must_use]
    pub fn reach(set: Self) -> Self {
        Self::Reach(Box::new(set))
    }

    /// Returns the dependents of `set`.
    #[must_use]
    pub fn dependents(set: Self) -> Self {
        Self::Dependents(Box::new(set))
    }

    /// Returns whether the selector holds `self` or `siblings(self)`.
    #[must_use]
    pub fn names_a_member(&self) -> bool {
        match self {
            Self::Paths(_) | Self::Unit(_) => false,
            Self::Member | Self::Siblings => true,
            Self::Union(first, second)
            | Self::Intersection(first, second)
            | Self::Difference(first, second) => first.names_a_member() || second.names_a_member(),
            Self::Reach(set) | Self::Dependents(set) => set.names_a_member(),
        }
    }
}
