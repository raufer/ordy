// SPDX-License-Identifier: MIT OR Apache-2.0
//! The breaches that one reading of a graph finds, with their proofs, on the graph of the rule's universe (sections 1 to 3 of `docs/spec/rules.md`).

use std::collections::BTreeMap;

use crate::graph::{Edges, File, Files, Graph, chain};
use crate::selector::{Binding, Reading, Selector, Unbound, evaluate, names};

use super::breach::{Identity, Member, Proof};
use super::rule::{Forbids, Form, Grain, Rule, Side, Subject};

/// A subject's members, each with the files that it holds.
type Members = Vec<(Member, Files)>;

/// Returns the breaches that `reading` of `graph` finds of `rule`, each by
/// its identity, with its proof, on the graph of the rule's universe (1.10)
/// and the edges that the rule follows (1.9): a reach follows the rule's
/// edges for what it is not given itself, and a forbid with `direct = true`
/// judges what its members name (1.13, 1.14).
///
/// # Errors
///
/// Returns [`Unbound`] where the rule holds `self` or `siblings(self)` where
/// no member is in hand (4.3 of `docs/spec/selector.md`).
pub fn read(
    rule: &Rule,
    graph: &Graph,
    reading: Reading<'_>,
) -> Result<BTreeMap<Identity, Proof>, Unbound> {
    let graph = &rule.universe.of(graph);
    let reading = reading.following(&rule.followed);
    let routes = graph.followed(reading.positive, &rule.followed);
    let id = rule.id.clone();
    let mut found = BTreeMap::new();
    match &rule.form {
        Form::Forbid {
            subject,
            to,
            forbids,
        } => {
            let named = names(graph, reading, None);
            for hand in in_hand(subject, graph, reading)? {
                for reached in evaluate(to, graph, reading, Some(hand.binding()))? {
                    let target = Files::from([reached.clone()]);
                    let proof = match forbids {
                        Forbids::Reaching => chain(&hand.files, &target, &routes),
                        Forbids::Naming => hop(&hand.files, &reached, &named),
                    };
                    if let Some(route) = proof {
                        let identity = Identity::Forbid {
                            rule: id.clone(),
                            member: hand.member.clone(),
                            reached,
                        };
                        found.insert(identity, Proof::Chain(route));
                    }
                }
            }
        }
        Form::Acyclic { subject } => {
            let members = members(subject, graph, reading)?;
            for (at, (first, there_from)) in members.iter().enumerate() {
                for (second, back_from) in members.iter().skip(at + 1) {
                    let there = chain(there_from, back_from, &routes);
                    let back = chain(back_from, there_from, &routes);
                    if let (Some(there), Some(back)) = (there, back) {
                        let identity = Identity::Acyclic {
                            rule: id.clone(),
                            first: first.clone(),
                            second: second.clone(),
                        };
                        found.insert(identity, Proof::Cycle { there, back });
                    }
                }
            }
        }
        Form::Bound {
            subject,
            count,
            side,
            limit,
        } => {
            for (member, counted) in counts(subject.as_ref(), count, graph, reading, *side)? {
                let number = counted.len();
                let proof = match side {
                    Side::Upper => (number > *limit).then(|| Proof::Over {
                        count: number,
                        counted: counted.into_iter().collect(),
                    }),
                    Side::Lower => (number < *limit).then(|| Proof::Under {
                        count: number,
                        lacks: limit - number,
                    }),
                };
                if let Some(proof) = proof {
                    found.insert(
                        Identity::Bound {
                            rule: id.clone(),
                            side: *side,
                            member,
                        },
                        proof,
                    );
                }
            }
        }
    }
    Ok(found)
}

/// Returns the edge by which a file of `files` names `reached`, of those
/// files the first by its path, as a chain of one hop (section 3's table);
/// `None` where none names it.
fn hop(files: &Files, reached: &File, named: &Edges) -> Option<Vec<File>> {
    files
        .iter()
        .find(|file| named.contains(&((*file).clone(), reached.clone())))
        .map(|file| vec![file.clone(), reached.clone()])
}

/// Returns the members of `subject`, each with its files, in the order of
/// their names (1.3). The subject's set is read with no member in hand.
fn members(subject: &Subject, graph: &Graph, reading: Reading<'_>) -> Result<Members, Unbound> {
    let set = evaluate(&subject.set, graph, reading, None)?;
    Ok(match subject.grain {
        Grain::Files => set
            .iter()
            .map(|file| (Member::File(file.clone()), Files::from([file.clone()])))
            .collect(),
        Grain::Units => {
            let mut units: BTreeMap<String, Files> = BTreeMap::new();
            for unit in graph.units() {
                let held: Files = unit
                    .files
                    .iter()
                    .filter(|file| set.contains(*file))
                    .cloned()
                    .collect();
                if !held.is_empty() {
                    units.entry(unit.name.clone()).or_default().extend(held);
                }
            }
            units
                .into_iter()
                .map(|(name, files)| (Member::Unit(name), files))
                .collect()
        }
    })
}

/// The member in hand, with the files that `self` and `siblings(self)` name
/// on a reading and on the flipped reading.
struct InHand {
    /// The member.
    member: Member,
    /// Its files, as the reading gives the subject.
    files: Files,
    /// Its siblings' files, as the reading gives the subject.
    siblings: Files,
    /// Its files, as the flipped reading gives the subject.
    files_flipped: Files,
    /// Its siblings' files, as the flipped reading gives the subject.
    siblings_flipped: Files,
}

impl InHand {
    /// Returns the binding that names this member in hand.
    const fn binding(&self) -> Binding<'_> {
        Binding {
            member: &self.files,
            siblings: &self.siblings,
            member_flipped: &self.files_flipped,
            siblings_flipped: &self.siblings_flipped,
        }
    }
}

/// Returns each member of `subject` as `reading` gives it, in the order of
/// the members' names, with what `self` and `siblings(self)` name for it on
/// `reading` and on the flipped reading.
fn in_hand(subject: &Subject, graph: &Graph, reading: Reading<'_>) -> Result<Vec<InHand>, Unbound> {
    let given = members(subject, graph, reading)?;
    let flipped = members(subject, graph, reading.flipped())?;
    Ok(given
        .iter()
        .map(|(member, files)| InHand {
            member: member.clone(),
            files: files.clone(),
            siblings: siblings(&given, member),
            files_flipped: flipped
                .iter()
                .find(|(other, _)| other == member)
                .map_or_default(|(_, files)| files.clone()),
            siblings_flipped: siblings(&flipped, member),
        })
        .collect())
}

/// Returns the files of every member of `members` but `member`.
fn siblings(members: &Members, member: &Member) -> Files {
    members
        .iter()
        .filter(|(other, _)| other != member)
        .flat_map(|(_, files)| files.iter().cloned())
        .collect()
}

/// Returns the set that a bound counts for each member of `subject`, or once
/// with no member where it has none. The members are read with `reading`,
/// and the count with `reading` on an upper side and flipped on a lower one,
/// the binding flipped with it.
fn counts(
    subject: Option<&Subject>,
    count: &Selector,
    graph: &Graph,
    reading: Reading<'_>,
    side: Side,
) -> Result<Vec<(Option<Member>, Files)>, Unbound> {
    let at = |binding: Option<Binding<'_>>| match side {
        Side::Upper => evaluate(count, graph, reading, binding),
        Side::Lower => evaluate(
            count,
            graph,
            reading.flipped(),
            binding.map(Binding::flipped),
        ),
    };
    let Some(subject) = subject else {
        return Ok(vec![(None, at(None)?)]);
    };
    let mut counted = Vec::new();
    for hand in in_hand(subject, graph, reading)? {
        counted.push((Some(hand.member.clone()), at(Some(hand.binding()))?));
    }
    Ok(counted)
}
