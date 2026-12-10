// SPDX-License-Identifier: MIT OR Apache-2.0
//! A rule set judged on one graph: the strict reading first, the lenient one only for the rules that it finds broken, and the unit graph asked first only where its cost bound says that it pays.

use graph::{Certainty, Cut, Graph, Role, Unbound};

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
/// and the members that they ask, but for the acyclic rules at the grain of
/// files, which share that view's components instead and take no column.
/// The strict reading is asked first: a
/// rule that it finds kept is kept (5.2), and the lenient reading is asked
/// only of the others, and not even of them where the graph holds no
/// possible edge, so that the two readings are one.
#[must_use]
pub fn judge_all<R: Role>(
    graph: &Graph<'_, R>,
    rules: &[Rule],
) -> Vec<Result<Judgment<R>, Unbound>> {
    judged(graph, rules, &[], UNIT_GRAPH_PAYS)
}

/// Returns the judgment of each rule of `rules` on `graph` with the cut at
/// its own place in `cuts`, as [`judge_all`] gives it: a rule's routes and
/// what its members name follow no edge that its cut holds, and its sets
/// are read as they are without it (1.35). A rule past the end of `cuts`
/// has none.
///
/// A rule judged with a cut is first judged without it, with the others:
/// one that it finds kept is kept with it, since a rule kept on a graph is
/// kept on the graph without some of its edges (1.36); only the others are
/// judged again, each alone, on its view without its cut.
#[must_use]
pub fn judge_all_without<R: Role>(
    graph: &Graph<'_, R>,
    rules: &[Rule],
    cuts: &[Cut<R>],
) -> Vec<Result<Judgment<R>, Unbound>> {
    judged(graph, rules, cuts, UNIT_GRAPH_PAYS)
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

/// Returns what [`judge_all_without`] returns, the unit graph asked first
/// of a group of rules whose closure on files would take more than `pays`
/// words.
pub(super) fn judged<R: Role>(
    graph: &Graph<'_, R>,
    rules: &[Rule],
    cuts: &[Cut<R>],
    pays: usize,
) -> Vec<Result<Judgment<R>, Unbound>> {
    let mut asked = asked::Asked::new(graph);
    let every = vec![true; rules.len()];
    let mut strict = plan::found(&mut asked, rules, Reading::Strict, (&every, &[]), pays);
    let cut: Vec<bool> = strict
        .iter()
        .zip(rules.iter().enumerate())
        .map(|(found, (at, _))| {
            let broken = found.as_ref().is_ok_and(|found| !found.is_empty());
            broken && cuts.get(at).is_some_and(|cut| !cut.is_empty())
        })
        .collect();
    if cut.contains(&true) {
        let again = plan::found(&mut asked, rules, Reading::Strict, (&cut, cuts), pays);
        for ((slot, again), cut) in strict.iter_mut().zip(again).zip(&cut) {
            if *cut {
                *slot = again;
            }
        }
    }
    let broken: Vec<bool> = strict
        .iter()
        .map(|found| found.as_ref().is_ok_and(|found| !found.is_empty()))
        .collect();
    // The two readings are of one graph where no edge between files and no
    // missing import is possible (2.63 of `docs/spec/graph.md`).
    let one_graph = !graph.files().any(|file| {
        let possible = |certainty: Certainty| certainty == Certainty::Possible;
        graph.edges_from(file).any(|edge| possible(edge.certainty))
            || graph
                .writing_from(file)
                .any(|import| possible(import.certainty))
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
        plan::found(
            &mut asked,
            rules,
            Reading::Lenient,
            (&broken, cuts),
            usize::MAX,
        )
    };
    strict
        .into_iter()
        .zip(lenient.drain(..))
        .map(|(strict, lenient)| Ok(judgment(strict?, lenient.unwrap_or_default())))
        .collect()
}
