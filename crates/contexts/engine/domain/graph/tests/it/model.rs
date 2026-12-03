// SPDX-License-Identifier: MIT OR Apache-2.0
//! The frozen graph held equal to the reference model on drawn graphs, and its bytes held the same whatever order the content is given in.

use std::collections::{BTreeMap, BTreeSet};

use fastrand::Rng;
use model::{Followed, Point};
use ordy_graph::{Certainty, FileId, Given, Graph, Head, Kind, Loads, MechanismId, Snapshot};

use crate::drawn::{Content, LABELS, content};

/// How many graphs each test draws, from the seeds 0 up to this.
const SEEDS: u64 = 300;

/// Which edges of a file are read.
#[derive(Clone, Copy)]
enum Read {
    /// Those that go from it.
    From,
    /// Those that go to it.
    To,
}

/// Returns the edges that `graph` holds, read at each of its files in the
/// way that `read` says, each as an edge of the model; none where the
/// graph gives an id that it does not read back.
fn edges(graph: &Graph<'_, Head>, read: Read) -> Option<Vec<model::Edge>> {
    let mut edges = Vec::new();
    for file in graph.files() {
        let at_file = match read {
            Read::From => graph.edges_from(file),
            Read::To => graph.edges_to(file),
        };
        for edge in at_file {
            let certainty = match edge.certainty {
                Certainty::Certain => model::Certainty::Certain,
                Certainty::Possible => model::Certainty::Possible,
            };
            let loads = match edge.loads {
                Loads::AtImport => model::Loads::AtImport,
                Loads::Later => model::Loads::Later,
                Loads::ForTypes => model::Loads::ForTypes,
            };
            edges.push(model::Edge::known(
                graph.path(edge.from)?,
                graph.path(edge.to)?,
                certainty,
                loads,
                graph.label(edge.mechanism)?,
            ));
        }
    }
    Some(edges)
}

/// Returns `graph` read back into the model's types: its files in its
/// order, the edges that go from each, its units and its test files; none
/// where the graph gives an id that it does not read back, or what it
/// holds makes no graph for the model.
fn read_back(graph: &Graph<'_, Head>) -> Option<model::Graph> {
    let path = |file| graph.path(file).map(str::to_owned);
    let files: Vec<String> = graph.files().map(path).collect::<Option<_>>()?;
    let tests = graph
        .files()
        .filter(|file| graph.kind(*file) == Some(Kind::Test));
    let tests: Vec<String> = tests.map(path).collect::<Option<_>>()?;
    let units = graph.units().map(|unit| {
        Some(model::Unit {
            name: graph.unit_name(unit)?.to_owned(),
            files: graph.unit_files(unit).map(path).collect::<Option<_>>()?,
        })
    });
    let units: Vec<model::Unit> = units.collect::<Option<_>>()?;
    let back = model::Graph::new(files, edges(graph, Read::From)?, units).ok()?;
    back.with_tests(tests).ok()
}

/// Returns what the page's statement on an edge given twice makes of
/// `edges`: one edge for each two files, hop word and mechanism, certain
/// where any of those given is certain.
fn once(edges: &[model::Edge]) -> BTreeSet<model::Edge> {
    let mut certain: BTreeMap<_, model::Certainty> = BTreeMap::new();
    for edge in edges {
        let key = (
            edge.from.clone(),
            edge.to.clone(),
            edge.loads,
            edge.mechanism.clone(),
        );
        let held = certain.entry(key).or_insert(edge.certainty);
        if edge.certainty == model::Certainty::Certain {
            *held = model::Certainty::Certain;
        }
    }
    certain
        .into_iter()
        .map(|((from, to, loads, mechanism), certainty)| {
            model::Edge::known(&from, &to, certainty, loads, &mechanism)
        })
        .collect()
}

/// The three points, in their order.
const POINTS: [Point; 3] = [Point::AtImport, Point::Loaded, Point::Mentioned];

/// The two certainties.
const CERTAINTIES: [model::Certainty; 2] = [model::Certainty::Certain, model::Certainty::Possible];

/// Returns every reading of a graph's loads that the test compares: each
/// of the two certainties, up to each of the three points, of every
/// mechanism, of each of the four labels alone, and of the first two
/// together.
fn readings() -> Vec<(model::Certainty, Followed)> {
    let mut readings = Vec::new();
    for certainty in CERTAINTIES {
        for point in POINTS {
            readings.push((certainty, Followed::up_to(point)));
            for label in LABELS {
                readings.push((certainty, Followed::naming(point, &[label])));
            }
            readings.push((certainty, Followed::naming(point, &LABELS[..2])));
        }
    }
    readings
}

/// What is said of one file beside its edges: its path, whether it is a
/// test file, the name of its unit and its module name.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Said {
    /// The file's path.
    path: String,
    /// Whether it is a test file.
    test: bool,
    /// The name of its unit.
    unit: Option<String>,
    /// Its module name.
    module: Option<String>,
}

/// Returns what the frozen graph `graph` says of each file, in its order;
/// none where the graph gives an id that it does not read back.
fn answered(graph: &Graph<'_, Head>) -> Option<Vec<Said>> {
    let mut files = Vec::new();
    for file in graph.files() {
        let unit = graph.unit_of(file).and_then(|unit| graph.unit_name(unit));
        files.push(Said {
            path: graph.path(file)?.to_owned(),
            test: graph.kind(file)? == Kind::Test,
            unit: unit.map(str::to_owned),
            module: graph.module(file).map(str::to_owned),
        });
    }
    Some(files)
}

/// Returns what was drawn for each file of `content`, in the order of
/// their paths.
fn drawn(content: &Content) -> Vec<Said> {
    let mut files: Vec<Said> = content
        .files
        .iter()
        .map(|(path, test)| {
            let unit = content.units.iter().find(|(_, files)| files.contains(path));
            let module = content.modules.iter().find(|(named, _)| named == path);
            Said {
                path: path.clone(),
                test: *test,
                unit: unit.map(|(name, _)| name.clone()),
                module: module.map(|(_, module)| module.clone()),
            }
        })
        .collect();
    files.sort();
    files
}

/// The frozen graph answers as the reference model does on drawn graphs.
///
/// Scenario: 300 graphs are drawn from the seeds 0 to 299 by `content`, of 1 to 10 files, up to 24 edges, some given twice, up to 3 units and some module names. Each is given to the reference model as it was drawn, and to a builder in a shuffled order; the snapshot's bytes are copied, as a file would hold them, and opened; and the opened graph is read back into the model's types.
///
/// Expected behavior:
/// - the opened graph's files are the model's set of files, in the order of their paths;
/// - under each certainty, up to each point, and of every mechanism, each label alone and two labels together, the opened graph read back holds the edges that the model's graph holds;
/// - under each certainty and up to each point, the opened graph read back names what the model's graph names: its edges by an import statement;
/// - the test files read back are the model's test files, and the source files its source files;
/// - the edges that go from each file are, with their manner, the edges drawn, each once and certain where any giving of it was certain; and the edges that go to each file are the same edges;
/// - the units read back have the model's names, and each the model's files;
/// - each file has the kind, the unit and the module name that was drawn for it, and each further dotted name drawn to give something resolves to itself, with no part dropped, and gives what was drawn for it.
#[test]
fn the_frozen_graph_answers_as_the_reference_model_does_on_drawn_graphs() {
    for seed in 0..SEEDS {
        let mut rng = Rng::with_seed(seed);
        let content = content(&mut rng);
        let model = content.modelled().unwrap();
        let order = content.order(&mut rng);
        let kept = content.frozen(&order, &mut rng).unwrap().into_bytes();

        let snapshot = Snapshot::open(kept).unwrap();
        let graph: Graph<'_, Head> = Graph::of(&snapshot);
        let back = read_back(&graph).unwrap();

        let paths: Vec<String> = back.files().to_vec();
        assert_eq!(
            paths,
            model.file_set().into_iter().collect::<Vec<_>>(),
            "seed {seed}"
        );
        for (certainty, followed) in readings() {
            assert_eq!(
                back.followed(certainty, &followed),
                model.followed(certainty, &followed),
                "seed {seed}: {certainty:?}, {followed:?}"
            );
        }
        for (certainty, point) in CERTAINTIES.into_iter().flat_map(|c| POINTS.map(|p| (c, p))) {
            let named = model.named(certainty, point);
            assert_eq!(
                back.named(certainty, point),
                named,
                "seed {seed}: {certainty:?}, {point:?}"
            );
        }
        for kind in [model::Kind::Test, model::Kind::Source] {
            assert_eq!(
                back.files_of(kind),
                model.files_of(kind),
                "seed {seed}: {kind:?}"
            );
        }
        let outward = edges(&graph, Read::From).unwrap();
        let inward = edges(&graph, Read::To).unwrap();
        let expected = once(model.edges());
        assert_eq!(outward.len(), expected.len(), "seed {seed}");
        assert_eq!(
            outward.iter().cloned().collect::<BTreeSet<_>>(),
            expected,
            "seed {seed}"
        );
        assert_eq!(inward.len(), expected.len(), "seed {seed}");
        assert_eq!(
            inward.into_iter().collect::<BTreeSet<_>>(),
            expected,
            "seed {seed}"
        );
        let names = |graph: &model::Graph| -> BTreeSet<String> {
            graph.units().iter().map(|unit| unit.name.clone()).collect()
        };
        assert_eq!(names(&back), names(&model), "seed {seed}");
        for name in names(&model) {
            assert_eq!(
                back.unit_files(&name),
                model.unit_files(&name),
                "seed {seed}: {name}"
            );
        }
        assert_eq!(answered(&graph).unwrap(), drawn(&content), "seed {seed}");
        for (name, path) in &content.given {
            let resolved = graph.resolve(name).unwrap();
            let expected = path.as_ref().map_or(Given::Package, |path| {
                Given::File(graph.file(path).unwrap())
            });
            assert_eq!(resolved.module(), name, "seed {seed}");
            assert_eq!(resolved.dropped(), 0, "seed {seed}: {name}");
            assert_eq!(resolved.given(), expected, "seed {seed}: {name}");
        }
    }
}

/// An edge's manner as the edge rows stand by it: its mechanism, its hop word and its certainty.
type Manner = (MechanismId<Head>, Loads, Certainty);

/// An edge as it stands among the edge rows: its manner, its line, 0 for none, and its file at the other end.
type Placed = (Manner, u32, FileId<Head>);

/// Returns the edge rows of `graph`, each its file, its manner and its line, with its target set, the files that its edges go to, rising; each row as the edges from its file stand, by its manner and then its line.
fn edge_rows(graph: &Graph<'_, Head>) -> Vec<(FileId<Head>, Placed, Vec<FileId<Head>>)> {
    let mut rows = Vec::new();
    for from in graph.files() {
        let mut by_row: BTreeMap<(Manner, u32), Vec<FileId<Head>>> = BTreeMap::new();
        for edge in graph.edges_from(from) {
            let line = graph.line(edge).map_or(0, std::num::NonZeroU32::get);
            let manner = (edge.mechanism, edge.loads, edge.certainty);
            by_row.entry((manner, line)).or_default().push(edge.to);
        }
        for ((manner, line), mut targets) in by_row {
            targets.sort_unstable();
            rows.push((from, (manner, line, from), targets));
        }
    }
    rows
}

/// The edges at each file of a drawn graph stand in the order of the edge rows.
///
/// Scenario: 300 graphs are drawn from the seeds 0 to 299 by `content`, each given to a builder in a shuffled order and frozen; the edges that go from each file, and those that go to it, are read, and the edge rows and their target sets are put together from the edges that go from each file, as the layout states them.
///
/// Expected behavior:
/// - the edges that go from each file rise by their manner, its mechanism, then its hop word, then its certainty; then their line, none first; then the file that they go to, each greater than the one before it;
/// - the edges that go to each file stand first by the edge rows into it alone, then by the target set of two files or more that holds the file, the target sets in the order of their files, and the edge rows that go to it; the edge rows of each by their file, their manner and their line, as the edge rows put together from the edges from each file give them.
#[test]
fn the_edges_at_each_file_of_a_drawn_graph_stand_in_the_order_of_the_edge_rows() {
    for seed in 0..SEEDS {
        let mut rng = Rng::with_seed(seed);
        let content = content(&mut rng);
        let order = content.order(&mut rng);
        let snapshot = content.frozen(&order, &mut rng).unwrap();

        let graph: Graph<'_, Head> = Graph::of(&snapshot);

        let rows = edge_rows(&graph);
        let targets: BTreeSet<&Vec<FileId<Head>>> = rows.iter().map(|(_, _, set)| set).collect();
        for file in graph.files() {
            let placed: Vec<Placed> = graph
                .edges_from(file)
                .map(|edge| {
                    let line = graph.line(edge).map_or(0, std::num::NonZeroU32::get);
                    ((edge.mechanism, edge.loads, edge.certainty), line, edge.to)
                })
                .collect();
            assert!(
                placed.is_sorted_by(|before, after| before < after),
                "seed {seed}"
            );
            let alone = vec![file];
            let into_sets = targets
                .iter()
                .filter(|set| set.len() > 1 && set.binary_search(&file).is_ok());
            let expected: Vec<(FileId<Head>, Manner)> = std::iter::once(&&alone)
                .chain(into_sets)
                .flat_map(|set| {
                    rows.iter()
                        .filter(move |(_, _, into)| into == *set)
                        .map(|(from, (manner, _, _), _)| (*from, *manner))
                })
                .collect();
            let read: Vec<_> = graph
                .edges_to(file)
                .map(|edge| (edge.from, (edge.mechanism, edge.loads, edge.certainty)))
                .collect();
            assert_eq!(read, expected, "seed {seed}");
        }
    }
}

/// The same content gives the same bytes whatever order it is given in.
///
/// Scenario: 300 graphs are drawn from the seeds 0 to 299 by `content`; each is given to two builders in two shuffled orders, drawn one after the other, with a third of its files and of its edges given a second time and each unit's files shuffled, and both are frozen.
///
/// Expected behavior:
/// - the two snapshots of each graph are the same bytes;
/// - the two orders differ for more than half of the graphs, so the bytes were not the same for want of another order.
#[test]
fn the_same_content_gives_the_same_bytes_whatever_order_it_is_given_in() {
    let mut differing = 0;

    for seed in 0..SEEDS {
        let mut rng = Rng::with_seed(seed);
        let content = content(&mut rng);
        let (first, second) = (content.order(&mut rng), content.order(&mut rng));

        let one = content.frozen(&first, &mut rng).unwrap();
        let other = content.frozen(&second, &mut rng).unwrap();

        assert_eq!(one.as_bytes(), other.as_bytes(), "seed {seed}");
        differing += u64::from(first != second);
    }

    assert!(
        differing > SEEDS / 2,
        "{differing} of {SEEDS} orders differ"
    );
}
