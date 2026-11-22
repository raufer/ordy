// SPDX-License-Identifier: MIT OR Apache-2.0
//! a rule's sign says on which graphs it stays kept (section 4 of `docs/spec/rules.md`).

use crate::rules::{Holds, Verdict};

use super::harness::Case;
use super::held::{law, refused};
use super::implementation::Implementation;
use super::random::Random;
use super::strategy::{self, Mix};

/// Holds, on one case, 4.5 of the rules page: a rule of [`strategy::rule`] kept on a graph of
/// [`strategy::graph`] whose edges are all certain is kept on the smaller
/// graph of [`strategy::smaller`] where its sign says that it holds on
/// smaller graphs, on the larger graph of [`strategy::larger`] where it
/// says larger, and on both where it says both (4.5). A case meets the
/// law's premise where the rule is kept and its sign is known.
///
/// # Errors
///
/// Returns the statement that the case broke, with the case.
pub fn a_rule_holds_where_its_sign_says(
    implementation: &dyn Implementation,
    random: &mut Random,
) -> Result<Case, String> {
    let graph = strategy::graph(random, Mix::AllCertain);
    let rule = strategy::rule(random, &graph);
    let smaller = strategy::smaller(random, &graph);
    let larger = strategy::larger(random, &graph);
    let kept = |graph| {
        implementation
            .judge(graph, &rule)
            .map(|judgment| judgment.verdict == Verdict::Kept)
            .map_err(|_| refused(&rule))
    };
    let holds = implementation.holds(&rule);
    if !kept(&graph)? || holds == Holds::Unknown {
        return Ok(Case::Vacuous);
    }
    if matches!(holds, Holds::OnSmaller | Holds::OnBoth) {
        law(
            kept(&smaller)?,
            "rules 4.5, on smaller graphs",
            &(&rule, holds, &graph, &smaller),
        )?;
    }
    if matches!(holds, Holds::OnLarger | Holds::OnBoth) {
        law(
            kept(&larger)?,
            "rules 4.5, on larger graphs",
            &(&rule, holds, &graph, &larger),
        )?;
    }
    Ok(Case::Held)
}
