// SPDX-License-Identifier: MIT OR Apache-2.0
//! The profile of a frozen graph: its files of each kind, the roots it was read under with the stated roots dropped and the projects passed over, what its statements name outside it, its cycles at import of both certainties, and what the codebase as read did not read whole.

use graph::{Certainty, Followed, Graph, Head, IMPORT_STATEMENT, Kind, Point, Snapshot};
use ports::{Reading, Revision};

use super::link::Linked;
use super::read::AsRead;
use crate::profile::{
    Cycle, Dropped, Files, Imports, Passed, Profile, Root, Roots, Source, Unread, Why, counted,
};

/// Returns the cycles of `graph` read at `certainty`: the components of the source files, followed up to `at-import` and of the edges by an import statement alone, of two files or more (4.1 of `docs/spec/profile.md`).
fn cycles(graph: &Graph<'_, Head>, certainty: Certainty) -> Vec<Cycle> {
    let followed = Followed::naming(Point::AtImport, &[IMPORT_STATEMENT]);
    graph
        .view(certainty, &followed)
        .sources()
        .components()
        .iter()
        .filter_map(|component| {
            let paths = component.iter().filter_map(|file| graph.path(*file));
            Cycle::of(paths.map(str::to_owned))
        })
        .collect()
}

/// Returns the roots that `linked` found, in the engine's words: each with how it was found, each stated root dropped with the path of the file that states it, and each project passed over by the path of its file, with why, the words that say why a file is invalid as `read` keeps them.
fn roots(read: &AsRead, linked: &Linked) -> Roots {
    let used = linked
        .found
        .roots()
        .iter()
        .map(|root| Root {
            folder: root.folder.clone(),
            source: match &root.source {
                graph::Source::Given => Source::Given,
                graph::Source::Stated(file) => Source::Stated(file.clone()),
                graph::Source::Inferred => Source::Inferred,
            },
        })
        .collect();
    let passed = linked.found.passed().into_iter().filter_map(|passed| {
        let stated = read
            .projects
            .iter()
            .find(|project| project.folder == passed.project)?;
        let why = match (&passed.why, &stated.reading) {
            (graph::Why::Invalid, Reading::Invalid(detail)) => Why::Invalid(detail.clone()),
            (graph::Why::Invalid, _) => Why::Invalid(String::new()),
            (graph::Why::NotRead, _) => Why::Form,
        };
        Some(Passed {
            file: stated.file.clone(),
            why,
        })
    });
    let file = |project: &str| {
        read.projects
            .iter()
            .find(|stated| stated.folder == project)
            .map(|stated| stated.file.clone())
    };
    let dropped = linked.found.dropped().into_iter().filter_map(|dropped| {
        Some(Dropped {
            file: file(&dropped.project)?,
            judged: (dropped.judged != dropped.root).then_some(dropped.judged),
            folder: dropped.root,
        })
    });
    Roots::new(used, passed).with_dropped(dropped)
}

/// Returns the profile of the graph that `snapshot` holds, read at `revision` from the codebase `read`, with what `linked` found while it was linked.
///
/// Its cycles are those of the certain graph, and the cycles that only
/// possible edges close are the components of the possible graph that are
/// no cycle of the certain graph (4.10 of `docs/spec/profile.md`); what the
/// statements name outside the codebase is counted by statement, and the
/// missing imports by name too; and what was not read whole is the files
/// that are not admitted, those that are capped, and what the tree holds
/// and the codebase leaves out.
pub(crate) fn profiled(
    snapshot: &Snapshot,
    read: &AsRead,
    linked: &Linked,
    revision: Revision,
) -> Profile {
    let graph: Graph<'_, Head> = Graph::of(snapshot);
    let kinds: Vec<Kind> = graph.files().filter_map(|file| graph.kind(file)).collect();
    let of_kind = |kind: Kind| counted(kinds.iter().filter(|each| **each == kind).count());
    let files = Files {
        source: of_kind(Kind::Source),
        test: of_kind(Kind::Test),
    };
    let certain = cycles(&graph, Certainty::Certain);
    let possible: Vec<Cycle> = cycles(&graph, Certainty::Possible)
        .into_iter()
        .filter(|cycle| !certain.contains(cycle))
        .collect();
    let statements = &linked.statements;
    let imports = Imports::new(
        statements.external,
        statements.packages.clone(),
        statements.missing,
        counted(graph.missing_count()),
    );
    let unread =
        Unread::new(read.not_admitted(), read.capped()).with_left_out(read.left_out.clone());
    Profile::of(revision, files, certain, unread)
        .with_roots(roots(read, linked))
        .with_imports(imports)
        .with_possible(possible)
}
