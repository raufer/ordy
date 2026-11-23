// SPDX-License-Identifier: MIT OR Apache-2.0
//! A rule that says nothing of tests never judges a test file (1.12 and 6.5 of `docs/spec/rules.md`).

use crate::graph::{File, Graph};
use crate::rules::{Breach, Identity, Member, Proof, Rule, Universe};

use crate::laws::harness::Case;
use crate::laws::held::{law, met, refused};
use crate::laws::implementation::Implementation;
use crate::laws::random::Random;
use crate::laws::strategy::{self, Mix};

/// Holds, on one case, 1.12 and 6.5 of the rules page: a rule of
/// [`strategy::rule`] made to say nothing of tests, on a graph of
/// [`strategy::graph`] with test files and edges of each certainty, hop
/// word and mechanism, and on the same graph with the edges of its test files
/// changed by [`strategy::rewired`], has on neither a breach that names a
/// test file as a member, a file reached, a file of its proof or a file
/// counted, and is judged alike on the two (1.12); and what the unit graph
/// shows of it is the same on the two graphs (6.5). Every case meets the law's premise, and could fail
/// where the two graphs differ.
///
/// # Errors
///
/// Returns the statement that the case broke, with the case.
pub fn a_rule_that_says_nothing_never_judges_a_test(
    implementation: &dyn Implementation,
    random: &mut Random,
) -> Result<Case, String> {
    let graph = strategy::graph(random, Mix::Mixed);
    let rule = Rule {
        universe: Universe::Sources,
        ..strategy::rule(random, &graph)
    };
    let rewired = strategy::rewired(random, &graph);
    let case = (&graph, &rule, &rewired);
    let judged = |graph: &Graph| {
        implementation
            .judge(graph, &rule)
            .map_err(|_| refused(&rule))
    };
    let (judgment, otherwise) = (judged(&graph)?, judged(&rewired)?);
    let test = |file: &File| graph.tests().contains(file);
    law(
        [&judgment, &otherwise]
            .iter()
            .flat_map(|judged| &judged.breaches)
            .all(|breach| !named(breach).into_iter().any(test)),
        "rules 1.12, no test file",
        &(&case, &judgment, &otherwise),
    )?;
    law(
        judgment == otherwise,
        "rules 1.12, the edges of a test file",
        &(&case, &judgment, &otherwise),
    )?;
    let shown = |graph: &Graph| {
        implementation
            .on_units(graph, &rule)
            .map_err(|_| refused(&rule))
    };
    law(shown(&graph)? == shown(&rewired)?, "rules 6.5", &case)?;
    Ok(met(graph.edges() != rewired.edges()))
}

/// Returns each file that `breach` names: its member where the member is a
/// file, the file it reached, and each file of its proof.
fn named(breach: &Breach) -> Vec<&File> {
    let mut files = Vec::new();
    match &breach.identity {
        Identity::Forbid {
            member, reached, ..
        } => {
            files.extend(file_of(member));
            files.push(reached);
        }
        Identity::Acyclic { first, second, .. } => {
            files.extend(file_of(first));
            files.extend(file_of(second));
        }
        Identity::Bound { member, .. } => files.extend(member.as_ref().and_then(file_of)),
    }
    match &breach.proof {
        Proof::Chain(chain) => files.extend(chain),
        Proof::Cycle { there, back } => files.extend(there.iter().chain(back)),
        Proof::Over { counted, .. } => files.extend(counted),
        Proof::Under { .. } => {}
    }
    files
}

/// Returns the file of `member`, where it is a member at the grain of files.
const fn file_of(member: &Member) -> Option<&File> {
    match member {
        Member::File(file) => Some(file),
        Member::Unit(_) => None,
    }
}
