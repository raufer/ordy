// SPDX-License-Identifier: MIT OR Apache-2.0
//! The laws of an overlay on drawn graphs and overlays: a frozen graph given back to a builder, an overlay that assumes nothing, an overlay against a freeze of the graph that it assumes, and against the reference model.

use std::collections::BTreeSet;

use fastrand::Rng;
use ordy_graph::{Graph, Head, Kind, Overlay, Snapshot};

use super::assumed::{
    assumed, given_whole, lined, model_edges, modelled, once, rebuilt, recomputed,
};
use crate::drawn::content;

/// How many graphs each test draws, from the seeds 0 up to this.
const SEEDS: u64 = 300;

/// How many overlays each test draws over each graph.
const OVERLAYS: usize = 4;

/// A frozen graph given back to a builder as it reads freezes to its own bytes.
///
/// Scenario: 300 graphs are drawn from the seeds 0 to 299 by `content`, each edge, edge into an external package and missing import with a line drawn or none, and frozen; each is read back whole, its files and kinds, its edges with their lines, its units, its module names, what each dotted name gives, its edges into external packages and its missing imports with their lines, given to a builder, and frozen again.
///
/// Expected behavior:
/// - each freeze again gives the graph's own bytes.
#[test]
fn a_frozen_graph_given_back_to_a_builder_freezes_to_its_own_bytes() {
    for seed in 0..SEEDS {
        let mut rng = Rng::with_seed(seed);
        let snapshot = lined(&content(&mut rng), &mut rng).unwrap();
        let graph: Graph<'_, Head> = Graph::of(&snapshot);

        let again = rebuilt(&graph, &BTreeSet::new(), &BTreeSet::new())
            .unwrap()
            .freeze()
            .unwrap();

        assert_eq!(again.as_bytes(), snapshot.as_bytes(), "seed {seed}");
    }
}

/// An overlay that assumes nothing writes the graph's own bytes.
///
/// Scenario: 300 graphs are drawn from the seeds 0 to 299 by `content`, with lines drawn, and frozen; each is overlaid by an overlay that assumes nothing.
///
/// Expected behavior:
/// - the overlay assumes nothing;
/// - each snapshot written is the graph's own bytes.
#[test]
fn an_overlay_that_assumes_nothing_writes_the_graph_s_own_bytes() {
    let nothing = Overlay::default();
    assert!(nothing.is_empty());
    for seed in 0..SEEDS {
        let mut rng = Rng::with_seed(seed);
        let snapshot = lined(&content(&mut rng), &mut rng).unwrap();
        let graph: Graph<'_, Head> = Graph::of(&snapshot);

        let overlaid = graph.overlaid(&nothing).unwrap();

        assert_eq!(overlaid.as_bytes(), snapshot.as_bytes(), "seed {seed}");
    }
}

/// An overlay writes, byte for byte, what a freeze writes of the graph that it assumes.
///
/// Scenario: 300 graphs are drawn from the seeds 0 to 299 by `content`, with lines drawn, and frozen; over each, 4 overlays are drawn by `assumed`, of cuts, imports added and files added, the paths added before, between and after the graph's. Each overlay is written, and the graph that it assumes is given again to a builder, less the edges cut, with the imports and the files added, and frozen.
///
/// Expected behavior:
/// - the snapshot that the overlay writes is the bytes of the freeze;
/// - the bytes open, as the same bytes.
#[test]
fn an_overlay_writes_what_a_freeze_of_the_graph_that_it_assumes_writes() {
    for seed in 0..SEEDS {
        let mut rng = Rng::with_seed(seed);
        let snapshot = lined(&content(&mut rng), &mut rng).unwrap();
        let graph: Graph<'_, Head> = Graph::of(&snapshot);
        for drawn in 0..OVERLAYS {
            let assumed = assumed(&graph, &mut rng);

            let overlaid = graph.overlaid(&assumed.overlay().unwrap()).unwrap();
            let frozen = recomputed(&graph, &assumed).unwrap();
            let opened = Snapshot::open(overlaid.as_bytes().to_vec()).unwrap();

            assert_eq!(
                overlaid.as_bytes(),
                frozen.as_bytes(),
                "seed {seed}, overlay {drawn}: {assumed:?}"
            );
            assert_eq!(opened, overlaid, "seed {seed}, overlay {drawn}");
        }
    }
}

/// An overlay that gives files' edges and edges into external packages whole writes, byte for byte, what a freeze of the graph that it assumes writes.
///
/// Scenario: 300 graphs are drawn from the seeds 0 to 299 by `content`, with lines drawn, and frozen; over each, 4 overlays are drawn by `given_whole`: those of `assumed`, with one or two files, the graph's or added, each given up to four edges whole, to the graph's files or to paths added, each with a certainty, a hop word, a label (one of the graph's, or one that sorts before or after them) and a line drawn; and at most one file given up to three edges into external packages whole, each into one of the graph's packages or one that sorts before or after them, with a hop word and a line drawn. Each overlay is written, and the graph that it assumes is given again to a builder, less the edges cut and every edge, or edge into an external package, of a file whose edges, or edges into them, are given whole, with those given, the imports and the files added, and frozen.
///
/// Expected behavior:
/// - the snapshot that the overlay writes is the bytes of the freeze;
/// - the bytes open, as the same bytes.
#[test]
fn an_overlay_that_gives_files_edges_whole_writes_what_a_freeze_writes() {
    for seed in 0..SEEDS {
        let mut rng = Rng::with_seed(seed);
        let snapshot = lined(&content(&mut rng), &mut rng).unwrap();
        let graph: Graph<'_, Head> = Graph::of(&snapshot);
        for drawn in 0..OVERLAYS {
            let assumed = given_whole(&graph, &mut rng);

            let overlaid = graph.overlaid(&assumed.overlay().unwrap()).unwrap();
            let frozen = recomputed(&graph, &assumed).unwrap();
            let opened = Snapshot::open(overlaid.as_bytes().to_vec()).unwrap();

            let at = format!("seed {seed}, overlay {drawn}: {assumed:?}");
            assert_eq!(overlaid.as_bytes(), frozen.as_bytes(), "{at}");
            assert_eq!(opened, overlaid, "{at}");
        }
    }
}

/// A graph overlaid holds the reference model's graph less the edges cut, with the imports and the files added.
///
/// Scenario: 300 graphs are drawn from the seeds 0 to 299 by `content`, with lines drawn, and frozen; over each, 4 overlays are drawn by `assumed`. The model's graph of what was drawn is taken less every edge between a pair cut, with each import added as an edge, certain, at import, by an import statement, and with each file added, a test file where the model reads its path as one; the overlay is written, and its graph read.
///
/// Expected behavior:
/// - the graph overlaid holds the model's files, in the order of their paths;
/// - its edges are the model's, each once and certain where any giving of it is certain;
/// - its test files are the model's test files.
#[test]
fn a_graph_overlaid_holds_the_model_s_graph_less_the_edges_cut_with_the_imports_and_files_added() {
    for seed in 0..SEEDS {
        let mut rng = Rng::with_seed(seed);
        let content = content(&mut rng);
        let snapshot = lined(&content, &mut rng).unwrap();
        let graph: Graph<'_, Head> = Graph::of(&snapshot);
        for drawn in 0..OVERLAYS {
            let assumed = assumed(&graph, &mut rng);
            let model = modelled(&content, &assumed, &assumed.added(&graph)).unwrap();

            let overlaid = graph.overlaid(&assumed.overlay().unwrap()).unwrap();
            let read: Graph<'_, Head> = Graph::of(&overlaid);
            let paths: Vec<String> = read
                .files()
                .map(|file| read.path(file).unwrap().to_owned())
                .collect();
            let tests: BTreeSet<String> = read
                .files()
                .filter(|file| read.kind(*file) == Some(Kind::Test))
                .map(|file| read.path(file).unwrap().to_owned())
                .collect();

            let at = format!("seed {seed}, overlay {drawn}: {assumed:?}");
            assert_eq!(
                paths,
                model.file_set().into_iter().collect::<Vec<_>>(),
                "{at}"
            );
            let edges = model_edges(&read).unwrap();
            let expected = once(model.edges());
            assert_eq!(edges.len(), expected.len(), "{at}");
            assert_eq!(edges.into_iter().collect::<BTreeSet<_>>(), expected, "{at}");
            assert_eq!(tests, model.files_of(model::Kind::Test), "{at}");
        }
    }
}
