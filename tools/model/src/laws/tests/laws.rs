// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each law, run on the model, where it holds, and on the implementation that is wrong for it, where it is seen to fail.

use crate::laws::{
    Implementation, Model, Outcome, Random, check, l3_verdicts_are_three_valued,
    l4_a_rule_holds_where_its_sign_says, l5_selectors_are_an_algebra,
    l6_the_unit_graph_proves_kept_alone, l8_no_answer_depends_on_order,
    l11_a_head_is_compared_with_its_base_by_identity,
};

use super::wrong::{
    EveryRuleOnSmaller, EveryRuleOnUnits, ForwardDependents, GivenOrder, SignBlind, WholeBreach,
};

/// A law: a property of an implementation, on one case.
type Law = fn(&dyn Implementation, &mut Random) -> Result<crate::laws::Case, String>;

/// The seeds that every run of a law covers.
const SEEDS: std::ops::Range<u64> = 0..2000;

/// Returns the outcome of `law` on the model, and on `wrong`.
fn on_both(law: Law, wrong: &dyn Implementation) -> (Outcome, Outcome) {
    (
        check(SEEDS, |random| law(&Model, random)),
        check(SEEDS, |random| law(wrong, random)),
    )
}

/// Returns the statements that the failure of `outcome` names, where it is broken: the text before ` does not hold`.
fn broken_statement(outcome: &Outcome) -> Option<&str> {
    match outcome {
        Outcome::Broken { found, .. } => found.split(" does not hold").next(),
        Outcome::Held { .. }
        | Outcome::Vacuous { .. }
        | Outcome::NoSeed { .. }
        | Outcome::Crashed { .. } => None,
    }
}

/// Returns whether `outcome` held, on a case that met the law's premise.
fn met(outcome: &Outcome) -> bool {
    matches!(outcome, Outcome::Held { met, .. } if *met > 0)
}

/// L3 holds on the model, and fails on an implementation that reads every position of a rule alike.
///
/// Scenario: L3 runs over the seeds 0 to 1999, its strategy `strategy::rule` on `strategy::graph` with certain and possible edges, on the model, and on `SignBlind`, which reads every position on the possible graph for its strict reading and on the certain one for its lenient reading.
///
/// Expected behavior:
/// - on the model it holds, a case at least meeting its premise, and exits `0`;
/// - on `SignBlind` it is broken at a statement of section 5 of the rules page, and exits `1`.
#[test]
fn l3_holds_on_the_model_and_fails_on_a_reading_blind_to_signs() {
    let (model, wrong) = on_both(l3_verdicts_are_three_valued, &SignBlind);

    assert!(met(&model), "{model:?}");
    assert_eq!(model.exit(), 0);
    assert!(
        broken_statement(&wrong).is_some_and(|statement| statement.starts_with("rules 5.")),
        "{wrong:?}"
    );
    assert_eq!(wrong.exit(), 1);
}

/// L4 holds on the model, and fails on an implementation that says every rule holds on smaller graphs.
///
/// Scenario: L4 runs over the seeds 0 to 1999, its strategy `strategy::rule` on `strategy::graph` with certain edges alone, on the model, and on `EveryRuleOnSmaller`.
///
/// Expected behavior:
/// - on the model it holds, a case at least meeting its premise, and exits `0`;
/// - on `EveryRuleOnSmaller` it is broken at 4.5 of the rules page, on smaller graphs, and exits `1`.
#[test]
fn l4_holds_on_the_model_and_fails_on_a_sign_that_every_rule_holds_on_smaller_graphs() {
    let (model, wrong) = on_both(l4_a_rule_holds_where_its_sign_says, &EveryRuleOnSmaller);

    assert!(met(&model), "{model:?}");
    assert_eq!(model.exit(), 0);
    assert_eq!(
        broken_statement(&wrong),
        Some("rules 4.5, on smaller graphs"),
        "{wrong:?}"
    );
    assert_eq!(wrong.exit(), 1);
}

/// L5 holds on the model, and fails on an implementation whose dependents follow each edge forwards.
///
/// Scenario: L5 runs over the seeds 0 to 1999, its strategy two of `strategy::selector` on `strategy::graph` with certain edges alone, on the model, and on `ForwardDependents`.
///
/// Expected behavior:
/// - on the model it holds, a case at least meeting its premise, and exits `0`;
/// - on `ForwardDependents` it is broken at 3.6 of the selector page, the mirror pair, and exits `1`.
#[test]
fn l5_holds_on_the_model_and_fails_on_dependents_that_follow_edges_forwards() {
    let (model, wrong) = on_both(l5_selectors_are_an_algebra, &ForwardDependents);

    assert!(met(&model), "{model:?}");
    assert_eq!(model.exit(), 0);
    assert_eq!(broken_statement(&wrong), Some("selector 3.6"), "{wrong:?}");
    assert_eq!(wrong.exit(), 1);
}

/// L6 holds on the model, and fails on an implementation that judges every rule on the unit graph.
///
/// Scenario: L6 runs over the seeds 0 to 1999, its strategy `strategy::rule` on `strategy::graph` with units and certain and possible edges, on the model, and on `EveryRuleOnUnits`.
///
/// Expected behavior:
/// - on the model it holds, a case at least meeting its premise, and exits `0`;
/// - on `EveryRuleOnUnits` it is broken at a statement of section 6 of the rules page, and exits `1`.
#[test]
fn l6_holds_on_the_model_and_fails_on_a_unit_graph_asked_of_every_rule() {
    let (model, wrong) = on_both(l6_the_unit_graph_proves_kept_alone, &EveryRuleOnUnits);

    assert!(met(&model), "{model:?}");
    assert_eq!(model.exit(), 0);
    assert!(
        broken_statement(&wrong).is_some_and(|statement| statement.starts_with("rules 6.")),
        "{wrong:?}"
    );
    assert_eq!(wrong.exit(), 1);
}

/// L8 holds on the model, and fails on an implementation whose chains follow the edges in the order given.
///
/// Scenario: L8 runs over the seeds 0 to 1999, its strategy `strategy::rule` on `strategy::graph` with certain and possible edges, each given again by `strategy::shuffled_rule` and `strategy::shuffled`, on the model, and on `GivenOrder`.
///
/// Expected behavior:
/// - on the model it holds, a case at least meeting its premise, and exits `0`;
/// - on `GivenOrder` it is broken at 8.1 of the rules page, the judgment, or at 3.6 of the graph page, the chain, and exits `1`.
#[test]
fn l8_holds_on_the_model_and_fails_on_chains_that_follow_the_order_given() {
    let (model, wrong) = on_both(l8_no_answer_depends_on_order, &GivenOrder);

    assert!(met(&model), "{model:?}");
    assert_eq!(model.exit(), 0);
    assert!(
        matches!(
            broken_statement(&wrong),
            Some("rules 8.1, the judgment" | "graph 3.6, the chain")
        ),
        "{wrong:?}"
    );
    assert_eq!(wrong.exit(), 1);
}

/// L11 holds on the model, and fails on an implementation that owes a head's breach only where the base has the same breach, proof and all.
///
/// Scenario: L11 runs over the seeds 0 to 1999, its strategy `strategy::rule` with a base of `strategy::graph` and a head of `strategy::changed`, on the model, and on `WholeBreach`.
///
/// Expected behavior:
/// - on the model it holds, a case at least meeting its premise, and exits `0`;
/// - on `WholeBreach` it is broken at 7.2 and 7.3 of the rules page, and exits `1`.
#[test]
fn l11_holds_on_the_model_and_fails_on_a_comparison_of_whole_breaches() {
    let (model, wrong) = on_both(
        l11_a_head_is_compared_with_its_base_by_identity,
        &WholeBreach,
    );

    assert!(met(&model), "{model:?}");
    assert_eq!(model.exit(), 0);
    assert_eq!(
        broken_statement(&wrong),
        Some("rules 7.2 and 7.3"),
        "{wrong:?}"
    );
    assert_eq!(wrong.exit(), 1);
}
