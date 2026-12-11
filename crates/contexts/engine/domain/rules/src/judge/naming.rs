// SPDX-License-Identifier: MIT OR Apache-2.0
//! A forbid with `direct = true`, judged by one edge of an import statement: by the edges into its second set, where one set serves every member, so that a subject of many members costs what its second set's importers cost; and by the missing imports by which its members' files write a missing name of the second set (1.13, 1.14, 1.37 and 3.1 of `docs/spec/rules.md`).

use std::collections::{BTreeMap, BTreeSet};

use graph::{
    Certainty, Cut, Edge, External, ExternalId, FileId, Followed, Hop, IMPORT_STATEMENT, MissingAt,
    Point, Role, View,
};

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
    files
        .chain(packages)
        .chain(missing(asked, rule, reading, ask))
        .collect()
}

/// Returns the breaches of `rule`, as `ask` asks it, of missing names: each
/// member and missing name of its second set that a file of the member
/// writes up to the rule's point, by a missing import that `reading` reads
/// at a positive place, proved by the missing import that [`written`]
/// gives (1.37).
fn missing<R: Role>(
    asked: &Asked<'_, R>,
    rule: &Rule,
    reading: Reading,
    ask: &Ask<R>,
) -> Vec<(Identity, Proof<R>)> {
    let written = written(asked, ask, rule.followed.point(), reading.positive());
    written
        .into_iter()
        .filter_map(|((member, name), at)| {
            let held = ask.members.get(member)?;
            let identity = Identity::Forbid {
                rule: rule.id.clone(),
                member: held.member.clone(),
                reached: Forbidden::Missing(name.to_owned()),
            };
            Some((identity, Proof::Hop(Hop::Missing(at))))
        })
        .collect()
}

/// Returns, for each member of `ask` and each missing name of its second
/// set that a file of it writes at a hop word that `point` includes, by a
/// missing import that the graph of `certainty` holds, the missing import
/// by which it writes it: a certain one first, then, of the member's
/// files, the first by its path, and of its missing imports of the name
/// the first by its hop word (1.37). A missing name is reached by no edge,
/// so no cut holds one; nothing is asked where no second set holds one.
fn written<'bytes, R: Role>(
    asked: &Asked<'bytes, R>,
    ask: &Ask<R>,
    point: Point,
    certainty: Certainty,
) -> BTreeMap<(usize, &'bytes str), MissingAt<R>> {
    let graph = asked.graph();
    let names =
        |set: &graph::Set<R>| -> BTreeSet<String> { set.missing().map(str::to_owned).collect() };
    let wanted: Vec<BTreeSet<String>> = match &ask.target {
        Target::Static(set) => {
            let one = asked.get(*set).map_or_else(BTreeSet::new, names);
            vec![one; ask.members.len()]
        }
        Target::PerMember(sets) => sets.iter().map(names).collect(),
        Target::Members => Vec::new(),
    };
    let mut written: BTreeMap<(usize, &'bytes str), MissingAt<R>> = BTreeMap::new();
    for ((at, held), wanted) in ask.members.iter().enumerate().zip(&wanted) {
        if wanted.is_empty() {
            continue;
        }
        for file in &held.files {
            for import in graph.writing_from(*file) {
                let Some(name) = graph.written(import) else {
                    continue;
                };
                let held = import.certainty <= certainty;
                if held && point.includes(import.loads) && wanted.contains(name) {
                    let first = written.entry((at, name)).or_insert(import);
                    let order = |at: &MissingAt<R>| (at.certainty, at.from, at.loads);
                    if order(&import) < order(first) {
                        *first = import;
                    }
                }
            }
        }
    }
    written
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
