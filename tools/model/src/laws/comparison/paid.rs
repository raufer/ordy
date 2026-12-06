// SPDX-License-Identifier: MIT OR Apache-2.0
//! A head pays each breach of its base that it no longer owes, and each new breach has the hops that the head adds as its cause, the certain breaches balancing (7.6 to 7.10 of `docs/spec/rules.md`).

use crate::graph::{Certainty, Graph};
use crate::rules::{self, Breach, Compared, Form, State};

use crate::laws::harness::Case;
use crate::laws::held::{law, met, refused};
use crate::laws::implementation::{Implementation, Model};
use crate::laws::random::Random;
use crate::laws::strategy::{self, Mix};

/// Returns a base and a head drawn from `drawn`, one of two ways as
/// likely: the head changed from it as a change makes one, by
/// [`strategy::changed`], with each file left out once in four by
/// [`strategy::lacking`]; or a head drawn apart by [`strategy::graph`], of
/// its own edges, units, kinds and packages over files of the same names.
/// Once in three, one of the two, as likely, gains a namespace package of
/// each package's name by [`strategy::renamed`].
fn drawn(random: &mut Random, drawn: Graph) -> (Graph, Graph) {
    let other = if random.one_in(2) {
        let changed = strategy::changed(random, &drawn);
        strategy::lacking(random, &changed)
    } else {
        strategy::graph(random, Mix::Mixed)
    };
    match (random.one_in(3), random.one_in(2)) {
        (true, true) => {
            let renamed = strategy::renamed(random, &other);
            (drawn, renamed)
        }
        (true, false) => (strategy::renamed(random, &drawn), other),
        (false, _) => (drawn, other),
    }
}

/// Returns how many of `breaches` are certain.
fn certain<'b>(breaches: impl Iterator<Item = &'b Breach>) -> usize {
    breaches
        .filter(|breach| breach.certainty == Certainty::Certain)
        .count()
}

/// Holds, on one case, 7.6 to 7.10 of the rules page against the model's
/// lists and never the implementation's own: a rule of [`strategy::rule`]
/// on a base of [`strategy::graph`] with certain and possible edges, and a
/// head drawn from it as a change makes one or apart from it, namespace
/// packages added to one of the two once in three. The comparison gives the
/// model's states (7.1 to 7.4, an external package read through the
/// pairing of 7.10), the model's paid breaches (7.6), and for each breach
/// of the head the model's cause (7.8). Where no package of either graph
/// pairs with two of the other's and the rule is no bound, the head's
/// certain breaches and the certain ones paid number the base's certain
/// breaches and the certain new ones (7.7). A new breach with an empty
/// cause, of a forbid or an acyclic rule, is one whose member or what it
/// reaches joined the rule's sets (7.9). A head compared with itself pays
/// nothing and owes every breach, with no cause. A case meets the law's
/// premise where the head has a breach or the base pays one, and could
/// fail where a breach is paid or a cause holds a hop.
///
/// # Errors
///
/// Returns the statement that the case broke, with the case.
pub fn paid_and_caused_breaches_balance(
    implementation: &dyn Implementation,
    random: &mut Random,
) -> Result<Case, String> {
    let first = strategy::graph(random, Mix::Mixed);
    let (base, head) = drawn(random, first);
    let rule = strategy::judged(random, implementation, |random| {
        strategy::rule(random, &base)
    });
    let answered = implementation
        .compared(&rule, &base, &head)
        .map_err(|_| refused(&rule))?;
    let model = rules::compared(&rule, &base, &head).map_err(|_| refused(&rule))?;
    let case = (&rule, &base, &head, &answered);
    let states = |compared: &Compared| -> Vec<(Breach, State)> {
        compared
            .head
            .iter()
            .map(|stated| (stated.breach.clone(), stated.state))
            .collect()
    };
    law(
        states(&answered) == states(&model),
        "rules 7.1 to 7.4",
        &case,
    )?;
    law(answered.paid == model.paid, "rules 7.6", &case)?;
    let causes = |compared: &Compared| -> Vec<Vec<rules::Step>> {
        compared
            .head
            .iter()
            .map(|stated| stated.cause.clone())
            .collect()
    };
    law(causes(&answered) == causes(&model), "rules 7.8", &case)?;
    let packages = rules::paired(&base, &head);
    let bound = matches!(rule.form, Form::Bound { .. });
    if packages.one_to_one() && !bound {
        let on_base = Model.judge(&base, &rule).map_err(|_| refused(&rule))?;
        let on_head = certain(answered.head.iter().map(|stated| &stated.breach));
        let new = certain(
            answered
                .head
                .iter()
                .filter(|stated| stated.state == State::New)
                .map(|stated| &stated.breach),
        );
        let paid = certain(answered.paid.iter());
        law(
            on_head + paid == certain(on_base.breaches.iter()) + new,
            "rules 7.7",
            &case,
        )?;
    }
    for stated in &answered.head {
        if stated.state == State::New && stated.cause.is_empty() && !bound {
            let joined = rules::joined(&rule, (&base, &head), &stated.breach, &packages)
                .map_err(|_| refused(&rule))?;
            law(joined, "rules 7.9", &(&case, stated))?;
        }
    }
    let itself = implementation
        .compared(&rule, &head, &head)
        .map_err(|_| refused(&rule))?;
    law(
        itself.paid.is_empty()
            && itself
                .head
                .iter()
                .all(|stated| stated.state == State::Owed && stated.cause.is_empty()),
        "rules 7.6, a head compared with itself",
        &(&case, &itself),
    )?;
    let telling =
        !answered.paid.is_empty() || answered.head.iter().any(|stated| !stated.cause.is_empty());
    Ok(if answered.head.is_empty() && answered.paid.is_empty() {
        Case::VACUOUS
    } else {
        met(telling)
    })
}
