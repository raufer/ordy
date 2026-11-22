// SPDX-License-Identifier: MIT OR Apache-2.0
//! a head's breaches are compared with its base's by identity, under the head's rule (section 7 of `docs/spec/rules.md`).

use crate::graph::Certainty;
use crate::rules::{Breach, Identity, Judgment, Proof, Side, State};

use super::harness::Case;
use super::held::{law, refused};
use super::implementation::Implementation;
use super::random::Random;
use super::strategy::{self, Mix};

/// Holds, on one case, section 7 of the rules page: a rule of [`strategy::rule`], a base of
/// [`strategy::graph`] with certain and possible edges, and a head that
/// [`strategy::changed`] makes from it. The comparison gives the head's
/// breaches, in the order of the head's judgment (7.1), each with the state
/// that the two judgments give it when recomputed in full: new where no
/// breach of the base of the same reading has its identity, or where an
/// upper side's count has risen above the base's, and owed otherwise (7.2,
/// 7.3); and a head compared with itself owes every breach (7.4). A case
/// meets the law's premise where the head has a breach.
///
/// # Errors
///
/// Returns the statement that the case broke, with the case.
pub fn a_head_is_compared_with_its_base_by_identity(
    implementation: &dyn Implementation,
    random: &mut Random,
) -> Result<Case, String> {
    let base = strategy::graph(random, Mix::Mixed);
    let head = strategy::changed(random, &base);
    let rule = strategy::rule(random, &base);
    let compared = implementation
        .compare(&rule, &base, &head)
        .map_err(|_| refused(&rule))?;
    let judged = |graph| {
        implementation
            .judge(graph, &rule)
            .map_err(|_| refused(&rule))
    };
    let (on_base, on_head) = (judged(&base)?, judged(&head)?);
    let case = (&rule, &base, &head, &compared);
    let breaches: Vec<&Breach> = compared.iter().map(|(breach, _)| breach).collect();
    law(
        breaches == on_head.breaches.iter().collect::<Vec<_>>(),
        "rules 7.1",
        &case,
    )?;
    for (breach, state) in &compared {
        law(
            *state == recomputed(breach, &on_base),
            "rules 7.2 and 7.3",
            &(&case, breach, state),
        )?;
    }
    let with_itself = implementation
        .compare(&rule, &head, &head)
        .map_err(|_| refused(&rule))?;
    law(
        with_itself.iter().all(|(_, state)| *state == State::Owed),
        "rules 7.4",
        &(&case, &with_itself),
    )?;
    Ok(if compared.is_empty() {
        Case::Vacuous
    } else {
        Case::Held
    })
}

/// Returns the state of `breach`, a head's, recomputed from the base's whole
/// judgment: owed where a breach of the base has its identity, certain where
/// the head's is certain, and an upper side's count has not risen; new
/// otherwise.
fn recomputed(breach: &Breach, base: &Judgment) -> State {
    let matching = base
        .breaches
        .iter()
        .filter(|before| before.identity == breach.identity)
        .find(|before| {
            breach.certainty == Certainty::Possible || before.certainty == Certainty::Certain
        });
    let Some(before) = matching else {
        return State::New;
    };
    let upper = matches!(
        breach.identity,
        Identity::Bound {
            side: Side::Upper,
            ..
        }
    );
    let risen = matches!((&breach.proof, &before.proof), (Proof::Over { count: now, .. }, Proof::Over { count: then, .. }) if now > then);
    if upper && risen {
        State::New
    } else {
        State::Owed
    }
}
