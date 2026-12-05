// SPDX-License-Identifier: MIT OR Apache-2.0
//! A forbid with `direct = true`, judged by one edge of an import statement: by the edges into its second set, where one set serves every member, so that a subject of many members costs what its second set's importers cost (1.13, 1.14 and 3.1 of `docs/spec/rules.md`).

use std::collections::{BTreeMap, BTreeSet};

use graph::{Cut, Edge, External, ExternalId, FileId, Followed, Hop, IMPORT_STATEMENT, Role, View};

use super::Reading;
use super::asked::Asked;
use super::plan::{Ask, Target};
use crate::breach::{Forbidden, Identity, Proof};
use crate::rule::Rule;
use crate::verdict::Found;

/// Returns what `reading` finds of `rule`, a forbid with `direct = true`,
/// as `ask` says that it asks: each member and file of its second set that
/// a file of the member names by an edge of an import statement up to the
/// rule's point, on the graph of the reading's positive places within the
/// rule's universe, proved by the edge from the first of the member's files
/// that names it, the edge that comes first where several do; no edge that
/// `cut` holds names anything (1.35).
pub(super) fn found<R: Role>(
    asked: &Asked<'_, R>,
    rule: &Rule,
    reading: Reading,
    ask: &Ask<R>,
    cut: &Cut<R>,
) -> Found<R> {
    let followed = Followed::naming(rule.followed.point(), &[IMPORT_STATEMENT]);
    let view = asked
        .view(ask.universe, reading.positive(), &followed)
        .without(cut);
    let mut named: BTreeMap<(usize, FileId<R>), Edge<R>> = BTreeMap::new();
    let mut keep = |member: usize, edge: Edge<R>| {
        let first = named.entry((member, edge.to)).or_insert(edge);
        if order(&edge) < order(first) {
            *first = edge;
        }
    };
    let graph = asked.graph();
    match &ask.target {
        Target::Static(set) => {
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
    let files = named.into_iter().filter_map(|((member, file), edge)| {
        let held = ask.members.get(member)?;
        let identity = Identity::Forbid {
            rule: rule.id.clone(),
            member: held.member.clone(),
            reached: Forbidden::File(graph.path(file)?.to_owned()),
        };
        Some((identity, Proof::Hop(Hop::File(edge))))
    });
    let packages =
        packages(asked, &view, ask)
            .into_iter()
            .filter_map(|((member, package), edge)| {
                let held = ask.members.get(member)?;
                let identity = Identity::Forbid {
                    rule: rule.id.clone(),
                    member: held.member.clone(),
                    reached: Forbidden::Package(graph.external_name(package)?.to_owned()),
                };
                Some((identity, Proof::Hop(Hop::External(edge))))
            });
    files.chain(packages).collect()
}

/// Returns, for each member of `ask` and each external package of its
/// second set that a file of it names on `view`, the edge by which it names
/// it: of the member's files, the first by its path, and of its edges into
/// the package the first by its hop word (1.30; 2.26 and 3.11 of
/// `docs/spec/graph.md`). Nothing is asked where no second set holds a
/// package.
fn packages<R: Role>(
    asked: &Asked<'_, R>,
    view: &View<'_, R>,
    ask: &Ask<R>,
) -> BTreeMap<(usize, ExternalId<R>), External<R>> {
    let wanted: Vec<BTreeSet<ExternalId<R>>> = match &ask.target {
        Target::Static(set) => {
            let one: BTreeSet<ExternalId<R>> = asked
                .get(*set)
                .map_or_else(BTreeSet::new, |set| set.externals().collect());
            vec![one; ask.members.len()]
        }
        Target::PerMember(sets) => sets.iter().map(|set| set.externals().collect()).collect(),
        Target::Members => Vec::new(),
    };
    let mut named: BTreeMap<(usize, ExternalId<R>), External<R>> = BTreeMap::new();
    for ((at, held), wanted) in ask.members.iter().enumerate().zip(&wanted) {
        if wanted.is_empty() {
            continue;
        }
        for file in &held.files {
            for edge in view.externals_from(*file) {
                if wanted.contains(&edge.package) {
                    let first = named.entry((at, edge.package)).or_insert(edge);
                    if (edge.from, edge.loads) < (first.from, first.loads) {
                        *first = edge;
                    }
                }
            }
        }
    }
    named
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
