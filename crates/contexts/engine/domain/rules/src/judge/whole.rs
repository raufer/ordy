// SPDX-License-Identifier: MIT OR Apache-2.0
//! A rule set judged on one graph: the strict reading first, the lenient one only for the rules that it finds broken, and the unit graph asked first only where its cost bound says that it pays.

use graph::{Certainty, Graph, Role, Unbound};

use super::Reading;
use super::{asked, plan};
use crate::rule::Rule;
use crate::verdict::{Found, Judgment, judgment};

/// The size, in words of 64 bits, past which a closure on files would take
/// more than the unit graph saves: 128 MiB of bits. Below it, a closure on
/// files judges every rule in a few milliseconds, and the unit graph costs
/// more to make than it can settle (6.1 of `docs/spec/rules.md`).
const UNIT_GRAPH_PAYS: usize = 1 << 24;

/// Returns the judgment of each rule of `rules` on `graph`, in their order,
/// or [`Unbound`] for a rule whose subject names `self` or `siblings(self)`.
///
/// Each set is asked once for each text, universe and reading, and the
/// rules that follow one view share one closure of it, on the second sets
/// and the members that they ask. The strict reading is asked first: a
/// rule that it finds kept is kept (5.2), and the lenient reading is asked
/// only of the others, and not even of them where the graph holds no
/// possible edge, so that the two readings are one.
#[must_use]
pub fn judge_all<R: Role>(
    graph: &Graph<'_, R>,
    rules: &[Rule],
) -> Vec<Result<Judgment<R>, Unbound>> {
    judged(graph, rules, UNIT_GRAPH_PAYS)
}

/// Returns the judgment of `rule` on `graph`, as [`judge_all`] gives it.
///
/// # Errors
///
/// Returns [`Unbound`] where the rule's subject names `self` or
/// `siblings(self)`.
pub fn judge<R: Role>(graph: &Graph<'_, R>, rule: &Rule) -> Result<Judgment<R>, Unbound> {
    judge_all(graph, std::slice::from_ref(rule))
        .into_iter()
        .next()
        .unwrap_or(Err(Unbound))
}

/// Returns what [`judge_all`] returns, the unit graph asked first of a
/// group of rules whose closure on files would take more than `pays`
/// words.
pub(super) fn judged<R: Role>(
    graph: &Graph<'_, R>,
    rules: &[Rule],
    pays: usize,
) -> Vec<Result<Judgment<R>, Unbound>> {
    let mut asked = asked::Asked::new(graph);
    let every = vec![true; rules.len()];
    let strict = plan::found(&mut asked, rules, Reading::Strict, &every, pays);
    let broken: Vec<bool> = strict
        .iter()
        .map(|found| found.as_ref().is_ok_and(|found| !found.is_empty()))
        .collect();
    let one_graph = !graph.files().any(|file| {
        graph
            .edges_from(file)
            .any(|edge| edge.certainty == Certainty::Possible)
    });
    let mut lenient = if one_graph {
        strict
            .iter()
            .map(|found| {
                found
                    .as_ref()
                    .map_or_else(|_| Ok(Found::new()), |found| Ok(found.clone()))
            })
            .collect()
    } else {
        plan::found(&mut asked, rules, Reading::Lenient, &broken, usize::MAX)
    };
    strict
        .into_iter()
        .zip(lenient.drain(..))
        .map(|(strict, lenient)| Ok(judgment(strict?, lenient.unwrap_or_default())))
        .collect()
}
