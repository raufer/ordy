// SPDX-License-Identifier: MIT OR Apache-2.0
//! A rule's three verdicts, and its judgment from the breaches that its two readings find (section 5 of `docs/spec/rules.md`).

use std::collections::BTreeMap;

use graph::{Certainty, Role};

use crate::breach::{Breach, Identity, Proof};

/// A rule's three verdicts (5.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Verdict {
    /// The strict reading finds no breach.
    Kept,
    /// The strict reading finds a breach, and the lenient reading none.
    PossiblyBroken,
    /// The lenient reading finds a breach.
    Broken,
}

/// What judging a rule on a graph gives: its verdict, and its breaches in
/// the order of their identities (5.6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Judgment<R: Role> {
    /// The rule's verdict.
    pub verdict: Verdict,
    /// Every breach of the strict reading, each once, certain where the
    /// lenient reading finds it too.
    pub breaches: Vec<Breach<R>>,
}

/// What one reading finds of a rule: each breach by its identity, with its
/// proof on that reading.
pub(crate) type Found<R> = BTreeMap<Identity, Proof<R>>;

/// Returns the judgment of the breaches that the strict and the lenient
/// reading found: a breach of the lenient reading is certain, with its
/// proof; one of the strict reading alone is possible, with the strict
/// reading's proof (3.2, 5.2, 5.3).
pub(crate) fn judgment<R: Role>(strict: Found<R>, lenient: Found<R>) -> Judgment<R> {
    let verdict = if !lenient.is_empty() {
        Verdict::Broken
    } else if !strict.is_empty() {
        Verdict::PossiblyBroken
    } else {
        Verdict::Kept
    };
    let mut breaches: BTreeMap<Identity, Breach<R>> = strict
        .into_iter()
        .map(|(identity, proof)| {
            let breach = Breach {
                identity: identity.clone(),
                proof,
                certainty: Certainty::Possible,
            };
            (identity, breach)
        })
        .collect();
    for (identity, proof) in lenient {
        let breach = Breach {
            identity: identity.clone(),
            proof,
            certainty: Certainty::Certain,
        };
        breaches.insert(identity, breach);
    }
    Judgment {
        verdict,
        breaches: breaches.into_values().collect(),
    }
}
