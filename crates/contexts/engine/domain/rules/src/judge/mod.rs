// SPDX-License-Identifier: MIT OR Apache-2.0
//! The evaluator: a rule set judged on one graph, each set asked once and one closure for each view, the strict reading first and the lenient one only for the rules that it finds broken (sections 1 to 6 of `docs/spec/rules.md`).
//!
//! `asked.rs` asks each set once; `plan.rs` reads what each rule asks
//! and groups the rules by their view; `reaching.rs` judges a group of
//! forbids and acyclic rules on one closure of their view, and proves
//! each breach by its chain; `naming.rs` judges a forbid with
//! `direct = true` by the edges into its second set; `units.rs` asks the
//! unit graph where its cost bound says that it pays.

mod asked;
mod naming;
mod plan;
mod reaching;
mod units;

#[cfg(test)]
mod tests;

use graph::{Certainty, Followed, Graph, Role, Signs, Unbound};

use crate::rule::Rule;
use crate::verdict::{Found, Judgment, judgment};

pub(crate) use asked::universe_files;
pub use units::{OnUnits, on_units};

/// One of a rule's two readings of a graph (5.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Reading {
    /// The possible graph at every positive place, the certain graph at
    /// every negative one.
    Strict,
    /// The certain graph at every positive place, the possible graph at
    /// every negative one.
    Lenient,
}

impl Reading {
    /// Returns the graph that the reading reads at a positive place.
    pub(crate) const fn positive(self) -> Certainty {
        match self {
            Self::Strict => Certainty::Possible,
            Self::Lenient => Certainty::Certain,
        }
    }

    /// Returns the other reading: the one at a place of the other sign.
    pub(crate) const fn flipped(self) -> Self {
        match self {
            Self::Strict => Self::Lenient,
            Self::Lenient => Self::Strict,
        }
    }

    /// Returns the signs of the reading, its walks following what
    /// `followed` follows where they are given nothing (1.9).
    pub(crate) const fn signs(self, followed: &Followed) -> Signs<'_> {
        Signs {
            positive: self.positive(),
            negative: self.flipped().positive(),
            followed,
        }
    }
}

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
fn judged<R: Role>(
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
