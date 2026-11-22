// SPDX-License-Identifier: MIT OR Apache-2.0
//! The two readings of a graph, and a rule's three verdicts (section 5 of `docs/spec/rules.md`).

use std::collections::BTreeMap;

use crate::graph::{Certainty, Edges, Graph};
use crate::selector::{Reading, Unbound};

use super::breach::{Breach, Identity, Proof};
use super::read::read;
use super::rule::Rule;

/// A rule's three verdicts (5.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// The strict reading finds no breach.
    Kept,
    /// The strict reading finds a breach, and the lenient reading none.
    PossiblyBroken,
    /// The lenient reading finds a breach.
    Broken,
}

/// What judging a rule on a graph gives: its verdict, and its breaches in
/// the order of their identities.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Judgment {
    /// The rule's verdict.
    pub verdict: Verdict,
    /// Every breach of the strict reading, certain where the lenient reading
    /// finds it too.
    pub breaches: Vec<Breach>,
}

/// Returns the strict reading of `possible` and `certain`: the possible
/// graph at every positive position, the certain graph at every negative
/// one (5.1).
#[must_use]
pub const fn strict<'g>(possible: &'g Edges, certain: &'g Edges) -> Reading<'g> {
    Reading {
        positive: possible,
        negative: certain,
    }
}

/// Returns the lenient reading of `possible` and `certain`: the certain
/// graph at every positive position, the possible graph at every negative
/// one (5.1).
#[must_use]
pub const fn lenient<'g>(possible: &'g Edges, certain: &'g Edges) -> Reading<'g> {
    strict(possible, certain).flipped()
}

/// Returns the judgment of `rule` on `graph`: its breaches on the two
/// readings, and its verdict (5.2, 5.3).
///
/// # Errors
///
/// Returns [`Unbound`] where the rule holds `self` or `siblings(self)` where
/// no member is in hand.
pub fn judge(rule: &Rule, graph: &Graph) -> Result<Judgment, Unbound> {
    let possible = graph.view(Certainty::Possible);
    let certain = graph.view(Certainty::Certain);
    let found_strict = read(rule, graph, strict(&possible, &certain))?;
    let found_lenient = read(rule, graph, lenient(&possible, &certain))?;
    Ok(judgment(found_strict, &found_lenient))
}

/// Returns the judgment of the breaches that the strict and the lenient
/// reading found: a breach of the lenient reading is certain, with its
/// proof; one of the strict reading alone is possible, with the strict
/// reading's proof.
#[must_use]
pub fn judgment(
    found_strict: BTreeMap<Identity, Proof>,
    found_lenient: &BTreeMap<Identity, Proof>,
) -> Judgment {
    let verdict = if !found_lenient.is_empty() {
        Verdict::Broken
    } else if !found_strict.is_empty() {
        Verdict::PossiblyBroken
    } else {
        Verdict::Kept
    };
    let mut breaches: BTreeMap<Identity, Breach> = found_strict
        .into_iter()
        .map(|(identity, proof)| {
            (
                identity.clone(),
                Breach {
                    identity,
                    proof,
                    certainty: Certainty::Possible,
                },
            )
        })
        .collect();
    for (identity, proof) in found_lenient {
        #[cfg(test)]
        let proof =
            &super::fault::proved(proof, breaches.get(identity).map(|strict| &strict.proof));
        let breach = Breach {
            identity: identity.clone(),
            proof: proof.clone(),
            certainty: Certainty::Certain,
        };
        breaches.insert(identity.clone(), breach);
    }
    #[cfg(test)]
    let breaches = {
        let mut listed: Vec<Breach> = breaches.into_values().collect();
        super::fault::listed(verdict, &mut listed);
        listed
    };
    #[cfg(not(test))]
    let breaches: Vec<Breach> = breaches.into_values().collect();
    Judgment { verdict, breaches }
}
