// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the frozen graph's reading: the order of each list, what a name resolves to, an id that names nothing, and that reading changes nothing.

use crate::{Builder, Certainty, Graph, Head, Kind, Loads, MechanismId, Snapshot};

/// The first label that these tests give their edges, in the labels' order.
const STATEMENT: &str = "import statement";

/// The second.
const PACKAGE: &str = "parent package";

/// Returns a graph of a package and two files beside it, frozen: the files
/// `app.py`, `billing/__init__.py` and `billing/ledger.py`, each with its
/// module name, and `notes.txt` with none; the unit `billing` of the two
/// files of the package; and the edges of `app.py` to both.
fn package() -> Snapshot {
    let mut builder = Builder::default();
    builder.file("billing/ledger.py", Kind::Source);
    builder.file("billing/__init__.py", Kind::Source);
    builder.file("app.py", Kind::Test);
    builder.file("notes.txt", Kind::Source);
    builder.module("billing/ledger.py", "billing.ledger");
    builder.module("billing/__init__.py", "billing");
    builder.module("app.py", "app");
    builder.unit("billing", &["billing/ledger.py", "billing/__init__.py"]);
    builder.unit("empty", &[]);
    builder.edge(
        "app.py",
        "billing/ledger.py",
        Certainty::Certain,
        Loads::AtImport,
        STATEMENT,
    );
    builder.edge(
        "app.py",
        "billing/__init__.py",
        Certainty::Certain,
        Loads::AtImport,
        PACKAGE,
    );
    builder.freeze().unwrap()
}

/// The files stand in the order of their paths, byte by byte, and each is found by its path.
///
/// Scenario: six files are given out of their order: `b.py`, `a/b.py`, `a.py`, `é.py`, `Z.py` and `a-b.py`, the second a test file; the graph's files are listed, and each path is looked up, with one path that was not given.
///
/// Expected behavior:
/// - the files are `Z.py`, `a-b.py`, `a.py`, `a/b.py`, `b.py` and `é.py`: a capital before every small letter, `-` before `.` before `/`, and a letter past ASCII last;
/// - their ids rise in that order, from 0 to 5;
/// - each path is found at its own file, and `c.py` at none;
/// - `a/b.py` is a test file, and the other five are source files.
#[test]
fn the_files_stand_in_the_order_of_their_paths_and_each_is_found_by_its_path() {
    let mut builder = Builder::default();
    for path in ["b.py", "a/b.py", "a.py", "é.py", "Z.py", "a-b.py"] {
        let kind = if path == "a/b.py" {
            Kind::Test
        } else {
            Kind::Source
        };
        builder.file(path, kind);
    }
    let snapshot = builder.freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let files: Vec<_> = graph.files().collect();

    let expected = ["Z.py", "a-b.py", "a.py", "a/b.py", "b.py", "é.py"];
    let paths: Vec<_> = files
        .iter()
        .map(|file| graph.path(*file).unwrap())
        .collect();
    assert_eq!(paths, expected);
    let indexes: Vec<u32> = files.iter().map(|file| file.index()).collect();
    assert_eq!(indexes, [0, 1, 2, 3, 4, 5]);
    assert!(files.is_sorted());
    for (file, path) in files.iter().zip(expected) {
        assert_eq!(graph.file(path), Some(*file), "{path}");
    }
    assert_eq!(graph.file("c.py"), None);
    let kinds: Vec<_> = files
        .iter()
        .map(|file| graph.kind(*file).unwrap())
        .collect();
    let source = Kind::Source;
    assert_eq!(kinds, [source, source, source, Kind::Test, source, source]);
}

/// The edges at a file stand by the file at their other end, then their mechanism, then their hop word.
///
/// Scenario: five edges are given out of their order among the files `a.py`, `b.py` and `c.py`: from `a.py` to `c.py` later by an import statement; from `a.py` to `b.py` at import by a parent package, for types only by an import statement, and at import by an import statement; and from `c.py` to `b.py` at import by an import statement. The edges from `a.py` and the edges to `b.py` are read.
///
/// Expected behavior:
/// - the mechanisms are `import statement`, then `parent package`, and each is found by its label, and `folded` by none;
/// - the edges from `a.py` are those to `b.py`, by an import statement at import and then for types only, then by a parent package; and then the one to `c.py`;
/// - the edges to `b.py` are the three from `a.py` in the same order, then the one from `c.py`;
/// - no edge goes from `b.py`, and none to `a.py`.
#[test]
fn the_edges_at_a_file_stand_by_their_other_end_then_their_mechanism_then_their_hop_word() {
    let mut builder = Builder::default();
    for path in ["c.py", "a.py", "b.py"] {
        builder.file(path, Kind::Source);
    }
    builder.edge("a.py", "c.py", Certainty::Possible, Loads::Later, STATEMENT);
    builder.edge("a.py", "b.py", Certainty::Certain, Loads::AtImport, PACKAGE);
    builder.edge(
        "a.py",
        "b.py",
        Certainty::Possible,
        Loads::ForTypes,
        STATEMENT,
    );
    builder.edge(
        "c.py",
        "b.py",
        Certainty::Certain,
        Loads::AtImport,
        STATEMENT,
    );
    builder.edge(
        "a.py",
        "b.py",
        Certainty::Certain,
        Loads::AtImport,
        STATEMENT,
    );
    let snapshot = builder.freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let [a, b, c] = ["a.py", "b.py", "c.py"].map(|path| graph.file(path).unwrap());
    let read = |edges: crate::Edges<'_, Head>| -> Vec<_> {
        edges
            .map(|edge| {
                let label = graph.label(edge.mechanism).unwrap();
                (edge.from, edge.to, label, edge.loads, edge.certainty)
            })
            .collect()
    };

    let (from_a, to_b) = (read(graph.edges_from(a)), read(graph.edges_to(b)));

    let labels: Vec<_> = graph
        .mechanisms()
        .map(|id| graph.label(id).unwrap())
        .collect();
    assert_eq!(labels, [STATEMENT, PACKAGE]);
    assert_eq!(graph.mechanism(STATEMENT).map(MechanismId::index), Some(0));
    assert_eq!(graph.mechanism(PACKAGE).map(MechanismId::index), Some(1));
    assert_eq!(graph.mechanism("folded"), None);
    let to_b_from_a = [
        (a, b, STATEMENT, Loads::AtImport, Certainty::Certain),
        (a, b, STATEMENT, Loads::ForTypes, Certainty::Possible),
        (a, b, PACKAGE, Loads::AtImport, Certainty::Certain),
    ];
    let to_c = (a, c, STATEMENT, Loads::Later, Certainty::Possible);
    let from_c = (c, b, STATEMENT, Loads::AtImport, Certainty::Certain);
    assert_eq!(
        from_a,
        [to_b_from_a[0], to_b_from_a[1], to_b_from_a[2], to_c]
    );
    assert_eq!(
        to_b,
        [to_b_from_a[0], to_b_from_a[1], to_b_from_a[2], from_c]
    );
    assert_eq!(graph.edges_from(b).len(), 0);
    assert_eq!(graph.edges_to(a).len(), 0);
}

/// A unit gives its files in the order of their paths, and a file its unit.
///
/// Scenario: the graph of the package is read: its unit `billing` was given `billing/ledger.py` before `billing/__init__.py`, its unit `empty` no file, and `app.py` and `notes.txt` are in no unit.
///
/// Expected behavior:
/// - the units are `billing`, then `empty`, each found by its name, and `tests` by none;
/// - the files of `billing` are `billing/__init__.py`, then `billing/ledger.py`, and `empty` has none;
/// - the unit of each of those two files is `billing`, and `app.py` has none.
#[test]
fn a_unit_gives_its_files_in_the_order_of_their_paths_and_a_file_its_unit() {
    let snapshot = package();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let units: Vec<_> = graph.units().collect();

    let names: Vec<_> = units
        .iter()
        .map(|unit| graph.unit_name(*unit).unwrap())
        .collect();
    assert_eq!(names, ["billing", "empty"]);
    assert_eq!(graph.unit("billing"), Some(units[0]));
    assert_eq!(graph.unit("empty"), Some(units[1]));
    assert_eq!(graph.unit("tests"), None);
    let files: Vec<_> = graph
        .unit_files(units[0])
        .map(|file| graph.path(file).unwrap())
        .collect();
    assert_eq!(files, ["billing/__init__.py", "billing/ledger.py"]);
    assert_eq!(graph.unit_files(units[1]).len(), 0);
    let unit_of = |path| graph.unit_of(graph.file(path).unwrap());
    assert_eq!(unit_of("billing/__init__.py"), Some(units[0]));
    assert_eq!(unit_of("billing/ledger.py"), Some(units[0]));
    assert_eq!(unit_of("app.py"), None);
}

/// A dotted name resolves to the file whose module name is its longest prefix that ends at a dot.
///
/// Scenario: in the graph of the package, the module names are `app`, `billing` and `billing.ledger`, each as it was given, and `notes.txt` was given none; nine dotted names are resolved.
///
/// Expected behavior:
/// - each file gives the module name that it was given, and `notes.txt` none;
/// - `billing.ledger` and `billing.ledger.Entry.new` resolve to `billing/ledger.py`;
/// - `billing`, `billing.invoice` and `billing.ledgers` resolve to `billing/__init__.py`, the last since `billing.ledger` is no prefix of it that ends at a dot;
/// - `billin`, `apps`, `ledger` and the empty name resolve to no file.
#[test]
fn a_dotted_name_resolves_to_the_file_whose_module_name_is_its_longest_prefix() {
    let snapshot = package();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let file = |path| graph.file(path).unwrap();

    let resolved = |name| graph.resolve(name).map(|file| graph.path(file).unwrap());

    assert_eq!(graph.module(file("app.py")), Some("app"));
    assert_eq!(graph.module(file("billing/__init__.py")), Some("billing"));
    assert_eq!(
        graph.module(file("billing/ledger.py")),
        Some("billing.ledger")
    );
    assert_eq!(graph.module(file("notes.txt")), None);
    assert_eq!(resolved("billing.ledger"), Some("billing/ledger.py"));
    assert_eq!(
        resolved("billing.ledger.Entry.new"),
        Some("billing/ledger.py")
    );
    assert_eq!(resolved("billing"), Some("billing/__init__.py"));
    assert_eq!(resolved("billing.invoice"), Some("billing/__init__.py"));
    assert_eq!(resolved("billing.ledgers"), Some("billing/__init__.py"));
    assert_eq!(resolved("billin"), None);
    assert_eq!(resolved("apps"), None);
    assert_eq!(resolved("ledger"), None);
    assert_eq!(resolved(""), None);
}

/// An id of a larger graph of the same role names nothing in a smaller one.
///
/// Scenario: the last file, the last mechanism and the last unit of the graph of the package, of four files, two mechanisms and two units, are given to a graph of one file, no edge and no unit, of the same role.
///
/// Expected behavior:
/// - the file has no path, no kind, no unit and no module name there, and no edge goes from it or to it;
/// - the mechanism has no label there;
/// - the unit has no name and no file there.
#[test]
fn an_id_of_a_larger_graph_of_the_same_role_names_nothing_in_a_smaller_one() {
    let larger = package();
    let larger: Graph<'_, Head> = Graph::of(&larger);
    let (file, mechanism, unit) = (
        larger.files().last().unwrap(),
        larger.mechanisms().last().unwrap(),
        larger.units().last().unwrap(),
    );
    let mut builder = Builder::default();
    builder.file("alone.py", Kind::Source);
    let smaller = builder.freeze().unwrap();

    let smaller: Graph<'_, Head> = Graph::of(&smaller);

    assert_eq!(smaller.path(file), None);
    assert_eq!(smaller.kind(file), None);
    assert_eq!(smaller.unit_of(file), None);
    assert_eq!(smaller.module(file), None);
    assert_eq!(smaller.edges_from(file).count(), 0);
    assert_eq!(smaller.edges_to(file).count(), 0);
    assert_eq!(smaller.label(mechanism), None);
    assert_eq!(smaller.unit_name(unit), None);
    assert_eq!(smaller.unit_files(unit).count(), 0);
}

/// Asserts, by building, that `T` is copied bit by bit: a type that owns
/// memory, or that holds a borrow through which it could change what it
/// reads, is not.
const fn assert_copied_bit_by_bit<T: Copy>(_: &T) {}

/// A frozen graph is a copied borrow of its bytes, and reading it changes none of them.
///
/// Scenario: the graph of the package is read from the bytes that the freeze gave, and from the same bytes opened; every list of both is read, and the two are compared.
///
/// Expected behavior:
/// - the graph's type is copied bit by bit, so it owns nothing that a method could change;
/// - the opened graph is equal to the graph that the freeze gave, and reads the very bytes that it was given;
/// - after every list was read, the snapshot's bytes are what they were.
#[test]
fn a_frozen_graph_is_a_copied_borrow_of_its_bytes_and_reading_it_changes_none() {
    let snapshot = package();
    let before = snapshot.as_bytes().to_vec();
    let given: Graph<'_, Head> = Graph::of(&snapshot);

    let opened: Graph<'_, Head> = Graph::open(snapshot.as_bytes()).unwrap();
    for graph in [given, opened] {
        for file in graph.files() {
            let _ = (
                graph.path(file),
                graph.kind(file),
                graph.module(file),
                graph.unit_of(file),
            );
            let _ = graph.edges_from(file).chain(graph.edges_to(file)).count();
        }
        let _ = graph
            .units()
            .map(|unit| graph.unit_files(unit).count())
            .sum::<usize>();
        for mechanism in graph.mechanisms() {
            let _ = graph.label(mechanism);
        }
    }

    assert_copied_bit_by_bit(&given);
    assert_eq!(opened, given);
    assert!(std::ptr::eq(opened.as_bytes(), snapshot.as_bytes()));
    assert_eq!(snapshot.as_bytes(), before);
}

/// Two graphs are equal when their snapshots are the same bytes, and differ by any part of their content.
///
/// Scenario: the graph of the package is frozen twice, and compared with itself and with the graph of one file.
///
/// Expected behavior:
/// - the two graphs of the package are equal;
/// - the graph of the package and the graph of one file are not.
#[test]
fn two_graphs_are_equal_when_their_snapshots_are_the_same_bytes() {
    let (first, second) = (package(), package());
    let mut builder = Builder::default();
    builder.file("alone.py", Kind::Source);
    let other = builder.freeze().unwrap();

    let first: Graph<'_, Head> = Graph::of(&first);

    assert_eq!(first, Graph::of(&second));
    assert_ne!(first, Graph::of(&other));
}
