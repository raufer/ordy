// SPDX-License-Identifier: MIT OR Apache-2.0
//! The sets that a selector names, and what joins them (1.1, 2.1 to 2.6 and 7.1 to 7.5 of `docs/spec/selector.md`).

use crate::{Builder, Graph, Head, Kind, Loads, Set, Snapshot};

/// Returns a graph of four files, of which `a.py` and `b.py` are in the unit
/// `one`, `c.py` in the unit `two` and `d.py` in none, with edges into the
/// external packages `httpx` and `rich`, frozen.
fn snapshot() -> Snapshot {
    let mut builder = Builder::default();
    for path in ["a.py", "b.py", "c.py", "d.py"] {
        builder.file(path, Kind::Source);
    }
    builder.unit("one", &["a.py", "b.py"]);
    builder.unit("two", &["c.py"]);
    builder.external("a.py", "httpx", Loads::AtImport, None);
    builder.external("b.py", "rich", Loads::AtImport, None);
    builder.freeze().unwrap()
}

/// Returns the set of files of `names`, each a path of `graph` or one of its
/// external packages.
fn files(graph: &Graph<'_, Head>, names: &[&str]) -> Set<Head> {
    Set::of_files(
        names.iter().filter_map(|name| graph.file(name)),
        names.iter().filter_map(|name| graph.external(name)),
    )
}

/// Returns the set of the units of `graph` named `names`.
fn units(graph: &Graph<'_, Head>, names: &[&str]) -> Set<Head> {
    Set::of_units(names.iter().filter_map(|name| graph.unit(name)))
}

/// Returns what `set` holds on `graph`, its files and its external packages
/// where it is a set of files, or its units, each by its name.
fn named<'graph>(graph: &Graph<'graph, Head>, set: &Set<Head>) -> Vec<&'graph str> {
    if set.is_of_units() {
        let names = set.units(graph).filter_map(|unit| graph.unit_name(unit));
        return names.collect();
    }
    let packages = set
        .externals()
        .filter_map(|package| graph.external_name(package));
    let paths = set.files(graph).filter_map(|file| graph.path(file));
    paths.chain(packages).collect()
}

/// Two sets of files join as sets of files and of external packages do, and two sets of units as sets of units.
///
/// Scenario: two sets of files that share a file and a package, and two sets of units that share a unit, are joined by each operator.
///
/// Expected behavior:
/// - the union holds what is in either, the intersection what is in both, and the difference what is in the first alone;
/// - each of two sets of units is a set of units, and each of two sets of files is none.
#[test]
fn two_sets_of_one_sort_join_as_that_sort() {
    let snapshot = snapshot();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let one = || files(&graph, &["a.py", "b.py", "httpx", "rich"]);
    let other = || files(&graph, &["b.py", "d.py", "rich"]);
    let units_one = || units(&graph, &["one", "two"]);
    let units_other = || units(&graph, &["two"]);

    assert_eq!(
        named(&graph, &one().union(other(), &graph)),
        ["a.py", "b.py", "d.py", "httpx", "rich"]
    );
    assert_eq!(
        named(&graph, &one().intersection(other(), &graph)),
        ["b.py", "rich"]
    );
    assert_eq!(
        named(&graph, &one().difference(other(), &graph)),
        ["a.py", "httpx"]
    );
    assert_eq!(
        units_one().union(units_other(), &graph),
        units(&graph, &["one", "two"])
    );
    assert_eq!(
        units_one().intersection(units_other(), &graph),
        units(&graph, &["two"])
    );
    assert_eq!(
        units_one().difference(units_other(), &graph),
        units(&graph, &["one"])
    );
    assert!(units_one().is_of_units());
    assert!(!one().is_of_units());
}

/// A set of units beside a set of files stands for its files.
///
/// Scenario: the unit `one` is joined, on each side, by each operator to a set of `b.py`, `d.py` and a package.
///
/// Expected behavior:
/// - each is a set of files, of the unit's files in the unit's place.
#[test]
fn a_set_of_units_beside_a_set_of_files_stands_for_its_files() {
    let snapshot = snapshot();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let unit = || units(&graph, &["one"]);
    let other = || files(&graph, &["b.py", "d.py", "rich"]);

    assert_eq!(
        unit().union(other(), &graph),
        files(&graph, &["a.py", "b.py", "d.py", "rich"])
    );
    assert_eq!(
        unit().intersection(other(), &graph),
        files(&graph, &["b.py"])
    );
    assert_eq!(unit().difference(other(), &graph), files(&graph, &["a.py"]));
    assert_eq!(
        other().difference(unit(), &graph),
        files(&graph, &["d.py", "rich"])
    );
    assert!(!unit().union(other(), &graph).is_of_units());
}

/// The files of a set of units are the files of its units, and the units of a set of files those that hold one of its files.
///
/// Scenario: the files, the external packages and the units are asked of a set of the unit `one`, and of a set of `c.py`, `d.py` and a package; and of both whether they hold each file.
///
/// Expected behavior:
/// - the unit's files are `a.py` and `b.py`, it has no package, and its units are itself;
/// - the other's files are its two, its package is its own, and its units are `two`, since `d.py` is in none;
/// - each holds its files and no other.
#[test]
fn the_files_of_units_and_the_units_of_files_are_read_from_the_graph() {
    let snapshot = snapshot();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let unit = units(&graph, &["one"]);
    let other = files(&graph, &["c.py", "d.py", "rich"]);
    let paths = |set: &Set<Head>| -> Vec<&str> {
        set.files(&graph)
            .filter_map(|file| graph.path(file))
            .collect()
    };
    let names = |set: &Set<Head>| -> Vec<&str> {
        set.units(&graph)
            .filter_map(|unit| graph.unit_name(unit))
            .collect()
    };
    let held = |set: &Set<Head>| -> Vec<&str> {
        graph
            .files()
            .filter(|file| set.holds_file(&graph, *file))
            .filter_map(|file| graph.path(file))
            .collect()
    };

    assert_eq!(paths(&unit), ["a.py", "b.py"]);
    assert_eq!(unit.externals().count(), 0);
    assert_eq!(names(&unit), ["one"]);
    assert_eq!(paths(&other), ["c.py", "d.py"]);
    assert_eq!(other.externals().count(), 1);
    assert_eq!(names(&other), ["two"]);
    assert_eq!(held(&unit), ["a.py", "b.py"]);
    assert_eq!(held(&other), ["c.py", "d.py"]);
}
