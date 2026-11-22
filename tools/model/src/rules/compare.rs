// SPDX-License-Identifier: MIT OR Apache-2.0
//! A head's breaches against a base's, under the head's rule: new or owed (section 7 of `docs/spec/rules.md`).

use std::collections::BTreeMap;

use crate::graph::{Certainty, Graph};
use crate::selector::Unbound;

use super::breach::{Breach, Identity, Proof};
use super::read::read;
use super::rule::{Rule, Side};
use super::verdict::{judge, lenient, strict};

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
    let possible = base.view(Certainty::Possible);
    let certain = base.view(Certainty::Certain);
    let on_strict = read(rule, base, strict(&possible, &certain))?;
    let on_lenient = read(rule, base, lenient(&possible, &certain))?;
    Ok(judge(rule, head)?
        .breaches
        .into_iter()
        .map(|breach| {
            let state = state(&breach, &on_strict, &on_lenient);
            (breach, state)
        })
        .collect())
}

/// Returns the state of `breach`, a head's, against the breaches that the
/// base's strict and lenient readings find: a certain breach against the
/// lenient reading's, a possible one against the strict reading's, and an
/// upper side's count against the base's count on that same reading (7.2,
/// 7.3).
#[must_use]
pub fn state(
    breach: &Breach,
    on_strict: &BTreeMap<Identity, Proof>,
    on_lenient: &BTreeMap<Identity, Proof>,
) -> State {
    let same_reading = match breach.certainty {
        Certainty::Certain => on_lenient,
        Certainty::Possible => on_strict,
    };
    let Some(before) = same_reading.get(&breach.identity) else {
        return State::New;
    };
    let upper = matches!(
        breach.identity,
        Identity::Bound {
            side: Side::Upper,
            ..
        }
    );
    let risen = matches!((&breach.proof, before), (Proof::Over { count: now, .. }, Proof::Over { count: then, .. }) if now > then);
    #[cfg(test)]
    let risen = risen && !super::fault::carries(super::fault::Fault::OwesARisenCount);
    if upper && risen {
        State::New
    } else {
        State::Owed
    }
}
