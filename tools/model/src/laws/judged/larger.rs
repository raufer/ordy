// SPDX-License-Identifier: MIT OR Apache-2.0
//! A larger universe is stricter or looser as the rule's form and sign say (4.11 of `docs/spec/rules.md`).

use crate::graph::Graph;
use crate::rules::{Form, Holds, Rule, Side, Universe};

use crate::laws::harness::Case;
use crate::laws::held::{law, met, refused};
use crate::laws::implementation::Implementation;
use crate::laws::points::grows;
use crate::laws::random::Random;
use crate::laws::strategy::{self, Mix};

/// Holds, on one case, 4.11 of the rules page: a rule of [`strategy::rule`]
/// on a graph of [`strategy::graph`] with test files and certain and
/// possible edges, judged with each of two universes of
/// [`strategy::nested`], the second holding every file of the first. A
/// forbid, an acyclic rule or a bound's upper side that holds on smaller
/// graphs or on both finds with the larger universe every breach that it
/// finds with the smaller, each certain one certain; a bound's lower side
/// with no subject that holds on larger graphs or on both finds with the
/// larger universe no breach that it does not find with the smaller. A case
/// meets the law's premise where the rule is one of those, and could fail
/// where the two universes differ on the graph.
///
/// # Errors
///
/// Returns the statement that the case broke, with the case.
pub fn a_larger_universe_is_stricter_or_looser_as_the_form_says(
    implementation: &dyn Implementation,
    random: &mut Random,
) -> Result<Case, String> {
    let graph = strategy::graph(random, Mix::Mixed);
    let drawn = strategy::rule(random, &graph);
    let (smaller, larger) = strategy::nested(random, &graph);
    held_with_both(implementation, &graph, &drawn, (smaller, larger))
}

/// Holds 4.11 of the rules page of `rule` on `graph`, judged with the
/// smaller and then with the larger of `universes`, the second holding
/// every file of the first: stricter with the larger for a forbid, an
/// acyclic rule and an upper side that hold on smaller graphs or on both,
/// looser for a lower side with no subject that holds on larger graphs or
/// on both, and nothing of any other rule, which meets no premise.
///
/// # Errors
///
/// Returns the statement that the case broke, with the case.
pub(crate) fn held_with_both(
    implementation: &dyn Implementation,
    graph: &Graph,
    rule: &Rule,
    (smaller, larger): (Universe, Universe),
) -> Result<Case, String> {
    let differ = smaller.of(graph).files() != larger.of(graph).files();
    let within = Rule {
        universe: smaller,
        ..rule.clone()
    };
    let beyond = Rule {
        universe: larger,
        ..rule.clone()
    };
    let holds = implementation.holds(&within);
    let on_smaller = matches!(holds, Holds::OnSmaller | Holds::OnBoth);
    let on_larger = matches!(holds, Holds::OnLarger | Holds::OnBoth);
    let (stricter, looser) = match &within.form {
        Form::Forbid { .. }
        | Form::Acyclic { .. }
        | Form::Bound {
            side: Side::Upper, ..
        } => (on_smaller, false),
        Form::Bound {
            subject: None,
            side: Side::Lower,
            ..
        } => (false, on_larger),
        Form::Bound {
            subject: Some(_),
            side: Side::Lower,
            ..
        } => (false, false),
    };
    if !stricter && !looser {
        return Ok(Case::VACUOUS);
    }
    let judged = |rule: &Rule| implementation.judge(graph, rule).map_err(|_| refused(rule));
    let (fewer, more) = (judged(&within)?, judged(&beyond)?);
    let case = (graph, &within, &beyond, &fewer, &more);
    if stricter {
        law(grows(&fewer, &more), "rules 4.11, stricter", &case)?;
    }
    if looser {
        law(grows(&more, &fewer), "rules 4.11, looser", &case)?;
    }
    Ok(met(differ))
}
