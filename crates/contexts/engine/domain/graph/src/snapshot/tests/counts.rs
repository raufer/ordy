// SPDX-License-Identifier: MIT OR Apache-2.0
//! What opening the edge rows costs, counted: the files that the check of each edge's one edge row marks, the bits that it allocates and nothing else, and the edges by their target and into each package, derived once and only when asked.

use std::collections::{BTreeMap, BTreeSet};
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
/// as many edge rows, each into one file, which it holds itself.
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
/// Scenario: snapshots of one file with 256, 512 and 1,024 edges into as many files, of one mechanism and one hop word, each on its own line, so that the file's edge rows are one run of that many edge rows, each into one file, are opened, and the files that the check of each edge's one edge row marks are counted.
///
/// Expected behavior:
/// - the snapshots keep no target set: each edge row holds its one file;
/// - each edge row's file is marked once: 256, 512 and 1,024 marks, as many as the run's edge rows, and not their square;
/// - the snapshot's bytes grow as the edge rows do.
#[test]
fn a_run_of_many_edge_rows_of_one_file_is_held_in_time_linear_in_its_edge_rows() {
    let mut marks = Vec::new();
    let mut sizes = Vec::new();
    for rows in [256, 512, 1_024] {
        let bytes = one_long_run(rows);
        sizes.push(bytes.len());
        let ((marked, _), snapshot) = opened(bytes);
        assert_eq!(length(&snapshot, Section::TargetOffsets), 4, "{rows}");
        assert_eq!(length(&snapshot, Section::TargetFiles), 0, "{rows}");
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

/// Opening allocates one bit for each target set or each file, whichever are more.
///
/// Scenario: the small graph, a run of 1,024 edge rows of one file, and 64 runs that share one target set are opened, and the bytes of bits that opening allocates are counted beside the files, which each take a byte of the kinds, and the target sets, which each take 4 bytes of the target sets' offsets.
///
/// Expected behavior:
/// - each allocates one bit for each target set or each file, whichever are more, in words of 8 bytes: 8 bytes for the small graph's 3 files and 1 target set, 136 for 1,025 files and no target set, and 24 for 192 files and 1 target set;
/// - so no more than one byte for each 8 bytes of the kinds or each 32 of the target sets' offsets, and one word more.
#[test]
fn opening_allocates_one_bit_for_each_target_set_or_each_file() {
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

/// Returns a snapshot of `files` files that each go, on line 1, to every
/// file of the first half of `shared` shared files, and on line 2 to every
/// file of the second half: each a run of two edge rows into the same two
/// target sets, the shape that makes opening cost most for its bytes.
fn runs_into_two_shared_halves(files: usize, shared: usize) -> Vec<u8> {
    let mut builder = Builder::default();
    for at in 0..shared {
        builder.file(&format!("shared/{at:03}.py"), Kind::Source);
    }
    for at in 0..files {
        let from = format!("from/{at:03}.py");
        builder.file(&from, Kind::Source);
        for into in 0..shared {
            let line = if into < shared / 2 { 1 } else { 2 };
            edge(&mut builder, &from, &format!("shared/{into:03}.py"), line);
        }
    }
    builder.freeze().unwrap().into_bytes()
}

/// Opening's worst shape costs the square of its bytes: many runs into the same two large target sets.
///
/// Scenario: snapshots of 32, 64 and 128 files that each go to as many shared files, the first half on line 1 and the second on line 2, so that each file's edges are a run of two edge rows into the same two target sets of half the shared files, are opened; the files marked are counted beside the graph's edges and the snapshot's bytes.
///
/// Expected behavior:
/// - each run's files are marked once: 32 × 32, 64 × 64 and 128 × 128 marks, 1,024, 4,096 and 16,384, exactly the graph's edges;
/// - the bytes grow as the files do, less than threefold at each doubling, while the marks grow fourfold.
#[test]
fn opening_s_worst_shape_costs_the_square_of_its_bytes_as_many_marks_as_its_edges() {
    let mut marks = Vec::new();
    let mut sizes = Vec::new();
    for files in [32, 64, 128] {
        let bytes = runs_into_two_shared_halves(files, files);
        sizes.push(bytes.len());
        let ((marked, _), snapshot) = opened(bytes);
        let graph: Graph<'_, Head> = Graph::of(&snapshot);
        assert_eq!(marked, graph.edge_count(), "{files} files");
        marks.push(marked);
    }

    assert_eq!(marks, [32 * 32, 64 * 64, 128 * 128]);
    assert!(sizes[2] < 3 * sizes[1] && sizes[1] < 3 * sizes[0]);
}

/// The labels that drawn edges are known by.
const LABELS: [&str; 2] = ["import statement", "parent package"];

/// Returns a graph drawn from `seed`: two to twelve files, and up to five
/// groups of edges from each, each into one to six drawn files, of a drawn
/// certainty, hop word, label and line or none.
fn drawn(seed: u64) -> Vec<u8> {
    let mut draws = fastrand::Rng::with_seed(seed);
    let files = draws.usize(2..=12);
    let path = |at: usize| format!("f{at:02}.py");
    let mut builder = Builder::default();
    for at in 0..files {
        builder.file(&path(at), Kind::Source);
    }
    for from in 0..files {
        for _ in 0..draws.usize(0..=5) {
            let count = draws.usize(1..=6);
            let into: Vec<String> = (0..count).map(|_| path(draws.usize(0..files))).collect();
            let into: Vec<&str> = into.iter().map(String::as_str).collect();
            let certainty = if draws.bool() {
                Certainty::Certain
            } else {
                Certainty::Possible
            };
            let loads = [Loads::AtImport, Loads::Later, Loads::ForTypes][draws.usize(0..3)];
            let line = NonZeroU32::new(draws.u32(0..4));
            let label = LABELS[draws.usize(0..2)];
            builder.edges(&path(from), &into, certainty, loads, label, line);
        }
    }
    builder.freeze().unwrap().into_bytes()
}

/// Returns the edges of `graph` that opening marks, counted from its edges
/// alone: for each file, its edges of one mechanism and one hop word where
/// they hold more than one certainty and line, so more than one edge row.
fn edges_of_runs(graph: &Graph<'_, Head>) -> usize {
    /// A file's edges of one mechanism and one hop word.
    type Run = (u32, Loads);
    /// The certainty and the line of each edge row of a run.
    type Rows = BTreeSet<(Certainty, Option<NonZeroU32>)>;
    let mut marked = 0;
    for file in graph.files() {
        let mut runs: BTreeMap<Run, Rows> = BTreeMap::new();
        let mut edges: BTreeMap<Run, usize> = BTreeMap::new();
        for edge in graph.edges_from(file) {
            let run = (edge.mechanism.index(), edge.loads);
            let row = (edge.certainty, graph.line(edge));
            runs.entry(run).or_default().insert(row);
            *edges.entry(run).or_default() += 1;
        }
        for (run, rows) in runs {
            if rows.len() > 1 {
                marked += edges.get(&run).copied().unwrap_or_default();
            }
        }
    }
    marked
}

/// On drawn graphs, opening marks exactly the edges of the runs of more than one edge row.
///
/// Scenario: 300 graphs are drawn, from the seeds 0 to 299, of two to twelve files and up to five groups of edges from each into one to six drawn files, of drawn certainties, hop words, labels and lines, so that edge rows into one file and into target sets mix, and runs of one edge row and of several; each is frozen and opened, and the files marked are counted beside the edges of its runs of more than one edge row, which the graph's edges, their certainties and their lines alone give.
///
/// Expected behavior:
/// - each opens, and marks as many files as its runs of more than one edge row hold edges;
/// - the drawn graphs mark some files in all, so that runs of several edge rows were drawn.
#[test]
fn on_drawn_graphs_opening_marks_exactly_the_edges_of_the_runs_of_several_edge_rows() {
    let mut total = 0;
    for seed in 0..300 {
        let ((marked, _), snapshot) = opened(drawn(seed));
        let graph: Graph<'_, Head> = Graph::of(&snapshot);
        assert_eq!(marked, edges_of_runs(&graph), "seed {seed}");
        total += marked;
    }

    assert!(total > 300, "{total}");
}

/// The files that opening runs, which name no type that owns memory.
const OPENING: [(&str, &str); 5] = [
    ("open.rs", include_str!("../open.rs")),
    ("check.rs", include_str!("../check.rs")),
    ("rows.rs", include_str!("../rows.rs")),
    ("names.rs", include_str!("../names.rs")),
    ("read.rs", include_str!("../read.rs")),
];

/// The names of the types that own memory, and of the macros and the
/// methods that allocate it.
const OWNING: [&str; 22] = [
    "Vec",
    "vec",
    "Box",
    "String",
    "format",
    "Rc",
    "Arc",
    "HashMap",
    "HashSet",
    "BTreeMap",
    "BTreeSet",
    "BinaryHeap",
    "VecDeque",
    "LinkedList",
    "Cow",
    "to_vec",
    "to_owned",
    "to_string",
    "collect",
    "with_capacity",
    "push",
    "extend",
];

/// Opening allocates nothing but its bits: the files that it runs name no type that owns memory.
///
/// Scenario: the text of each file that opening runs, `open.rs`, `check.rs`, `rows.rs`, `names.rs` and `read.rs`, is cut into its words, and each is looked up among the names of the types that own memory and of the macros and methods that allocate it, written out here; and `Bits::of`, the bits of `bits.rs`, is looked for.
///
/// Expected behavior:
/// - no file names any of them;
/// - `Bits::of` is called once, in `rows.rs`: the one list that opening allocates.
#[test]
fn opening_allocates_nothing_but_its_bits_as_its_files_name_no_type_that_owns_memory() {
    let mut named = Vec::new();
    for (file, text) in OPENING {
        let words = text.split(|letter: char| !(letter.is_alphanumeric() || letter == '_'));
        named.extend(
            words
                .filter(|word| OWNING.contains(word))
                .map(|word| (file, word)),
        );
    }
    let bits: Vec<_> = OPENING
        .iter()
        .map(|(file, text)| (*file, text.matches("Bits::of(").count()))
        .filter(|(_, count)| *count > 0)
        .collect();

    assert_eq!(named, []);
    assert_eq!(bits, [("rows.rs", 1)]);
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

    assert_eq!((from, to, again, cloned), (5, 5, 5, 5));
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
