// SPDX-License-Identifier: MIT OR Apache-2.0
//! the unit graph proves a rule kept, and nothing else (section 6 of `docs/spec/rules.md`).

use crate::rules::{Holds, OnUnits, Verdict};

use super::harness::Case;
use super::held::{law, refused};
use super::implementation::Implementation;
use super::random::Random;
use super::strategy::{self, Mix};

/// Holds, on one case, section 6 of the rules page: of a rule of [`strategy::rule`] on a graph of
/// [`strategy::graph`] with units, and certain and possible edges, a unit
/// graph that shows the rule kept is followed by the verdict kept on the
/// graph (6.1), and a rule whose sign is not that it holds on smaller
/// graphs, or on both, is judged on the graph alone (6.3). A case meets the
/// law's premise where the unit graph shows the rule kept, or the rule does
/// not hold on smaller graphs.
///
/// # Errors
///
/// Returns the statement that the case broke, with the case.
pub fn the_unit_graph_proves_kept_alone(
    implementation: &dyn Implementation,
    random: &mut Random,
) -> Result<Case, String> {
    let graph = strategy::graph(random, Mix::Mixed);
    let rule = strategy::rule(random, &graph);
    let shown = implementation
        .on_units(&graph, &rule)
        .map_err(|_| refused(&rule))?;
    let verdict = implementation
        .judge(&graph, &rule)
        .map_err(|_| refused(&rule))?
        .verdict;
    let holds = implementation.holds(&rule);
    let case = (&graph, &rule, shown, verdict, holds);
    law(
        shown != OnUnits::Kept || verdict == Verdict::Kept,
        "rules 6.1",
        &case,
    )?;
    let on_smaller = matches!(holds, Holds::OnSmaller | Holds::OnBoth);
    law(
        on_smaller || shown == OnUnits::FilesAlone,
        "rules 6.3",
        &case,
    )?;
    Ok(if shown == OnUnits::Kept || !on_smaller {
        Case::Held
    } else {
        Case::Vacuous
    })
}
