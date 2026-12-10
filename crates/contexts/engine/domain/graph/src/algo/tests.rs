// SPDX-License-Identifier: MIT OR Apache-2.0
//! The walk on one small graph: the reach and the dependents of files and of an external package, with sets to avoid, and the imports and the importers, one edge away (3.1 to 3.4 of `docs/spec/graph.md`, 3.17 to 3.22 of `docs/spec/selector.md`); `chain.rs` the witness, `hops.rs` the edge that a hop shows where several join its files, and `cut.rs` a cut on one edge of a shared target set.

use super::walk::read;
use super::{Nodes, Ways, dependents, importers, imports, reach};

mod chain;
mod cut;
mod hops;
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

/// Returns a graph where `top.py` imports each of `files` files, and each of
/// them imports every one of `files` shared files: one target set of the
/// files that `top.py` imports, and one of the shared files that each of
/// them imports.
fn shared(files: usize) -> Snapshot {
    let mut builder = Builder::default();
    builder.file("top.py", Kind::Source);
    for at in 0..files {
        builder.file(&format!("from/{at:03}.py"), Kind::Source);
        builder.file(&format!("shared/{at:03}.py"), Kind::Source);
    }
    for at in 0..files {
        let from = format!("from/{at:03}.py");
        let shared: Vec<String> = (0..files).map(|to| format!("shared/{to:03}.py")).collect();
        let shared: Vec<&str> = shared.iter().map(String::as_str).collect();
        builder.edge(
            "top.py",
            &from,
            Certainty::Certain,
            Loads::AtImport,
            "import statement",
            None,
        );
        builder.edges(
            &from,
            &shared,
            Certainty::Certain,
            Loads::AtImport,
            "import statement",
            None,
        );
    }
    builder.freeze().unwrap()
}

/// A walk reads each target set once, however many files go to it.
///
/// Scenario: graphs where `top.py` imports 16, 32 and 64 files, each of which imports every one of as many shared files, are walked: the reach of `top.py` and the dependents of the first shared file, up to `mentioned`; the files of target sets and of edge rows into them that the walks read are counted.
///
/// Expected behavior:
/// - the reach of `top.py` holds every file, and reads `top.py`'s target set and the shared one once each: 32, 64 and 128 files, and not the 272, 1,056 and 4,160 of a walk of every edge;
/// - the dependents of the first shared file hold every file but the other shared ones, and read the edge rows into the shared target set and into `top.py`'s once each: 17, 33 and 65.
#[test]
fn a_walk_reads_each_target_set_once_however_many_files_go_to_it() {
    let mut counts = Vec::new();
    for files in [16, 32, 64] {
        let snapshot = shared(files);
        let graph: Graph<'_, Head> = Graph::of(&snapshot);
        let every = ways(&graph, Point::Mentioned, None);
        let none: Nodes<Head> = (Row::none(), Row::none());
        let _ = read();

        let onward = reach(&every, nodes(&graph, &["top.py"]), &none);
        let onward_read = read();
        let back = dependents(&every, nodes(&graph, &["shared/000.py"]), &none);
        let back_read = read();

        assert_eq!(onward.0.iter().count(), 2 * files + 1);
        assert_eq!(back.0.iter().count(), files + 2);
        counts.push((onward_read, back_read));
    }

    assert_eq!(counts, [(32, 17), (64, 33), (128, 65)]);
}
