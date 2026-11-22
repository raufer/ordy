// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rules page read a second time, by brute force over small graphs and from its definitions alone, so that the model's own lists are held to something other than themselves.
//!
//! Nothing here calls `rules`, `selector` or the routes of `graph`: a set
//! is a test of each file, by its operator's definition and the sets of its
//! parts; a route is found by trying the routes that pass no file twice,
//! until one arrives; and a chain is the shortest and first of them.

use std::collections::BTreeMap;

use crate::graph::{Certainty, Edges, File, Files, Graph};
use crate::laws::{Case, Implementation, Mix, Random, graph, rule};
use crate::rules::{
    Breach, Form, Grain, Identity, Judgment, Member, Proof, Rule, Side, State, Subject, Verdict,
};
use crate::selector::Selector;

/// What a reading finds of a rule: each breach by its identity, with its proof.
type Found = BTreeMap<Identity, Proof>;

/// A reading: the edges at a positive place, then those at a negative one.
type Reading<'g> = (&'g Edges, &'g Edges);

/// The member in hand: its files and its siblings', on the reading and on
/// the reading flipped.
#[derive(Clone, Copy)]
struct Hand<'h> {
    /// The member's files, as the reading gives the subject.
    member: &'h Files,
    /// Its siblings' files, as the reading gives the subject.
    siblings: &'h Files,
    /// The member's files, as the flipped reading gives the subject.
    member_flipped: &'h Files,
    /// Its siblings' files, as the flipped reading gives the subject.
    siblings_flipped: &'h Files,
}

/// Returns the member in hand with its two readings swapped.
const fn flip(hand: Hand<'_>) -> Hand<'_> {
    Hand {
        member: hand.member_flipped,
        siblings: hand.siblings_flipped,
        member_flipped: hand.member,
        siblings_flipped: hand.siblings,
    }
}

/// Returns whether some route from `from` to `to` on `edges` passes no file
/// twice, `from` alone where the two are one.
fn routed(edges: &Edges, from: &File, to: &File) -> bool {
    arrives(edges, to, &mut vec![from.clone()])
}

/// Extends `route` by each edge out of its last file to a file it does not
/// hold, until one of the routes so made ends at `to`.
fn arrives(edges: &Edges, to: &File, route: &mut Vec<File>) -> bool {
    let last = route.last().cloned().unwrap();
    if last == *to {
        return true;
    }
    for (_, next) in edges.iter().filter(|(before, _)| *before == last) {
        if !route.contains(next) {
            route.push(next.clone());
            let arrived = arrives(edges, to, route);
            route.pop();
            if arrived {
                return true;
            }
        }
    }
    false
}

/// Returns the chain from `from` to `to`: of every route from a file of the
/// first to a file of the second that passes no file twice, the shortest,
/// then the first by its paths.
fn chain(edges: &Edges, from: &Files, to: &Files) -> Option<Vec<File>> {
    let mut best = None;
    for start in from {
        shortest(edges, to, &mut vec![start.clone()], &mut best);
    }
    best
}

/// Extends `route` by every edge out of its last file to a file it does not
/// hold, keeping in `best` the shortest and first route that ends at a file
/// of `to`. A route stops at the first such file and grows no longer than
/// `best`, since a longer route is never the shortest.
fn shortest(edges: &Edges, to: &Files, route: &mut Vec<File>, best: &mut Option<Vec<File>>) {
    if best.as_ref().is_some_and(|best| route.len() > best.len()) {
        return;
    }
    let last = route.last().cloned().unwrap();
    if to.contains(&last) {
        if best
            .as_ref()
            .is_none_or(|best| (route.len(), &*route) < (best.len(), best))
        {
            *best = Some(route.clone());
        }
        return;
    }
    for (_, next) in edges.iter().filter(|(before, _)| *before == last) {
        if !route.contains(next) {
            route.push(next.clone());
            shortest(edges, to, route, best);
            route.pop();
        }
    }
}

/// Returns the files of the set that `selector` names on `graph`, read as
/// `reading` gives, with `hand` as the member in hand: the sets of its parts,
/// then each file of the graph tested by [`holds`]; `None` where the selector
/// names a member and none is in hand.
fn set(
    selector: &Selector,
    graph: &Graph,
    reading: Reading<'_>,
    hand: Option<Hand<'_>>,
) -> Option<Files> {
    let of = |part: &Selector| set(part, graph, reading, hand);
    let flipped = (reading.1, reading.0);
    let parts = match selector {
        Selector::Paths(_) | Selector::Unit(_) => [Files::new(), Files::new()],
        Selector::Union(one, other) | Selector::Intersection(one, other) => [of(one)?, of(other)?],
        Selector::Difference(one, other) => [of(one)?, set(other, graph, flipped, hand.map(flip))?],
        Selector::Reach(part) | Selector::Dependents(part) => [of(part)?, Files::new()],
        Selector::Member => [hand?.member.clone(), Files::new()],
        Selector::Siblings => [hand?.siblings.clone(), Files::new()],
    };
    let mut files = Files::new();
    for file in graph.files() {
        if holds(selector, file, graph, reading.0, &parts) {
            files.insert(file.clone());
        }
    }
    Some(files)
}

/// Returns whether `file` is in the set that `selector` names, by its
/// operator's definition, given its parts' sets and the edges routes take.
fn holds(
    selector: &Selector,
    file: &File,
    graph: &Graph,
    edges: &Edges,
    [one, other]: &[Files; 2],
) -> bool {
    match selector {
        Selector::Paths(paths) => paths.contains(file),
        Selector::Unit(name) => graph
            .units()
            .iter()
            .any(|unit| unit.name == *name && unit.files.contains(file)),
        Selector::Union(..) => one.contains(file) || other.contains(file),
        Selector::Intersection(..) => one.contains(file) && other.contains(file),
        Selector::Difference(..) => one.contains(file) && !other.contains(file),
        Selector::Reach(_) => one.iter().any(|start| routed(edges, start, file)),
        Selector::Dependents(_) => one.iter().any(|end| routed(edges, file, end)),
        Selector::Member | Selector::Siblings => one.contains(file),
    }
}

/// Returns the members of `subject` on `reading`, each with its files; `None`
/// where its set names a member, since none is in hand.
fn members(
    subject: &Subject,
    graph: &Graph,
    reading: Reading<'_>,
) -> Option<BTreeMap<Member, Files>> {
    let set = set(&subject.set, graph, reading, None)?;
    Some(match subject.grain {
        Grain::Files => set
            .iter()
            .map(|file| (Member::File(file.clone()), Files::from([file.clone()])))
            .collect(),
        Grain::Units => graph
            .units()
            .iter()
            .map(|unit| {
                (
                    Member::Unit(unit.name.clone()),
                    unit.files
                        .iter()
                        .filter(|file| set.contains(*file))
                        .cloned()
                        .collect::<Files>(),
                )
            })
            .filter(|(_, files)| !files.is_empty())
            .collect(),
    })
}

/// Returns the files of every member of `members` but `member`.
fn others(members: &BTreeMap<Member, Files>, member: &Member) -> Files {
    members
        .iter()
        .filter(|(other, _)| *other != member)
        .flat_map(|(_, files)| files.iter().cloned())
        .collect()
}

/// The member in hand: its own files and its siblings', on a reading and on
/// the reading flipped.
struct InHand {
    /// The member.
    member: Member,
    /// Its files and its siblings', on the reading.
    on_reading: (Files, Files),
    /// Its files and its siblings', on the flipped reading.
    on_flipped: (Files, Files),
}

impl InHand {
    /// Returns the member in hand as [`set`] takes it.
    const fn hand(&self) -> Hand<'_> {
        Hand {
            member: &self.on_reading.0,
            siblings: &self.on_reading.1,
            member_flipped: &self.on_flipped.0,
            siblings_flipped: &self.on_flipped.1,
        }
    }
}

/// Returns each member of `subject` on `reading`, with its files and its
/// siblings' on the reading and on the flipped reading.
fn in_hand(subject: &Subject, graph: &Graph, reading: Reading<'_>) -> Option<Vec<InHand>> {
    let given = members(subject, graph, reading)?;
    let flipped = members(subject, graph, (reading.1, reading.0))?;
    let of = |members: &BTreeMap<Member, Files>, member: &Member| {
        (
            members.get(member).cloned().unwrap_or_default(),
            others(members, member),
        )
    };
    Some(
        given
            .keys()
            .map(|member| InHand {
                member: member.clone(),
                on_reading: of(&given, member),
                on_flipped: of(&flipped, member),
            })
            .collect(),
    )
}

/// Adds to `found` each breach of a forbid of `subject` to `to`: a member,
/// and a file of the second set that a route reaches from one of its files.
fn forbidden(
    id: &str,
    (subject, to): (&Subject, &Selector),
    graph: &Graph,
    reading: Reading<'_>,
    found: &mut Found,
) -> Option<()> {
    for hand in in_hand(subject, graph, reading)? {
        for reached in set(to, graph, reading, Some(hand.hand()))? {
            if let Some(route) = chain(
                reading.0,
                &hand.on_reading.0,
                &Files::from([reached.clone()]),
            ) {
                found.insert(
                    Identity::Forbid {
                        rule: id.to_owned(),
                        member: hand.member.clone(),
                        reached,
                    },
                    Proof::Chain(route),
                );
            }
        }
    }
    Some(())
}

/// Adds to `found` each breach of an acyclic rule of `subject`: two members,
/// each with a route to the other.
fn cyclic(
    id: &str,
    subject: &Subject,
    graph: &Graph,
    reading: Reading<'_>,
    found: &mut Found,
) -> Option<()> {
    let given = members(subject, graph, reading)?;
    for (first, there_from) in &given {
        for (second, back_from) in given.iter().filter(|(second, _)| *second > first) {
            if let (Some(there), Some(back)) = (
                chain(reading.0, there_from, back_from),
                chain(reading.0, back_from, there_from),
            ) {
                found.insert(
                    Identity::Acyclic {
                        rule: id.to_owned(),
                        first: first.clone(),
                        second: second.clone(),
                    },
                    Proof::Cycle { there, back },
                );
            }
        }
    }
    Some(())
}

/// Adds to `found` each breach of a bound: a member, or the bound itself,
/// whose count holds more files than the limit, or fewer.
fn bounded(
    id: &str,
    (subject, count, side, limit): (Option<&Subject>, &Selector, Side, usize),
    graph: &Graph,
    reading: Reading<'_>,
    found: &mut Found,
) -> Option<()> {
    let counted = |hand: Option<Hand<'_>>| match side {
        Side::Upper => set(count, graph, reading, hand),
        Side::Lower => set(count, graph, (reading.1, reading.0), hand.map(flip)),
    };
    let mut each: Vec<(Option<Member>, Files)> = Vec::new();
    match subject {
        None => each.push((None, counted(None)?)),
        Some(subject) => {
            for hand in in_hand(subject, graph, reading)? {
                each.push((Some(hand.member.clone()), counted(Some(hand.hand()))?));
            }
        }
    }
    for (member, files) in each {
        let number = files.len();
        let proof = match side {
            Side::Upper => (number > limit).then(|| Proof::Over {
                count: number,
                counted: files.into_iter().collect(),
            }),
            Side::Lower => (number < limit).then(|| Proof::Under {
                count: number,
                lacks: limit - number,
            }),
        };
        if let Some(proof) = proof {
            found.insert(
                Identity::Bound {
                    rule: id.to_owned(),
                    side,
                    member,
                },
                proof,
            );
        }
    }
    Some(())
}

/// Returns what `reading` of `graph` finds of `rule`, from the page's table
/// of breaches and proofs; `None` where a member is named with none in hand.
fn read(rule: &Rule, graph: &Graph, reading: Reading<'_>) -> Option<Found> {
    let mut found = Found::new();
    let found_all = match &rule.form {
        Form::Forbid { subject, to } => {
            forbidden(&rule.id, (subject, to), graph, reading, &mut found)
        }
        Form::Acyclic { subject } => cyclic(&rule.id, subject, graph, reading, &mut found),
        Form::Bound {
            subject,
            count,
            side,
            limit,
        } => bounded(
            &rule.id,
            (subject.as_ref(), count, *side, *limit),
            graph,
            reading,
            &mut found,
        ),
    };
    found_all?;
    Some(found)
}

/// Returns the two readings of `graph`: what the strict reading finds, then
/// what the lenient reading finds.
fn readings(rule: &Rule, graph: &Graph) -> Option<(Found, Found)> {
    let (possible, certain) = (
        graph.view(Certainty::Possible),
        graph.view(Certainty::Certain),
    );
    Some((
        read(rule, graph, (&possible, &certain))?,
        read(rule, graph, (&certain, &possible))?,
    ))
}

/// Returns the judgment that the page defines from a graph's two readings:
/// every breach of the strict reading, certain where the lenient reading
/// finds it, with that reading's proof, and the verdict of 5.2.
fn judged((strict, lenient): &(Found, Found)) -> Judgment {
    let verdict = if !lenient.is_empty() {
        Verdict::Broken
    } else if strict.is_empty() {
        Verdict::Kept
    } else {
        Verdict::PossiblyBroken
    };
    let breaches = strict
        .iter()
        .map(|(identity, proof)| match lenient.get(identity) {
            Some(certain) => Breach {
                identity: identity.clone(),
                proof: certain.clone(),
                certainty: Certainty::Certain,
            },
            None => Breach {
                identity: identity.clone(),
                proof: proof.clone(),
                certainty: Certainty::Possible,
            },
        })
        .collect();
    Judgment { verdict, breaches }
}

/// Returns each breach of the head's judgment `head` with the state that
/// section 7 defines, against the base's breaches on the same reading, of
/// the base's two readings `base`.
fn compared((strict, lenient): &(Found, Found), head: Judgment) -> Vec<(Breach, State)> {
    let states = head.breaches.into_iter().map(|breach| {
        let same = if breach.certainty == Certainty::Certain {
            lenient
        } else {
            strict
        };
        let state = match (same.get(&breach.identity), &breach.proof, &breach.identity) {
            (None, _, _) => State::New,
            (
                Some(Proof::Over { count: then, .. }),
                Proof::Over { count: now, .. },
                Identity::Bound {
                    side: Side::Upper, ..
                },
            ) if now > then => State::New,
            (Some(_), _, _) => State::Owed,
        };
        (breach, state)
    });
    states.collect()
}

/// Holds an implementation's lists to the page's definitions read by brute
/// force: a rule of `strategy::rule` on a graph of two to six files, every
/// size that `strategy::graph` draws, with
/// certain and possible edges, a head changed from it, the judgment of each
/// and the comparison equal to what the definitions give, each graph read
/// once on each reading. A case meets the premise where the definitions
/// list a breach, and could fail where the graph holds a possible edge.
pub(super) fn lists_the_breaches_that_the_pages_define(
    implementation: &dyn Implementation,
    random: &mut Random,
) -> Result<Case, String> {
    let base = graph(random, Mix::Mixed);
    let head = crate::laws::changed(random, &base);
    let rule = rule(random, &base);
    let read = |graph| readings(&rule, graph).ok_or("the definitions refused a well-made rule");
    let (on_base, on_head) = (read(&base)?, read(&head)?);
    let mut listed = false;
    for (graph, found) in [(&base, &on_base), (&head, &on_head)] {
        let defined = judged(found);
        let answered = implementation
            .judge(graph, &rule)
            .map_err(|_| "the implementation refused a well-made rule")?;
        if answered != defined {
            return Err(format!(
                "rules 3.2, 5.2, 5.3 and 5.6: {rule:?} on {graph:?}: {answered:?} where the pages define {defined:?}"
            ));
        }
        listed |= !defined.breaches.is_empty();
    }
    let defined_states = compared(&on_base, judged(&on_head));
    let answered_states = implementation
        .compare(&rule, &base, &head)
        .map_err(|_| "the implementation refused a well-made rule")?;
    if answered_states != defined_states {
        return Err(format!(
            "rules section 7: {rule:?}, {base:?} to {head:?}: {answered_states:?} where the pages define {defined_states:?}"
        ));
    }
    let possible = base.view(Certainty::Possible) != base.view(Certainty::Certain);
    Ok(if !listed {
        Case::VACUOUS
    } else if possible {
        Case::TELLING
    } else {
        Case::MET
    })
}
