// SPDX-License-Identifier: MIT OR Apache-2.0
//! The explanations of a comparison: which place each names, which of them covered an extra, and which named a place that no explanation covers.

use super::outcome::Difference;
use crate::explained::Explanation;

/// A place of the comparison: a commit, a rule's id, a fingerprint or none for the rule as a whole, and whether the oracle says at that commit that the rule is acyclic.
#[derive(Clone, Copy)]
pub(super) struct Place<'a> {
    /// The commit.
    pub(super) commit: &'a str,
    /// The rule's id.
    pub(super) rule: &'a str,
    /// The breach's fingerprint, or none for the rule as a whole; an acyclic rule's pair in order.
    pub(super) fingerprint: Option<&'a Vec<String>>,
    /// Whether the oracle says at the commit that the rule is acyclic, so that an explanation's pair is read in order there.
    pub(super) acyclic: bool,
}

/// The explanations, with which of them the comparison has used, and which have named a place that no explanation covers.
pub(super) struct Explanations<'a> {
    /// Each explanation, in the order given.
    given: &'a [Explanation],
    /// Whether each has covered something.
    used: Vec<bool>,
    /// Whether each has named a place that no explanation covers.
    overreached: Vec<bool>,
}

impl<'a> Explanations<'a> {
    /// Returns the explanations of `given`, none of them used.
    pub(super) fn of(given: &'a [Explanation]) -> Self {
        Self {
            given,
            used: vec![false; given.len()],
            overreached: vec![false; given.len()],
        }
    }

    /// Returns whether `given` names `place`, at its commit for `at` given and at every commit for none; its pair is read in order where the oracle says the rule is acyclic at that commit, and as given elsewhere.
    fn names(given: &Explanation, place: Place<'_>, at: Option<&str>) -> bool {
        let pair = given.fingerprint.as_ref().map(|names| {
            let mut names = names.clone();
            if place.acyclic {
                names.sort();
            }
            names
        });
        given.rule == place.rule
            && pair.as_ref() == place.fingerprint
            && given.commit.as_deref() == at
            && at.is_none_or(|at| at == place.commit)
    }

    /// Returns the reason of the explanation that covers `place`, and marks it used: one of that commit before one of every commit.
    pub(super) fn cover(&mut self, place: Place<'_>) -> Option<String> {
        let found = self
            .given
            .iter()
            .position(|given| Self::names(given, place, Some(place.commit)))
            .or_else(|| {
                self.given
                    .iter()
                    .position(|given| Self::names(given, place, None))
            })?;
        if let Some(used) = self.used.get_mut(found) {
            *used = true;
        }
        self.given.get(found).map(|given| given.reason.clone())
    }

    /// Marks each explanation that names `place`, where no explanation covers anything.
    pub(super) fn refuse(&mut self, place: Place<'_>) {
        for (given, overreached) in self.given.iter().zip(&mut self.overreached) {
            if Self::names(given, place, Some(place.commit)) || Self::names(given, place, None) {
                *overreached = true;
            }
        }
    }

    /// Returns the difference that each explanation is: one that named a place that no explanation covers, and one that covered nothing.
    pub(super) fn differences(&self) -> Vec<Difference> {
        self.given
            .iter()
            .zip(self.used.iter().zip(&self.overreached))
            .filter_map(|(given, (used, overreached))| {
                if *overreached {
                    Some(Difference::Overreach(given.clone()))
                } else if *used {
                    None
                } else {
                    Some(Difference::Unused(given.clone()))
                }
            })
            .collect()
    }
}
