// SPDX-License-Identifier: MIT OR Apache-2.0
//! The components of a view held equal, on drawn graphs, to the sets that the reference model's reach gives: two files are in one where each reaches the other.

use std::collections::BTreeSet;

use fastrand::Rng;
use ordy_graph::{Certainty, Followed, Graph, Head, Point, Snapshot, View};

use crate::drawn::content;

/// A reading of a graph: which of the two graphs, up to which point, and
/// the labels named.
type Reading = (Certainty, Point, &'static [&'static str]);

/// The sets of labels that the readings name: none, each of the four
/// alone, the first two together, and one that no drawn edge is known by.
const NAMED: [&[&str]; 7] = [
    &[],
    &["import statement"],
    &["parent package"],
    &["folded string"],
    &["discovery call"],
    &["import statement", "parent package"],
    &["no such label"],
];

/// Returns every reading that the tests compare: the certain graph and the
/// possible one, up to each of the three points, naming each set of labels.
fn readings() -> Vec<Reading> {
    let mut readings = Vec::new();
    for certainty in [Certainty::Certain, Certainty::Possible] {
        for point in [Point::AtImport, Point::Loaded, Point::Mentioned] {
            readings.extend(NAMED.iter().map(|named| (certainty, point, *named)));
        }
    }
    readings
}

/// Returns the components of `model` under `reading`, by the page's own
/// words and the model's reach: each file with every file that it reaches
/// and that reaches it, the sets in the order of their first paths, and
/// each set in the order of its paths.
fn expected(model: &model::Graph, (certainty, point, named): Reading) -> Vec<Vec<String>> {
    let certainty = match certainty {
        Certainty::Certain => model::Certainty::Certain,
        Certainty::Possible => model::Certainty::Possible,
    };
    let point = match point {
        Point::AtImport => model::Point::AtImport,
        Point::Loaded => model::Point::Loaded,
        Point::Mentioned => model::Point::Mentioned,
    };
    let edges = model.followed(certainty, &model::Followed::naming(point, named));
    let reach = |file: &String| model::graph::reach(&BTreeSet::from([file.clone()]), &edges);
    let mut placed = BTreeSet::new();
    let mut components = Vec::new();
    for file in model.file_set() {
        if placed.contains(&file) {
            continue;
        }
        let both: Vec<String> = reach(&file)
            .into_iter()
            .filter(|other| reach(other).contains(&file))
            .collect();
        placed.extend(both.iter().cloned());
        components.push(both);
    }
    components
}

/// Returns the view of `graph` under `reading`.
fn view<'bytes>(
    graph: &Graph<'bytes, Head>,
    (certainty, point, named): Reading,
) -> View<'bytes, Head> {
    graph.view(certainty, &Followed::naming(point, named))
}

/// Returns the components of `view`, each file by its path, as the view
/// lists them.
fn found(view: &View<'_, Head>) -> Vec<Vec<String>> {
    let path = |file: &_| view.graph().path(*file).unwrap_or_default().to_owned();
    view.components()
        .iter()
        .map(|files| files.iter().map(path).collect())
        .collect()
}

/// A view's components are the sets that the model's reach gives, on drawn graphs.
///
/// Scenario: 300 graphs are drawn from the seeds 0 to 299 by `content`, each given to the reference model as drawn and to a builder in a shuffled order, and its bytes opened. Under each of 42 readings, the certain graph and the possible one, up to each point, naming no label, each of four labels, two together, and a label of no edge, the view's components are read; and the model's graph is asked, for each file, which files it reaches that reach it, by the model's reach.
///
/// Expected behavior:
/// - under each reading, the view's components are the model's sets, in the same order and with the same files in the same order;
/// - of the 12,600 lists compared, at least 500 hold a component of two files or more, at least 50 one of four files or more, and at least 5,000 hold single files alone, so that each kind of answer is compared.
#[test]
fn a_view_s_components_are_the_sets_that_the_model_s_reach_gives_on_drawn_graphs() {
    let (mut joined, mut large, mut single) = (0, 0, 0);

    for seed in 0..300 {
        let mut rng = Rng::with_seed(seed);
        let content = content(&mut rng);
        let model = content.modelled().unwrap();
        let order = content.order(&mut rng);
        let kept = content.frozen(&order, &mut rng).unwrap().into_bytes();
        let snapshot = Snapshot::open(kept).unwrap();
        let graph: Graph<'_, Head> = Graph::of(&snapshot);

        for reading in readings() {
            let components = found(&view(&graph, reading));

            assert_eq!(
                components,
                expected(&model, reading),
                "seed {seed}: {reading:?}"
            );
            let largest = components.iter().map(Vec::len).max().unwrap_or(0);
            joined += u32::from(largest >= 2);
            large += u32::from(largest >= 4);
            single += u32::from(largest == 1);
        }
    }

    assert!(
        joined >= 500 && large >= 50 && single >= 5_000,
        "{joined}, {large}, {single}"
    );
}

/// The components of a view of the source files are the sets that the model's reach gives on its source files, and each test file alone.
///
/// Scenario: the same 300 drawn graphs, each with files of both kinds. Under each of the 42 readings, the components of the view of the source files alone are read; and the model's graph of its source files alone is asked, for each source file, which files it reaches that reach it.
///
/// Expected behavior:
/// - under each reading, the view's components that hold a source file are the model's sets, in the same order;
/// - every other component is one test file alone, and each test file of the graph is one of them.
#[test]
fn the_components_of_a_view_of_the_source_files_are_the_model_s_on_its_source_files() {
    for seed in 0..300 {
        let mut rng = Rng::with_seed(seed);
        let content = content(&mut rng);
        let model = content.modelled().unwrap();
        let order = content.order(&mut rng);
        let kept = content.frozen(&order, &mut rng).unwrap().into_bytes();
        let snapshot = Snapshot::open(kept).unwrap();
        let graph: Graph<'_, Head> = Graph::of(&snapshot);
        let tests: BTreeSet<String> = model.tests().iter().cloned().collect();

        for reading in readings() {
            let components = found(&view(&graph, reading).sources());

            let (alone, of_sources): (Vec<_>, Vec<_>) = components
                .into_iter()
                .partition(|files| files.iter().any(|file| tests.contains(file)));
            assert_eq!(
                of_sources,
                expected(&model.sources(), reading),
                "seed {seed}: {reading:?}"
            );
            let alone: Vec<String> = alone.into_iter().flatten().collect();
            let listed: Vec<String> = tests.iter().cloned().collect();
            assert_eq!(alone, listed, "seed {seed}: {reading:?}");
        }
    }
}
