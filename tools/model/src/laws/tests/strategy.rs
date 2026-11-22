// SPDX-License-Identifier: MIT OR Apache-2.0
//! The strategies give the cases the laws exist for, in the shares that their docs state, counted by sign and never by shape.

use std::ops::Range;

use crate::graph::{Certainty, Graph};
use crate::laws::{Mix, Random, graph, rule};
use crate::rules::{Form, Grain, Rule, Side, Sign};
use crate::selector::Selector;

use super::plants::rule_with_the_member_at_a_positive_place;

/// The seed ranges that the tests of the laws run over.
const RANGES: [Range<u64>; 3] = [0..300, 0..1000, 0..2000];

/// Returns whether `selector`, standing at `sign`, names `self` or
/// `siblings(self)` at a negative place after every flip.
fn names_a_member_at_a_negative_place(selector: &Selector, sign: Sign) -> bool {
    match selector {
        Selector::Member | Selector::Siblings => sign == Sign::Negative,
        Selector::Paths(_) | Selector::Unit(_) => false,
        Selector::Union(one, other) | Selector::Intersection(one, other) => {
            names_a_member_at_a_negative_place(one, sign)
                || names_a_member_at_a_negative_place(other, sign)
        }
        Selector::Difference(one, other) => {
            names_a_member_at_a_negative_place(one, sign)
                || names_a_member_at_a_negative_place(other, sign.flipped())
        }
        Selector::Reach(set) | Selector::Dependents(set) => {
            names_a_member_at_a_negative_place(set, sign)
        }
    }
}

/// Returns whether `selector` reads the graph anywhere.
fn reads_the_graph(selector: &Selector) -> bool {
    match selector {
        Selector::Member | Selector::Siblings | Selector::Paths(_) | Selector::Unit(_) => false,
        Selector::Union(one, other)
        | Selector::Intersection(one, other)
        | Selector::Difference(one, other) => reads_the_graph(one) || reads_the_graph(other),
        Selector::Reach(_) | Selector::Dependents(_) => true,
    }
}

/// Returns whether `rule` names the member in hand at a negative place, of a
/// subject at the grain of units that reads the graph: where 4.7 of the
/// rules page decides the answer.
fn at_a_negative_place(rule: &Rule) -> bool {
    match &rule.form {
        Form::Forbid { subject, to } => {
            subject.grain == Grain::Units
                && reads_the_graph(&subject.set)
                && names_a_member_at_a_negative_place(to, Sign::Positive)
        }
        Form::Bound {
            subject: Some(subject),
            count,
            side,
            ..
        } => {
            let sign = if *side == Side::Upper {
                Sign::Positive
            } else {
                Sign::Negative
            };
            subject.grain == Grain::Units
                && reads_the_graph(&subject.set)
                && names_a_member_at_a_negative_place(count, sign)
        }
        Form::Bound { subject: None, .. } | Form::Acyclic { .. } => false,
    }
}

/// What a strategy drew over a range of seeds.
#[derive(Clone, Copy, Debug, Default)]
struct Drawn {
    /// The rules drawn.
    rules: u64,
    /// The rules that name the member at a negative place.
    negative: u64,
    /// The subjects of the other rules.
    subjects: u64,
    /// The subjects of the other rules that reach or dependents reads whole.
    whole: u64,
    /// The edges drawn.
    edges: u64,
    /// The edges that are possible.
    possible: u64,
}

/// Returns what `drawn` gives over `seeds`, each rule on a graph of
/// `strategy::graph` with certain and possible edges.
fn counted(drawn: fn(&mut Random, &Graph) -> Rule, seeds: Range<u64>) -> Drawn {
    let mut count = Drawn::default();
    for seed in seeds {
        let mut random = Random::new(seed);
        let given = graph(&mut random, Mix::Mixed);
        let rule = drawn(&mut random, &given);
        count.rules += 1;
        if at_a_negative_place(&rule) {
            count.negative += 1;
        } else if let Form::Forbid { subject, .. }
        | Form::Acyclic { subject }
        | Form::Bound {
            subject: Some(subject),
            ..
        } = &rule.form
        {
            count.subjects += 1;
            count.whole += u64::from(matches!(
                subject.set,
                Selector::Reach(_) | Selector::Dependents(_)
            ));
        }
        count.possible += u64::try_from(
            given
                .edges()
                .iter()
                .filter(|edge| edge.certainty == Certainty::Possible)
                .count(),
        )
        .unwrap();
        count.edges += u64::try_from(given.edges().len()).unwrap();
    }
    count
}

/// The strategies put the member at a negative place, counted by its sign after every flip, subjects that read the graph and possible edges in their stated shares at every seed range that the tests use.
///
/// Scenario: over the seeds 0 to 299, 0 to 999 and 0 to 1999, a graph with certain and possible edges and a rule are drawn from `strategy::graph` and `strategy::rule`; a rule counts where it names `self` or `siblings(self)` at a negative place, after the flips of its differences and of a lower side, of a subject at the grain of units that reads the graph.
///
/// Expected behavior:
/// - at each range, between one in four and two in five rules name the member at a negative place, the once in three of `strategy::rule`;
/// - at each range, of the other rules' subjects, between 55 and 70 in a hundred are read whole by reach or dependents: once in two by `strategy::subject`, and otherwise where the selector drawn is a reach or dependents itself, two in nine;
/// - at each range, between 45 and 55 in a hundred edges are possible, the once in two of `Mix::Mixed`.
#[test]
fn the_strategies_put_the_member_at_a_negative_place_and_possible_edges_in_their_stated_shares() {
    let shares = RANGES.map(|seeds| counted(rule, seeds));

    for (seeds, drawn) in RANGES.iter().zip(shares) {
        assert!(
            (drawn.rules / 4..=drawn.rules * 2 / 5).contains(&drawn.negative),
            "{seeds:?}: {drawn:?}"
        );
        assert!(
            (drawn.subjects * 55 / 100..=drawn.subjects * 70 / 100).contains(&drawn.whole),
            "{seeds:?}: {drawn:?}"
        );
        assert!(
            (drawn.edges * 45 / 100..=drawn.edges * 55 / 100).contains(&drawn.possible),
            "{seeds:?}: {drawn:?}"
        );
    }
}

/// A strategy whose member stands at a positive place where its shape says negative is seen: the share counted by sign falls short.
///
/// Scenario: over the seeds 0 to 1999, rules are drawn from the planted strategy that turns each rule with the member at a negative place into a lower side whose count is a set less the name, where the name stands at a positive place.
///
/// Expected behavior:
/// - fewer than one in four rules name the member at a negative place.
#[test]
fn a_member_at_a_positive_place_in_a_negative_shape_falls_short_of_the_share() {
    let drawn = counted(rule_with_the_member_at_a_positive_place, 0..2000);

    assert!(drawn.negative < drawn.rules / 4, "{drawn:?}");
}
