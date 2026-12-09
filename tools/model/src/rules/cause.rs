// SPDX-License-Identifier: MIT OR Apache-2.0
//! The cause of a new breach: the hops of its proof whose edges the base does not hold as the rule follows them, and whether a breach is new because its member or what it reaches joined the rule's sets (7.8 and 7.9 of `docs/spec/rules.md`).

use crate::graph::{File, Graph};
use crate::selector::{Node, Unbound, names, set};

use super::breach::{Breach, Identity, Proof};
use super::paired::Paired;
use super::read::{avoided, in_hand, members};
use super::rule::{Forbids, Form, Rule};
use super::verdict::{lenient, strict};

/// One hop of a proof: from a file to a file, or into an external package.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Step {
    /// The file that the hop leaves.
    pub from: File,
    /// The file or the external package that it reaches.
    pub to: Node,
}

/// Returns the hops of `route`, a chain by its nodes, the last one to the
/// node that `last` makes of its last name: a file, or the external package
/// that the chain ends at.
fn hops(route: &[File], last: fn(File) -> Node) -> Vec<Step> {
    let end = route.len().saturating_sub(2);
    route
        .windows(2)
        .enumerate()
        .filter_map(|(at, pair)| {
            let (from, to) = (pair.first()?, pair.get(1)?);
            let to = if at == end {
                last(to.clone())
            } else {
                Node::File(to.clone())
            };
            Some(Step {
                from: from.clone(),
                to,
            })
        })
        .collect()
}

/// Returns the hops of the proof of `breach`, in its order: a forbid's
/// chain, the last hop into the package where it reaches one, and an
/// acyclic rule's chain there and then back; none of a bound's.
#[must_use]
pub fn steps(breach: &Breach) -> Vec<Step> {
    match (&breach.proof, &breach.identity) {
        (Proof::Chain(route), Identity::Forbid { reached, .. }) => match reached {
            Node::External(_) => hops(route, Node::External),
            Node::Missing(_) => hops(route, Node::Missing),
            Node::File(_) => hops(route, Node::File),
        },
        (Proof::Cycle { there, back }, _) => {
            let mut both = hops(there, Node::File);
            both.extend(hops(back, Node::File));
            both
        }
        (Proof::Chain(_) | Proof::Over { .. } | Proof::Under { .. }, _) => Vec::new(),
    }
}

/// Returns the cause of `breach`, a new breach of `rule` on the head: each
/// hop of its proof whose edge `base` does not hold as the rule follows
/// it, on the graph of the rule's universe there and on the reading that
/// found the breach, an edge into an external package by the packages that
/// `packages` pairs with the one that it reaches (7.8, 7.10). A forbid with
/// `direct = true` follows what files name (1.13).
#[must_use]
pub fn cause(rule: &Rule, base: &Graph, breach: &Breach, packages: &Paired) -> Vec<Step> {
    let graph = rule.universe.of(base);
    let reading = match breach.certainty {
        crate::graph::Certainty::Certain => lenient(),
        crate::graph::Certainty::Possible => strict(),
    }
    .following(&rule.followed);
    let naming = matches!(
        rule.form,
        Form::Forbid {
            forbids: Forbids::Naming,
            ..
        }
    );
    let edges = if naming {
        names(&graph, reading, None)
    } else {
        graph.followed(reading.positive, &rule.followed)
    };
    let held = |step: &Step| match &step.to {
        Node::File(to) => edges.contains(&(step.from.clone(), to.clone())),
        Node::External(package) => graph.externals().iter().any(|edge| {
            let followed = if naming {
                rule.followed.up_to.includes(edge.loads)
            } else {
                rule.followed.follows_out(edge)
            };
            edge.file == step.from && packages.pairs(&edge.package, package) && followed
        }),
        Node::Missing(name) => graph.writing_names().any(|import| {
            import.file == step.from
                && import.name == *name
                && rule.followed.up_to.includes(import.loads)
        }),
    };
    let every = steps(breach);
    #[cfg(test)]
    if super::fault::carries(super::fault::Fault::CausesWithEveryHop) {
        return every;
    }
    every.into_iter().filter(|step| !held(step)).collect()
}

/// Returns whether `breach`, a breach of `rule` on `head`, is one whose
/// member, or what it reaches, is new to the rule's sets against `base`
/// (7.9): on the reading that found it, the base has no such member, or
/// one of other files than the head gives it; or, for a forbid, the
/// base's second set for that member holds neither the file at the path
/// that it reaches nor a package that `packages` pairs with the one that
/// it reaches, or the base's set to avoid holds a step of its proof (1.32).
/// Never of a bound. Where no package of either graph is paired with two of
/// the other's, a new breach whose cause is empty is one of which this
/// holds (7.9); where one is, a hop into it may be held by the base's edge
/// into one of the two while the base's second set holds the other alone.
///
/// # Errors
///
/// Returns [`Unbound`] where the rule holds `self` or `siblings(self)` where
/// no member is in hand.
pub fn joined(
    rule: &Rule,
    (base, head): (&Graph, &Graph),
    breach: &Breach,
    packages: &Paired,
) -> Result<bool, Unbound> {
    let reading = match breach.certainty {
        crate::graph::Certainty::Certain => lenient(),
        crate::graph::Certainty::Possible => strict(),
    }
    .following(&rule.followed);
    let (old, new) = (rule.universe.of(base), rule.universe.of(head));
    match (&rule.form, &breach.identity) {
        (
            Form::Forbid {
                subject,
                to,
                avoiding,
                ..
            },
            Identity::Forbid {
                member, reached, ..
            },
        ) => {
            let was = in_hand(subject, &old, reading)?;
            let is = in_hand(subject, &new, reading)?;
            let (Some(was), Some(is)) = (
                was.iter().find(|hand| hand.member == *member),
                is.iter().find(|hand| hand.member == *member),
            ) else {
                return Ok(true);
            };
            if was.files != is.files {
                return Ok(true);
            }
            let nodes = set(to, &old, reading, Some(was.binding()))?.nodes(&old);
            let in_set = match reached {
                Node::File(_) | Node::Missing(_) => nodes.contains(reached),
                Node::External(name) => nodes.iter().any(
                    |node| matches!(node, Node::External(package) if packages.pairs(package, name)),
                ),
            };
            let avoided = avoided(avoiding.as_ref(), &old, reading)?;
            let stepped = match &breach.proof {
                Proof::Chain(route) => {
                    let last = match reached {
                        Node::File(_) => route.len().saturating_sub(1),
                        Node::External(_) | Node::Missing(_) => route.len(),
                    };
                    route
                        .get(1..last)
                        .is_some_and(|steps| steps.iter().any(|step| avoided.contains(step)))
                }
                Proof::Cycle { .. } | Proof::Over { .. } | Proof::Under { .. } => false,
            };
            Ok(!in_set || stepped)
        }
        (Form::Acyclic { subject }, Identity::Acyclic { first, second, .. }) => {
            let (was, is) = (
                members(subject, &old, reading)?,
                members(subject, &new, reading)?,
            );
            let files = |members: &[(super::breach::Member, crate::graph::Files)], member| {
                members
                    .iter()
                    .find(|(other, _)| other == member)
                    .map(|(_, files)| files.clone())
            };
            let same =
                |member| files(&was, member).is_some() && files(&was, member) == files(&is, member);
            Ok(!(same(first) && same(second)))
        }
        _ => Ok(false),
    }
}
