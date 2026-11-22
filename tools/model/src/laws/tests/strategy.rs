// SPDX-License-Identifier: MIT OR Apache-2.0
//! The strategies give the cases the laws exist for, in the shares that their docs state.

use crate::graph::Certainty;
use crate::laws::{Mix, Random, graph, rule};
use crate::rules::{Form, Grain, Subject};
use crate::selector::Selector;

/// Returns whether `selector` is a reach or dependents given whole.
const fn read_whole(selector: &Selector) -> bool {
    matches!(selector, Selector::Reach(_) | Selector::Dependents(_))
}

/// Returns whether `selector` is a selector less `self` or less `siblings(self)`.
fn less_a_member(selector: &Selector) -> bool {
    matches!(selector, Selector::Difference(_, named) if matches!(**named, Selector::Member | Selector::Siblings))
}

/// Returns whether `form` puts the member in hand at a negative place, from a subject at the grain of units that reads the graph whole.
fn at_a_negative_place(form: &Form) -> bool {
    let of_units = |subject: &Subject| subject.grain == Grain::Units && read_whole(&subject.set);
    match form {
        Form::Forbid { subject, to } => of_units(subject) && less_a_member(to),
        Form::Bound {
            subject: Some(subject),
            count,
            ..
        } => of_units(subject) && less_a_member(count),
        Form::Bound { subject: None, .. } | Form::Acyclic { .. } => false,
    }
}

/// The strategies give the member at a negative place, subjects read whole on the graph and possible edges in the shares that their docs state.
///
/// Scenario: over the seeds 0 to 1999, a graph with certain and possible edges and a rule are drawn from `strategy::graph` and `strategy::rule`, and their kinds counted.
///
/// Expected behavior:
/// - between one in five and three in ten rules put the member in hand at a negative place, the one kind in four of `strategy::rule`;
/// - of the other rules' subjects, between 55 and 70 in a hundred are read whole by reach or dependents: once in two by `strategy::subject`, and otherwise where the selector drawn is a reach or dependents itself, two in nine;
/// - between 45 and 55 in a hundred edges are possible, the once in two of `Mix::Mixed`.
#[test]
fn the_strategies_give_the_cases_the_laws_exist_for_in_their_stated_shares() {
    let (mut rules, mut negative, mut subjects, mut whole, mut edges, mut possible) =
        (0_u32, 0_u32, 0_u32, 0_u32, 0_u32, 0_u32);

    for seed in 0..2000 {
        let mut random = Random::new(seed);
        let drawn = graph(&mut random, Mix::Mixed);
        let drawn_rule = rule(&mut random, &drawn);
        rules += 1;
        if at_a_negative_place(&drawn_rule.form) {
            negative += 1;
        } else if let Form::Forbid { subject, .. }
        | Form::Acyclic { subject }
        | Form::Bound {
            subject: Some(subject),
            ..
        } = &drawn_rule.form
        {
            subjects += 1;
            whole += u32::from(read_whole(&subject.set));
        }
        edges += u32::try_from(drawn.edges().len()).unwrap();
        possible += u32::try_from(
            drawn
                .edges()
                .iter()
                .filter(|edge| edge.certainty == Certainty::Possible)
                .count(),
        )
        .unwrap();
    }

    assert!(
        (rules / 5..=rules * 3 / 10).contains(&negative),
        "{negative} of {rules}"
    );
    assert!(
        (subjects * 55 / 100..=subjects * 70 / 100).contains(&whole),
        "{whole} of {subjects}"
    );
    assert!(
        (edges * 45 / 100..=edges * 55 / 100).contains(&possible),
        "{possible} of {edges}"
    );
}
