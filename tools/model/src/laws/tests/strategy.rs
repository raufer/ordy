// SPDX-License-Identifier: MIT OR Apache-2.0
//! The strategies give the cases the laws exist for, in the shares that their docs state, counted by sign and never by shape.

use std::ops::Range;

use crate::graph::{Certainty, Graph, IMPORT_STATEMENT};
use crate::laws::{Mix, Random, graph, rule};
use crate::rules::{Forbids, Form, Grain, Rule, Side, Sign, Universe};
use crate::selector::Selector;

use super::plants::rule_with_the_member_at_a_positive_place;

/// The seed ranges that the tests of the laws run over.
const RANGES: [Range<u64>; 3] = [0..300, 0..1000, 0..2000];

/// Returns whether `selector`, standing at `sign`, names `self` or
/// `siblings(self)` at a negative place after every flip.
fn names_a_member_at_a_negative_place(selector: &Selector, sign: Sign) -> bool {
    match selector {
        Selector::Member | Selector::Siblings => sign == Sign::Negative,
        Selector::Paths(_) | Selector::Unit(_) | Selector::Kind(_) => false,
        Selector::Union(one, other) | Selector::Intersection(one, other) => {
            names_a_member_at_a_negative_place(one, sign)
                || names_a_member_at_a_negative_place(other, sign)
        }
        Selector::Difference(one, other) => {
            names_a_member_at_a_negative_place(one, sign)
                || names_a_member_at_a_negative_place(other, sign.flipped())
        }
        Selector::Reach(set, _)
        | Selector::Dependents(set, _)
        | Selector::Imports(set)
        | Selector::Importers(set) => names_a_member_at_a_negative_place(set, sign),
    }
}

/// Returns whether `selector` reads the graph anywhere.
fn reads_the_graph(selector: &Selector) -> bool {
    match selector {
        Selector::Member
        | Selector::Siblings
        | Selector::Paths(_)
        | Selector::Unit(_)
        | Selector::Kind(_) => false,
        Selector::Union(one, other)
        | Selector::Intersection(one, other)
        | Selector::Difference(one, other) => reads_the_graph(one) || reads_the_graph(other),
        Selector::Reach(..)
        | Selector::Dependents(..)
        | Selector::Imports(_)
        | Selector::Importers(_) => true,
    }
}

/// The form of a rule that names the member in hand at a negative place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Placed {
    /// A forbid, in its second set.
    Forbid,
    /// A bound's upper side, in its count.
    Upper,
    /// A bound's lower side, in its count.
    Lower,
}

/// Returns the form of `rule` where it names the member in hand at a
/// negative place, of a subject at the grain of units that reads the graph:
/// where 4.7 of the rules page decides the answer; `None` elsewhere.
fn at_a_negative_place(rule: &Rule) -> Option<Placed> {
    let of_units = |subject: &crate::rules::Subject| {
        subject.grain == Grain::Units && reads_the_graph(&subject.set)
    };
    match &rule.form {
        Form::Forbid { subject, to, .. } => (of_units(subject)
            && names_a_member_at_a_negative_place(to, Sign::Positive))
        .then_some(Placed::Forbid),
        Form::Bound {
            subject: Some(subject),
            count,
            side: Side::Upper,
            ..
        } => (of_units(subject) && names_a_member_at_a_negative_place(count, Sign::Positive))
            .then_some(Placed::Upper),
        Form::Bound {
            subject: Some(subject),
            count,
            side: Side::Lower,
            ..
        } => (of_units(subject) && names_a_member_at_a_negative_place(count, Sign::Negative))
            .then_some(Placed::Lower),
        Form::Bound { subject: None, .. } | Form::Acyclic { .. } => None,
    }
}

/// What a strategy drew over a range of seeds.
#[derive(Clone, Copy, Debug, Default)]
struct Drawn {
    /// The rules drawn.
    rules: u64,
    /// The rules that name the member at a negative place.
    negative: u64,
    /// Of those, the forbids, the upper sides and the lower sides.
    by_form: [u64; 3],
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
        if let Some(placed) = at_a_negative_place(&rule) {
            count.negative += 1;
            let at = match placed {
                Placed::Forbid => 0,
                Placed::Upper => 1,
                Placed::Lower => 2,
            };
            if let Some(form) = count.by_form.get_mut(at) {
                *form += 1;
            }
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
                Selector::Reach(..) | Selector::Dependents(..)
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

/// The strategies put the member at a negative place, counted by its sign after every flip and in each of three forms, subjects that read the graph and possible edges in their stated shares at every seed range that the tests use.
///
/// Scenario: over the seeds 0 to 299, 0 to 999 and 0 to 1999, a graph with certain and possible edges and a rule are drawn from `strategy::graph` and `strategy::rule`; a rule counts where it names `self` or `siblings(self)` at a negative place, after the flips of its differences and of a lower side, of a subject at the grain of units that reads the graph.
///
/// Expected behavior:
/// - at each range, between one in four and two in five rules name the member at a negative place, the once in three of `strategy::rule`;
/// - at each range, at least one rule in twenty names it in a forbid's second set, at least one in an upper side's count, and at least one in a lower side's, each about one in nine by `strategy::at_a_negative_place`;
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
            drawn.by_form.iter().all(|form| *form >= drawn.rules / 20),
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

/// What the strategies drew of a file's kind, of what files name and of what a rule judges, over a range of seeds.
#[derive(Clone, Copy, Debug, Default)]
struct Judged {
    /// The files drawn.
    files: u64,
    /// The test files.
    tests: u64,
    /// The edges drawn.
    edges: u64,
    /// The edges by an import statement, which files name.
    named: u64,
    /// The rules drawn.
    rules: u64,
    /// The rules that judge the tests too.
    with_tests: u64,
    /// The forbids drawn.
    forbids: u64,
    /// The forbids with `direct = true`.
    direct: u64,
}

/// Returns what `strategy::graph` and `strategy::rule` draw over `seeds`.
fn judged(seeds: Range<u64>) -> Judged {
    let mut count = Judged::default();
    let wide = |number: usize| u64::try_from(number).unwrap();
    for seed in seeds {
        let mut random = Random::new(seed);
        let given = graph(&mut random, Mix::Mixed);
        let drawn = rule(&mut random, &given);
        count.files += wide(given.files().len());
        count.tests += wide(given.tests().len());
        count.edges += wide(given.edges().len());
        count.named += wide(
            given
                .edges()
                .iter()
                .filter(|edge| edge.mechanism == IMPORT_STATEMENT)
                .count(),
        );
        count.rules += 1;
        count.with_tests += u64::from(drawn.universe == Universe::WithTests);
        if let Form::Forbid { forbids, .. } = drawn.form {
            count.forbids += 1;
            count.direct += u64::from(forbids == Forbids::Naming);
        }
    }
    count
}

/// The strategies draw test files, edges that files name, rules that judge the tests too and forbids with `direct = true` in their stated shares at every seed range that the tests use.
///
/// Scenario: over the seeds 0 to 299, 0 to 999 and 0 to 1999, a graph with certain and possible edges and a rule are drawn from `strategy::graph` and `strategy::rule`, and their files, test files, edges, edges by an import statement, rules that judge the tests too, forbids and forbids with `direct = true` are counted.
///
/// Expected behavior:
/// - at each range, between 20 and 30 in a hundred files are test files, the once in four of `strategy::graph`;
/// - at each range, between 45 and 55 in a hundred edges are by an import statement, the once in two of `strategy::edge`;
/// - at each range, between one in four and two in five rules judge the tests too, the once in three of `strategy::rule`;
/// - at each range, between one in five and one in two forbids say `direct = true`, the once in three of `strategy::rule` over the hundred or so forbids of the smallest range.
#[test]
fn the_strategies_draw_test_files_named_edges_universes_and_direct_forbids_in_their_shares() {
    let shares = RANGES.map(judged);

    for (seeds, drawn) in RANGES.iter().zip(shares) {
        assert!(
            (drawn.files * 20 / 100..=drawn.files * 30 / 100).contains(&drawn.tests),
            "{seeds:?}: {drawn:?}"
        );
        assert!(
            (drawn.edges * 45 / 100..=drawn.edges * 55 / 100).contains(&drawn.named),
            "{seeds:?}: {drawn:?}"
        );
        assert!(
            (drawn.rules / 4..=drawn.rules * 2 / 5).contains(&drawn.with_tests),
            "{seeds:?}: {drawn:?}"
        );
        assert!(
            (drawn.forbids / 5..=drawn.forbids / 2).contains(&drawn.direct),
            "{seeds:?}: {drawn:?}"
        );
    }
}
