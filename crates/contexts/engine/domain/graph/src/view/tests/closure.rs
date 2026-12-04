// SPDX-License-Identifier: MIT OR Apache-2.0
//! The components of a view numbered sinks first, and its closure on some columns, on small graphs written out: a cycle that goes through a target set, a target set read from inside its component and from outside it, an edge into an external package, and a view within a set.

use crate::{Builder, Certainty, Followed, Graph, Head, Kind, Loads, Point, Set, Snapshot};

/// The label that these tests give every edge.
const STATEMENT: &str = "import statement";

/// Returns a graph of five source files and a test file, frozen: `a.py`
/// with one edge row, certain at import, into `b.py` and `c.py`, a target
/// set; `b.py` back to `a.py`; `d.py` with the same row into `b.py` and
/// `c.py`; `c.py` into `e.py`, possible; `e.py` into the external package
/// `httpx`; and the test file `t.py` into `a.py`.
fn shared() -> Snapshot {
    let mut builder = Builder::default();
    for path in ["a.py", "b.py", "c.py", "d.py", "e.py"] {
        builder.file(path, Kind::Source);
    }
    builder.file("t.py", Kind::Test);
    let certain = |builder: &mut Builder, from: &str, to: &str| {
        builder.edge(
            from,
            to,
            Certainty::Certain,
            Loads::AtImport,
            STATEMENT,
            None,
        );
    };
    certain(&mut builder, "a.py", "b.py");
    certain(&mut builder, "a.py", "c.py");
    certain(&mut builder, "b.py", "a.py");
    certain(&mut builder, "d.py", "b.py");
    certain(&mut builder, "d.py", "c.py");
    certain(&mut builder, "t.py", "a.py");
    builder.edge(
        "c.py",
        "e.py",
        Certainty::Possible,
        Loads::AtImport,
        STATEMENT,
        None,
    );
    builder.external("e.py", "httpx", Loads::AtImport, None);
    builder.freeze().unwrap()
}

/// Returns the set of the files `paths` of `graph`.
fn files(graph: &Graph<'_, Head>, paths: &[&str]) -> Set<Head> {
    Set::of_files(paths.iter().filter_map(|path| graph.file(path)), [])
}

/// Returns, for each file of `graph` in the order of its paths, the
/// columns of `closure` that it reaches, as a word of `0` and `1`.
fn reached(graph: &Graph<'_, Head>, closure: &crate::Closure<Head>) -> Vec<String> {
    graph
        .files()
        .map(|file| {
            let path = graph.path(file).unwrap();
            let bits: String = (0..closure.columns())
                .map(|column| {
                    if closure.reaches(file, column) {
                        '1'
                    } else {
                        '0'
                    }
                })
                .collect();
            format!("{path} {bits}")
        })
        .collect()
}

/// A view's components are numbered so that every edge it follows goes to the same component or to a smaller number.
///
/// Scenario: in the graph of a cycle between `a.py` and `b.py` through the target set that `a.py` and `d.py` share, with `c.py` into `e.py` by a possible edge and a test file into `a.py`, the components of the possible graph and of the certain graph up to `mentioned` are numbered sinks first.
///
/// Expected behavior:
/// - on the possible graph there are five components: `a.py` with `b.py`, and each other file alone;
/// - every edge that the view follows goes to a file of the same component or of a smaller number, and `e.py`'s number is less than `c.py`'s, which is less than that of `a.py` and `b.py`;
/// - on the certain graph, which follows no edge from `c.py`, there are five components too, `c.py` and `e.py` in two;
/// - the files of each component stand in the order of their paths.
#[test]
fn a_view_s_components_are_numbered_so_that_every_edge_goes_to_a_smaller_number() {
    let snapshot = shared();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let file = |path| graph.file(path).unwrap();
    let possible = graph.view(Certainty::Possible, &Followed::up_to(Point::Mentioned));
    let certain = graph.view(Certainty::Certain, &Followed::up_to(Point::Mentioned));

    let condensed = possible.condensed();
    let on_certain = certain.condensed();
    let number = |path| condensed.of(file(path)).unwrap();
    let paths: Vec<Vec<&str>> = condensed
        .iter()
        .map(|files| files.iter().map(|id| graph.path(*id).unwrap()).collect())
        .collect();

    assert_eq!(condensed.len(), 5);
    assert!(paths.contains(&vec!["a.py", "b.py"]));
    for from in graph.files() {
        for edge in possible.edges_from(from) {
            assert!(condensed.of(edge.to) <= condensed.of(from), "{edge:?}");
        }
    }
    assert!(number("e.py") < number("c.py") && number("c.py") < number("a.py"));
    assert_eq!(number("a.py"), number("b.py"));
    assert_eq!(on_certain.len(), 5);
    assert_ne!(on_certain.of(file("c.py")), on_certain.of(file("e.py")));
    for files in condensed.iter() {
        assert!(files.is_sorted());
    }
}

/// A closure gives each file the columns that it reaches, through a target set read from inside its own component and from outside it.
///
/// Scenario: in the same graph, the closure of the possible graph up to `mentioned` is taken on five columns: `c.py`; `a.py`; the external package `httpx`; `t.py`; and none.
///
/// Expected behavior:
/// - `a.py` and `b.py` reach `c.py`, `a.py` and `httpx`, through the target set that their own component holds;
/// - `d.py` reaches the same three through the same target set, read from outside;
/// - `c.py` reaches itself and `httpx`, and `e.py` reaches `httpx` alone;
/// - `t.py` reaches every column but the empty one, itself among them;
/// - no file reaches the empty column, nor a column past the last.
#[test]
fn a_closure_gives_each_file_the_columns_that_it_reaches_through_a_shared_target_set() {
    let snapshot = shared();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let view = graph.view(Certainty::Possible, &Followed::up_to(Point::Mentioned));
    let httpx = graph.external("httpx").unwrap();
    let columns = [
        files(&graph, &["c.py"]),
        files(&graph, &["a.py"]),
        Set::of_files([], [httpx]),
        files(&graph, &["t.py"]),
        files(&graph, &[]),
    ];

    let closure = view.closure(&columns);

    assert_eq!(
        reached(&graph, &closure),
        [
            "a.py 11100",
            "b.py 11100",
            "c.py 10100",
            "d.py 11100",
            "e.py 00100",
            "t.py 11110",
        ]
    );
    assert!(!closure.reaches(graph.file("t.py").unwrap(), 5));
}

/// A closure of a view within a set follows no edge from or to a file outside it, nor into a package from one.
///
/// Scenario: in the same graph, the closure of the possible graph up to `mentioned` within `a.py`, `b.py`, `c.py` and `t.py` is taken on three columns, `c.py`, `httpx` and `a.py`; and that of the view of the source files alone on the same columns.
///
/// Expected behavior:
/// - within the set, `a.py` and `b.py` reach `c.py` and `a.py`, and not `httpx`, which only `e.py`, outside the set, has an edge into;
/// - within the set, `d.py` and `e.py` reach nothing, `e.py` not even `httpx`; `t.py` reaches `c.py` and `a.py`;
/// - of the source files alone, `t.py` reaches nothing, and `c.py` reaches `httpx` through `e.py`.
#[test]
fn a_closure_within_a_set_follows_no_edge_from_or_to_a_file_outside_it() {
    let snapshot = shared();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let view = graph.view(Certainty::Possible, &Followed::up_to(Point::Mentioned));
    let httpx = graph.external("httpx").unwrap();
    let columns = [
        files(&graph, &["c.py"]),
        Set::of_files([], [httpx]),
        files(&graph, &["a.py"]),
    ];
    let universe = files(&graph, &["a.py", "b.py", "c.py", "t.py"]);

    let within = view.clone().within(&universe).closure(&columns);
    let sources = view.sources().closure(&columns);

    assert_eq!(
        reached(&graph, &within),
        [
            "a.py 101", "b.py 101", "c.py 100", "d.py 000", "e.py 000", "t.py 101"
        ]
    );
    assert_eq!(
        reached(&graph, &sources),
        [
            "a.py 111", "b.py 111", "c.py 110", "d.py 111", "e.py 010", "t.py 000"
        ]
    );
}
