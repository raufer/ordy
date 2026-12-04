// SPDX-License-Identifier: MIT OR Apache-2.0
//! A forbid with `direct = true`, judged by one edge of an import statement: by the edges into its second set, where one set serves every member, so that a subject of many members costs what its second set's importers cost (1.13, 1.14 and 3.1 of `docs/spec/rules.md`).

use std::collections::BTreeMap;

use graph::{Edge, FileId, Followed, IMPORT_STATEMENT, Role};

use super::Reading;
use super::asked::Asked;
use super::plan::{Ask, Target};
use crate::breach::{Identity, Proof};
use crate::rule::Rule;
use crate::verdict::Found;

/// Returns what `reading` finds of `rule`, a forbid with `direct = true`,
/// as `ask` says that it asks: each member and file of its second set that
/// a file of the member names by an edge of an import statement up to the
/// rule's point, on the graph of the reading's positive places within the
/// rule's universe, proved by the edge from the first of the member's files
/// that names it, the edge that comes first where several do.
pub(super) fn found<R: Role>(
    asked: &Asked<'_, R>,
    rule: &Rule,
    reading: Reading,
    ask: &Ask<R>,
) -> Found<R> {
    let followed = Followed::naming(rule.followed.point(), &[IMPORT_STATEMENT]);
    let view = asked.view(ask.universe, reading.positive(), &followed);
    let mut named: BTreeMap<(usize, FileId<R>), Edge<R>> = BTreeMap::new();
    let mut keep = |member: usize, edge: Edge<R>| {
        let first = named.entry((member, edge.to)).or_insert(edge);
        if order(&edge) < order(first) {
            *first = edge;
        }
    };
    match &ask.target {
        Target::Static(set) => {
            let graph = asked.graph();
            let mut owner = vec![usize::MAX; graph.files().len()];
            for (at, held) in ask.members.iter().enumerate() {
                for file in &held.files {
                    if let Some(slot) = owner.get_mut(place(*file)) {
                        *slot = at;
                    }
                }
            }
            let to: Vec<FileId<R>> = asked
                .get(*set)
                .map_or_else(Vec::new, |set| set.files(graph).collect());
            for file in to {
                for edge in view.edges_to(file) {
                    if let Some(member) =
                        owner.get(place(edge.from)).filter(|at| **at != usize::MAX)
                    {
                        keep(*member, edge);
                    }
                }
            }
        }
        Target::PerMember(sets) => {
            let graph = asked.graph();
            for ((at, held), set) in ask.members.iter().enumerate().zip(sets) {
                for file in &held.files {
                    for edge in view.edges_from(*file) {
                        if set.holds_file(graph, edge.to) {
                            keep(at, edge);
                        }
                    }
                }
            }
        }
        Target::Members => {}
    }
    let graph = asked.graph();
    named
        .into_iter()
        .filter_map(|((member, file), edge)| {
            let held = ask.members.get(member)?;
            let identity = Identity::Forbid {
                rule: rule.id.clone(),
                member: held.member.clone(),
                reached: graph.path(file)?.to_owned(),
            };
            Some((identity, Proof::Hop(edge)))
        })
        .collect()
}

/// Returns what orders the edges of one member to one file: the file that
/// it goes from, by its path, then its hop word, then a certain edge before
/// a possible one, then its mechanism (3.1 of `docs/spec/rules.md`, 3.11 of
/// `docs/spec/graph.md`).
fn order<R: Role>(edge: &Edge<R>) -> impl Ord + use<R> {
    (edge.from, edge.loads, edge.certainty, edge.mechanism)
}

/// Returns the place of `file` in its graph's list of files.
fn place<R: Role>(file: FileId<R>) -> usize {
    usize::try_from(file.index()).unwrap_or(usize::MAX)
}
