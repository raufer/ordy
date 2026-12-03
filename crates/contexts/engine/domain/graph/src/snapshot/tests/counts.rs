// SPDX-License-Identifier: MIT OR Apache-2.0
//! What opening the edge rows costs, counted: the files that the check of each edge's one edge row marks, the bits that it allocates, and the edges by their target and into each package, derived once and only when asked.

use std::num::NonZeroU32;

use super::super::entering::derived as entered;
use super::super::rows::counted;
use super::super::towards::derived;
use super::sample::frozen;
use crate::{Builder, Certainty, Graph, Head, Kind, Loads, Section, Snapshot};

/// The one label of the edges that these tests give.
const LABEL: &str = "import statement";

/// Returns what opening `bytes` costs: the files marked and the bytes of
/// bits allocated; and the snapshot.
fn opened(bytes: Vec<u8>) -> ((usize, usize), Snapshot) {
    let _ = counted();
    let snapshot = Snapshot::open(bytes).unwrap();
    (counted(), snapshot)
}

/// Returns the number of the section `section` of `snapshot` holds, in
/// bytes.
fn length(snapshot: &Snapshot, section: Section) -> usize {
    snapshot.sections().bytes(section).len()
}

/// Gives `builder` an edge from `from` to `to`, certain, at import, of the
/// one label, on `line`.
fn edge(builder: &mut Builder, from: &str, to: &str, line: u32) {
    builder.edge(
        from,
        to,
        Certainty::Certain,
        Loads::AtImport,
        LABEL,
        NonZeroU32::new(line),
    );
}

/// Returns a snapshot of one file whose `rows` edges, into as many files,
/// are of one mechanism and one hop word, each on its own line: one run of
/// as many edge rows, each to a target set of one file.
fn one_long_run(rows: u32) -> Vec<u8> {
    let mut builder = Builder::default();
    builder.file("from.py", Kind::Source);
    for row in 1..=rows {
        let to = format!("to{row:05}.py");
        builder.file(&to, Kind::Source);
        edge(&mut builder, "from.py", &to, row);
    }
    builder.freeze().unwrap().into_bytes()
}

/// Returns a snapshot of `files` files that each go, on line 1, to every
/// file of one shared target set of `shared` files, and, on line 2, to a file of
/// their own: each a run of two edge rows, the first of which goes to the one
/// target set that every run shares.
fn runs_sharing_a_target_set(files: usize, shared: usize) -> Vec<u8> {
    let mut builder = Builder::default();
    for at in 0..shared {
        builder.file(&format!("shared/{at:03}.py"), Kind::Source);
    }
    for at in 0..files {
        let (from, own) = (format!("from/{at:03}.py"), format!("own/{at:03}.py"));
        builder.file(&from, Kind::Source);
        builder.file(&own, Kind::Source);
        for into in 0..shared {
            edge(&mut builder, &from, &format!("shared/{into:03}.py"), 1);
        }
        edge(&mut builder, &from, &own, 2);
    }
    builder.freeze().unwrap().into_bytes()
}

/// A run of many edge rows of one file is held in time linear in its edge rows.
///
/// Scenario: snapshots of one file with 256, 512 and 1,024 edges into as many files, of one mechanism and one hop word, each on its own line, so that the file's edge rows are one run of that many edge rows, each to a target set of one file, are opened, and the files that the check of each edge's one edge row marks are counted.
///
/// Expected behavior:
/// - each file of the run's target sets is marked once: 256, 512 and 1,024 marks, as many as the run's edge rows, and not their square;
/// - the snapshot's bytes grow as the edge rows do.
#[test]
fn a_run_of_many_edge_rows_of_one_file_is_held_in_time_linear_in_its_edge_rows() {
    let mut marks = Vec::new();
    let mut sizes = Vec::new();
    for rows in [256, 512, 1_024] {
        let bytes = one_long_run(rows);
        sizes.push(bytes.len());
        let ((marked, _), _) = opened(bytes);
        marks.push(marked);
    }

    assert_eq!(marks, [256, 512, 1_024]);
    assert!(sizes[2] - sizes[1] < 3 * (sizes[1] - sizes[0]));
}

/// Runs that share one target set read it once each: opening costs the edges of the runs of more than one edge row, which the bytes alone do not bound.
///
/// Scenario: snapshots of 16, 32 and 64 files, each with a run of two edge rows of one mechanism and one hop word: one into a target set of as many shared files, which every run goes to and the snapshot keeps once, and one into a file of its own. Each is opened, and the files marked are counted beside the graph's edges and the snapshot's bytes.
///
/// Expected behavior:
/// - each run's files are marked once: 16 × 17, 32 × 33 and 64 × 65 marks, 272, 1,056 and 4,160, exactly the graph's edges;
/// - the bytes grow as the files do, while the marks grow as their square.
#[test]
fn runs_that_share_one_target_set_read_it_once_each_as_many_marks_as_their_edges() {
    let mut marks = Vec::new();
    let mut sizes = Vec::new();
    for files in [16, 32, 64] {
        let bytes = runs_sharing_a_target_set(files, files);
        sizes.push(bytes.len());
        let ((marked, _), snapshot) = opened(bytes);
        let graph: Graph<'_, Head> = Graph::of(&snapshot);
        assert_eq!(marked, graph.edge_count(), "{files} files");
        marks.push(marked);
    }

    assert_eq!(marks, [16 * 17, 32 * 33, 64 * 65]);
    assert!(sizes[2] < 3 * sizes[1] && sizes[1] < 3 * sizes[0]);
}

/// Opening allocates one bit for each target set or each file, whichever are more, and nothing else.
///
/// Scenario: the small graph, a run of 1,024 edge rows of one file, and 64 runs that share one target set are opened, and the bytes of bits that opening allocates are counted beside the files, which each take a byte of the kinds, and the target sets, which each take 4 bytes of the target sets' offsets.
///
/// Expected behavior:
/// - each allocates one bit for each target set or each file, whichever are more, in words of 8 bytes: 8 bytes for the small graph's 3 files and 2 target sets, 136 for 1,025 files and 1,024 target sets, and 24 for 192 files and 65 target sets;
/// - so no more than one byte for each 8 bytes of the kinds or each 32 of the target sets' offsets, and one word more.
#[test]
fn opening_allocates_one_bit_for_each_target_set_or_each_file_and_nothing_else() {
    let snapshots = [
        frozen().into_bytes(),
        one_long_run(1_024),
        runs_sharing_a_target_set(64, 64),
    ];

    let mut allocated = Vec::new();
    for bytes in snapshots {
        let ((_, bits), snapshot) = opened(bytes);
        let kinds = length(&snapshot, Section::Kinds);
        let sets = length(&snapshot, Section::TargetOffsets) / 4 - 1;
        assert_eq!(bits, kinds.max(sets).div_ceil(64) * 8);
        assert!(bits <= kinds / 8 + length(&snapshot, Section::TargetOffsets) / 32 + 8);
        allocated.push(bits);
    }

    assert_eq!(allocated, [8, 136, 24]);
}

/// The edges by their target are derived once, on the first ask that needs them, and not on opening.
///
/// Scenario: the small graph's bytes are opened, its edges from each file read, then its edges to each file read twice, and the snapshot cloned and its edges to a file read again; the times that the edges by their target were derived are counted after each step.
///
/// Expected behavior:
/// - opening and reading the edges from each file derive nothing;
/// - the first read of the edges to a file derives them once, and the second and the clone's read derive nothing more.
#[test]
fn the_edges_by_their_target_are_derived_once_on_the_first_ask() {
    let _ = derived();
    let ((_, _), snapshot) = opened(frozen().into_bytes());
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let mut steps = vec![derived()];

    let from: usize = graph
        .files()
        .map(|file| graph.edges_from(file).count())
        .sum();
    steps.push(derived());
    let to: usize = graph.files().map(|file| graph.edges_to(file).count()).sum();
    steps.push(derived());
    let again: usize = graph.files().map(|file| graph.edges_to(file).count()).sum();
    let clone = snapshot.clone();
    let of_clone: Graph<'_, Head> = Graph::of(&clone);
    let cloned: usize = of_clone
        .files()
        .map(|file| of_clone.edges_to(file).count())
        .sum();
    steps.push(derived());

    assert_eq!((from, to, again, cloned), (4, 4, 4, 4));
    assert_eq!(steps, [0, 0, 1, 0]);
}

/// The edges into each external package are derived once, on the first ask that needs them, and not on opening.
///
/// Scenario: the small graph's bytes are opened, its edges from each file into external packages read, then the edges into each package read twice, and the snapshot cloned and the edges into each package read again; the times that the edges into each package were derived are counted after each step.
///
/// Expected behavior:
/// - opening and reading the edges from each file derive nothing;
/// - the first read of the edges into a package derives them once, and gives `a.py` at import and `t.py` later into `httpx`, and `t.py` at import into `pytest`;
/// - the second read and the clone's derive nothing more, and give the same.
#[test]
fn the_edges_into_each_package_are_derived_once_on_the_first_ask() {
    let _ = entered();
    let ((_, _), snapshot) = opened(frozen().into_bytes());
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let mut steps = vec![entered()];

    let from: usize = graph
        .files()
        .map(|file| graph.externals_from(file).count())
        .sum();
    steps.push(entered());
    let into = |graph: &Graph<'_, Head>| -> Vec<(String, String, Loads)> {
        let mut into = Vec::new();
        for package in graph.externals() {
            for edge in graph.externals_to(package) {
                let path = graph.path(edge.from).unwrap().to_owned();
                let root = graph.import_root(edge.package).unwrap().to_owned();
                into.push((path, root, edge.loads));
            }
        }
        into
    };
    let first = into(&graph);
    steps.push(entered());
    let again = into(&graph);
    let clone = snapshot.clone();
    let cloned = into(&Graph::of(&clone));
    steps.push(entered());

    let expected: Vec<(String, String, Loads)> = [
        ("a.py", "httpx", Loads::AtImport),
        ("t.py", "httpx", Loads::Later),
        ("t.py", "pytest", Loads::AtImport),
    ]
    .map(|(path, root, loads)| (path.to_owned(), root.to_owned(), loads))
    .into();
    assert_eq!(from, 3);
    assert_eq!((&first, &again, &cloned), (&expected, &expected, &expected));
    assert_eq!(steps, [0, 0, 1, 0]);
}
