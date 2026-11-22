// SPDX-License-Identifier: MIT OR Apache-2.0
//! A head's breaches against a base's, under the head's rule: new or owed (section 7 of `docs/spec/rules.md`).

use crate::graph::{Certainty, Graph};
use crate::selector::Unbound;

use super::breach::{Breach, Identity, Proof};
use super::rule::{Rule, Side};
use super::verdict::{Judgment, judge};

/// The state of a head's breach (7.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// The base has no breach of its identity, or its count has risen.
    New,
    /// The base has a breach of its identity.
    Owed,
}

/// Returns each breach of `rule` on `head`, in the order of the head's
/// judgment, with its state against `base` (7.1 to 7.4).
///
/// # Errors
///
/// Returns [`Unbound`] where the rule holds `self` or `siblings(self)` where
/// no member is in hand.
pub fn compare(rule: &Rule, base: &Graph, head: &Graph) -> Result<Vec<(Breach, State)>, Unbound> {
    let base = judge(rule, base)?;
    Ok(judge(rule, head)?
        .breaches
        .into_iter()
        .map(|breach| {
            let state = state(&breach, &base);
            (breach, state)
        })
        .collect())
}

/// Returns the state of `breach`, a head's, against `base`'s judgment: a
/// certain breach against the base's certain breaches, a possible one
/// against all of them, and an upper side's count against the base's.
#[must_use]
pub fn state(breach: &Breach, base: &Judgment) -> State {
    let owed = base.breaches.iter().find(|before| {
        before.identity == breach.identity
            && (breach.certainty == Certainty::Possible || before.certainty == Certainty::Certain)
    });
    let Some(before) = owed else {
        return State::New;
    };
    let risen = matches!(
        breach.identity,
        Identity::Bound {
            side: Side::Upper,
            ..
        }
    ) && matches!((&breach.proof, &before.proof), (Proof::Over { count: now, .. }, Proof::Over { count: then, .. }) if now > then);
    if risen { State::New } else { State::Owed }
}
