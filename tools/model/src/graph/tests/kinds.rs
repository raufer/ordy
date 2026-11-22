// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of a file's kind and of what a file names, each against a statement of `docs/spec/graph.md`.

use crate::graph::{
    Certainty, Edge, Edges, Files, Graph, IMPORT_STATEMENT, Kind, Loads, Malformed, Unit,
    unit_graph,
};

use Certainty::{Certain, Possible};

/// Returns the pairs `pairs` as a set of edges.
fn pairs(pairs: &[(&str, &str)]) -> Edges {
    pairs
        .iter()
        .map(|&(from, to)| (from.to_owned(), to.to_owned()))
        .collect()
}

/// Returns the set of `files`.
fn set(files: &[&str]) -> Files {
    files.iter().map(|&file| file.to_owned()).collect()
}

/// A file is a source file unless the graph gives it as a test file, and a test file that is no file of the graph makes no graph.
///
/// Scenario: the graph of `a` and `b` is asked the kind of each, then given `b` as a test file and asked again, and its files of each kind; then given `c`, which it lacks, as a test file.
///
/// Expected behavior:
/// - with no test file given, `a` and `b` are source files and no file is a test file;
/// - with `b` given, `a` is a source file and `b` a test file, the source files `a` alone and the test files `b` alone;
/// - `c` given as a test file makes no graph, and `c` is named.
#[test]
fn a_file_is_a_source_file_unless_the_graph_gives_it_as_a_test_file() {
    let graph = Graph::new(
        ["a", "b"].map(str::to_owned).to_vec(),
        Vec::new(),
        Vec::new(),
    )
    .unwrap();

    let tested = graph.clone().with_tests(vec!["b".to_owned()]).unwrap();
    let stray = graph.clone().with_tests(vec!["c".to_owned()]);

    assert_eq!(
        (graph.kind("a"), graph.kind("b")),
        (Kind::Source, Kind::Source)
    );
    assert_eq!(graph.files_of(Kind::Test), Files::new());
    assert_eq!(
        (tested.kind("a"), tested.kind("b")),
        (Kind::Source, Kind::Test)
    );
    assert_eq!(
        (tested.files_of(Kind::Source), tested.files_of(Kind::Test)),
        (set(&["a"]), set(&["b"]))
    );
    assert_eq!(stray, Err(Malformed::Test("c".to_owned())));
}

/// The graph of a graph's source files holds no test file and no edge from or to one, and each unit keeps its source files.
///
/// Scenario: the files `a`, `b` and the test file `t`, the edges `a` to `t`, `t` to `b` and `a` to `b`, and the unit `u` holding `a` and `t`, are read as their source files alone.
///
/// Expected behavior:
/// - its files are `a` and `b`, and none is a test file;
/// - its one edge is `a` to `b`;
/// - its unit `u` holds `a` alone.
#[test]
fn the_graph_of_its_source_files_holds_no_test_file_and_no_edge_of_one() {
    let graph = Graph::new(
        ["a", "b", "t"].map(str::to_owned).to_vec(),
        vec![
            Edge::new("a", "t", Certain),
            Edge::new("t", "b", Certain),
            Edge::new("a", "b", Certain),
        ],
        vec![Unit::new("u", &["a", "t"])],
    )
    .and_then(|graph| graph.with_tests(vec!["t".to_owned()]))
    .unwrap();

    let sources = graph.sources();

    assert_eq!(
        (sources.files(), sources.tests()),
        (&["a".to_owned(), "b".to_owned()][..], &[][..])
    );
    assert_eq!(sources.view(Possible), pairs(&[("a", "b")]));
    assert_eq!(sources.units(), [Unit::new("u", &["a"])]);
}

/// A file names by its edges by an import statement, of every hop word and of its certainty, and never by a parent package or another mechanism.
///
/// Scenario: `a` loads `b` at import, certainly, `c` later, possibly, and names `d` for types only, each by an import statement; it loads `e` by a parent package and `f` by a folded string. What the graph's files name is read on the possible and on the certain graph.
///
/// Expected behavior:
/// - on the possible graph `a` names `b`, `c` and `d`, and neither `e` nor `f`;
/// - on the certain graph it names `b` and `d`.
#[test]
fn a_file_names_by_its_edges_by_an_import_statement_of_every_hop_word() {
    let graph = Graph::new(
        ["a", "b", "c", "d", "e", "f"].map(str::to_owned).to_vec(),
        vec![
            Edge::known("a", "b", Certain, Loads::AtImport, IMPORT_STATEMENT),
            Edge::known("a", "c", Possible, Loads::Later, IMPORT_STATEMENT),
            Edge::known("a", "d", Certain, Loads::ForTypes, IMPORT_STATEMENT),
            Edge::known("a", "e", Certain, Loads::AtImport, "parent package"),
            Edge::known("a", "f", Certain, Loads::AtImport, "folded string"),
        ],
        Vec::new(),
    )
    .unwrap();

    let possible = graph.named(Possible);
    let certain = graph.named(Certain);

    assert_eq!(possible, pairs(&[("a", "b"), ("a", "c"), ("a", "d")]));
    assert_eq!(certain, pairs(&[("a", "b"), ("a", "d")]));
}

/// What a file names on the graph, it names on the unit graph, and an edge that joins two files of one unit names nothing.
///
/// Scenario: the unit `u` holds `a` and `b`, and `c` is in none; `b` names `c` by an import statement and `a` loads `c` by a parent package. What the files of its unit graph name is read on the possible graph.
///
/// Expected behavior:
/// - on the unit graph `a` and `b` each name `c`, by `b`'s import statement, and no file names a file of its own unit.
#[test]
fn what_a_file_names_it_names_on_the_unit_graph_and_a_unit_s_joins_name_nothing() {
    let graph = Graph::new(
        ["a", "b", "c"].map(str::to_owned).to_vec(),
        vec![
            Edge::new("b", "c", Certain),
            Edge::known("a", "c", Certain, Loads::AtImport, "parent package"),
        ],
        vec![Unit::new("u", &["a", "b"])],
    )
    .unwrap();

    let units = unit_graph(&graph);

    assert_eq!(units.named(Possible), pairs(&[("a", "c"), ("b", "c")]));
}
