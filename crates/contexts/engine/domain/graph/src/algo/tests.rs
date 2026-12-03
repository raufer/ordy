// SPDX-License-Identifier: MIT OR Apache-2.0
//! The walk on one small graph: the reach and the dependents of files and of an external package, with sets to avoid, and the imports and the importers, one edge away (3.1 to 3.4 of `docs/spec/graph.md`, 3.17 to 3.22 of `docs/spec/selector.md`).

use super::{Nodes, Ways, dependents, importers, imports, reach};

mod chain;
use crate::row::Row;
use crate::{Builder, Certainty, Followed, Graph, Head, Kind, Loads, Point, Snapshot};

/// Returns a graph of `a.py`, `door.py` and `b.py`, where `a.py` imports
/// `door.py`, which imports `b.py`, and `b.py` imports `a.py` for types
/// alone; `door.py` imports the external package `httpx` at import, and
/// `b.py` imports `rich` later.
fn snapshot() -> Snapshot {
    let mut builder = Builder::default();
    for path in ["a.py", "b.py", "door.py"] {
        builder.file(path, Kind::Source);
    }
    let edge = |builder: &mut Builder, from, to, loads| {
        builder.edge(
            from,
            to,
            Certainty::Certain,
            loads,
            "import statement",
            None,
        );
    };
    edge(&mut builder, "a.py", "door.py", Loads::AtImport);
    edge(&mut builder, "door.py", "b.py", Loads::AtImport);
    edge(&mut builder, "b.py", "a.py", Loads::ForTypes);
    builder.external("door.py", "httpx", Loads::AtImport, None);
    builder.external("b.py", "rich", Loads::Later, None);
    builder.freeze().unwrap()
}

/// Returns the ways of `graph` up to `point`, into external packages too up
/// to `outward`, where it is given.
fn ways<'bytes>(
    graph: &Graph<'bytes, Head>,
    point: Point,
    outward: Option<Point>,
) -> Ways<'bytes, Head> {
    Ways {
        view: graph.view(Certainty::Certain, &Followed::up_to(point)),
        outward,
    }
}

/// Returns the nodes of `graph` named `names`, each a path or a package.
fn nodes(graph: &Graph<'_, Head>, names: &[&str]) -> Nodes<Head> {
    (
        names.iter().filter_map(|name| graph.file(name)).collect(),
        names
            .iter()
            .filter_map(|name| graph.external(name))
            .collect(),
    )
}

/// Returns the names of `nodes` on `graph`: its paths, then its packages.
fn named<'graph>(graph: &Graph<'graph, Head>, nodes: &Nodes<Head>) -> Vec<&'graph str> {
    let paths = nodes.0.iter().filter_map(|file| graph.path(file));
    let packages = nodes
        .1
        .iter()
        .filter_map(|package| graph.external_name(package));
    paths.chain(packages).collect()
}

/// The reach and the dependents hold where they start, stop at a node to avoid after reaching it, and go on from one that they start at.
///
/// Scenario: the reach of `a.py` and of `door.py`, and the dependents of `b.py` and of `httpx`, are walked up to `mentioned` and to `at-import`, with `door.py` to avoid and without, and into external packages and not.
///
/// Expected behavior:
/// - the reach of `a.py` holds every file and both packages, and up to `at-import` neither `rich` nor the edge for types back to `a.py`;
/// - avoiding `door.py`, it holds `a.py` and `door.py` alone; the reach of `door.py` avoiding `door.py` holds `door.py`, `b.py`, `a.py` and both packages;
/// - not walking into external packages, the reach holds none;
/// - the dependents of `httpx` hold it and every file, and avoiding `door.py` they hold `door.py` and `httpx` alone; the dependents of `b.py` hold every file, and avoiding `door.py` they hold `b.py` and `door.py` alone.
#[test]
fn a_walk_holds_its_start_and_stops_after_a_node_to_avoid() {
    let snapshot = snapshot();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let (every, early) = (
        ways(&graph, Point::Mentioned, Some(Point::Mentioned)),
        ways(&graph, Point::AtImport, Some(Point::AtImport)),
    );
    let inside = ways(&graph, Point::Mentioned, None);
    let none: Nodes<Head> = (Row::none(), Row::none());
    let door = nodes(&graph, &["door.py"]);

    let whole = reach(&every, nodes(&graph, &["a.py"]), &none);
    let at_import = reach(&early, nodes(&graph, &["a.py"]), &none);
    let around = reach(&every, nodes(&graph, &["a.py"]), &door);
    let from_door = reach(&every, nodes(&graph, &["door.py"]), &door);
    let within = reach(&inside, nodes(&graph, &["a.py"]), &none);
    let back = dependents(&every, nodes(&graph, &["httpx"]), &none);
    let stopped = dependents(&every, nodes(&graph, &["httpx"]), &door);
    let of_b = dependents(&every, nodes(&graph, &["b.py"]), &none);
    let of_b_around = dependents(&every, nodes(&graph, &["b.py"]), &door);

    let all = ["a.py", "b.py", "door.py", "httpx", "rich"];
    assert_eq!(named(&graph, &whole), all);
    assert_eq!(
        named(&graph, &at_import),
        ["a.py", "b.py", "door.py", "httpx"]
    );
    assert_eq!(named(&graph, &around), ["a.py", "door.py"]);
    assert_eq!(named(&graph, &from_door), all);
    assert_eq!(named(&graph, &within), ["a.py", "b.py", "door.py"]);
    assert_eq!(named(&graph, &back), ["a.py", "b.py", "door.py", "httpx"]);
    assert_eq!(named(&graph, &stopped), ["door.py", "httpx"]);
    assert_eq!(named(&graph, &of_b), ["a.py", "b.py", "door.py"]);
    assert_eq!(named(&graph, &of_b_around), ["b.py", "door.py"]);
}

/// The imports and the importers are one edge away, and hold their argument only where an edge says so.
///
/// Scenario: the imports of `a.py` and of `door.py`, and the importers of `a.py`, of `httpx` and of `rich`, are asked up to `mentioned` and to `at-import`.
///
/// Expected behavior:
/// - the imports of `a.py` are `door.py` alone, and those of `door.py` are `b.py` and `httpx`;
/// - the importers of `a.py` are `b.py`, by its edge for types, and up to `at-import` none;
/// - the importers of `httpx` are `door.py`, and those of `rich` up to `at-import` none.
#[test]
fn the_imports_and_importers_are_one_edge_away() {
    let snapshot = snapshot();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let (every, early) = (
        ways(&graph, Point::Mentioned, Some(Point::Mentioned)),
        ways(&graph, Point::AtImport, Some(Point::AtImport)),
    );

    let of_a = imports(&every, &nodes(&graph, &["a.py"]));
    let of_door = imports(&every, &nodes(&graph, &["door.py"]));
    let into_a = importers(&every, &nodes(&graph, &["a.py"]));
    let into_a_early = importers(&early, &nodes(&graph, &["a.py"]));
    let into_httpx = importers(&every, &nodes(&graph, &["httpx"]));
    let into_rich = importers(&early, &nodes(&graph, &["rich"]));

    assert_eq!(named(&graph, &of_a), ["door.py"]);
    assert_eq!(named(&graph, &of_door), ["b.py", "httpx"]);
    assert_eq!(named(&graph, &into_a), ["b.py"]);
    assert_eq!(named(&graph, &into_a_early), Vec::<&str>::new());
    assert_eq!(named(&graph, &into_httpx), ["door.py"]);
    assert_eq!(named(&graph, &into_rich), Vec::<&str>::new());
}
