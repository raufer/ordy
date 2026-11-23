// SPDX-License-Identifier: MIT OR Apache-2.0
//! The profile of a frozen graph: its files of each kind, its cycles at import, and what the codebase as read did not read.

use graph::{Certainty, Followed, Graph, Head, IMPORT_STATEMENT, Kind, Point, Snapshot};
use ports::Revision;

use super::read::AsRead;
use crate::profile::{Cycle, Files, Profile, Unread};

/// Returns the profile of the graph that `snapshot` holds, read at `revision` from the codebase `read`.
///
/// Its cycles are the components of the certain graph of the source files,
/// followed up to `at-import` and of the edges by an import statement
/// alone, of two files or more (4.1 of `docs/spec/profile.md`); what was
/// not read is the files that the grammar does not admit, those that are
/// capped, the graph's missing imports, what the tree holds and the
/// codebase leaves out, and each project's `pyproject.toml`, whose
/// statement of its roots is not read.
pub(crate) fn profiled(snapshot: &Snapshot, read: &AsRead, revision: Revision) -> Profile {
    let graph: Graph<'_, Head> = Graph::of(snapshot);
    let kinds: Vec<Kind> = graph.files().filter_map(|file| graph.kind(file)).collect();
    let of_kind = |kind: Kind| counted(kinds.iter().filter(|each| **each == kind).count());
    let files = Files {
        source: of_kind(Kind::Source),
        test: of_kind(Kind::Test),
    };
    let followed = Followed::naming(Point::AtImport, &[IMPORT_STATEMENT]);
    let components = graph
        .view(Certainty::Certain, &followed)
        .sources()
        .components();
    let cycles = components
        .iter()
        .filter_map(|component| {
            let paths = component.iter().filter_map(|file| graph.path(*file));
            Cycle::of(paths.map(str::to_owned))
        })
        .collect();
    let unread = Unread::new(
        read.not_admitted(),
        read.capped(),
        counted(graph.missing_count()),
    )
    .with_left_out(read.left_out.clone())
    .with_stated_roots(read.statements());
    Profile::of(revision, files, cycles, unread)
}

/// Returns `count` as a profile counts.
fn counted(count: usize) -> u64 {
    u64::try_from(count).unwrap_or(u64::MAX)
}
