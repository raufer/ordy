// SPDX-License-Identifier: MIT OR Apache-2.0
//! The witness on small graphs written out: two shortest routes tied by path, a certain route longer than a possible one, a step avoided, a start and an end avoided, a package as the end, an edge of four manners, a possible chain whose hop shows the edge that loads first, and a hop whose edge keeps no line (3.11 to 3.18 of `docs/spec/graph.md`).

use std::num::NonZeroU32;

use crate::{
    Builder, Certainty, Direction, Followed, Graph, Head, Hop, Kind, Loads, Node, Point, Set,
    Snapshot, Witness,
};

/// An edge as a test writes it: from, to, certainty, hop word, mechanism.
type Written<'w> = (&'w str, &'w str, Certainty, Loads, &'w str);

/// Returns the snapshot of the files `files`, the edges `edges`, each given
/// with the line of its place among them, from 1, and the edges `outside`
/// into packages, each at import and with no line.
fn snapshot(files: &[&str], edges: &[Written<'_>], outside: &[(&str, &str)]) -> Snapshot {
    let mut builder = Builder::default();
    for file in files {
        builder.file(file, Kind::Source);
    }
    for (at, (from, to, certainty, loads, mechanism)) in edges.iter().enumerate() {
        let line = NonZeroU32::new(u32::try_from(at + 1).unwrap());
        builder.edge(from, to, *certainty, *loads, mechanism, line);
    }
    for (file, package) in outside {
        builder.external(file, package, Loads::AtImport, None);
    }
    builder.freeze().unwrap()
}

/// Returns the set of the files and packages `names` of `graph`.
fn set(graph: &Graph<'_, Head>, names: &[&str]) -> Set<Head> {
    Set::of_files(
        names.iter().filter_map(|name| graph.file(name)),
        names.iter().filter_map(|name| graph.external(name)),
    )
}

/// Returns the witness on `graph` from `from` to `to` avoiding `avoided`,
/// up to `point`.
fn witness(
    graph: &Graph<'_, Head>,
    (from, to, avoided): (&[&str], &[&str], &[&str]),
    point: Point,
) -> Option<Witness<Head>> {
    graph.witness(
        &set(graph, from),
        &set(graph, to),
        &Followed::up_to(point),
        &set(graph, avoided),
    )
}

/// Returns the names of the witness's nodes on `graph`, in the route's
/// order.
fn route(graph: &Graph<'_, Head>, witness: Option<&Witness<Head>>) -> Option<Vec<String>> {
    let name = |node: Node<Head>| match node {
        Node::File(file) => graph.path(file).unwrap_or_default().to_owned(),
        Node::External(package) => {
            format!("ext:{}", graph.external_name(package).unwrap_or_default())
        }
    };
    witness.map(|chain| {
        std::iter::once(name(chain.start))
            .chain(chain.hops.iter().map(|hop| name(hop.to())))
            .collect()
    })
}

/// Of two shortest routes the witness is the first by path; a certain route is shown before a shorter possible one; a step avoided is gone round, and an avoided start and end are kept.
///
/// Scenario: `a.py` reaches `d.py` by `c.py` and by `b.py`, each certain, and by one possible edge; `b.py` imports the package `httpx`. The witness from `a.py` to `d.py`; the same avoiding `b.py`; avoiding `b.py` and `c.py`; from `b.py` to `d.py` avoiding `b.py`; from `a.py` to `b.py` avoiding `b.py`; and from `a.py` to `ext:httpx`.
///
/// Expected behavior:
/// - the first passes `b.py`, and is certain;
/// - avoiding `b.py` it passes `c.py`; avoiding both it is the possible edge, and is possible;
/// - from `b.py` it is `b.py` then `d.py`, and to `b.py` it is `a.py` then `b.py`;
/// - to the package it is `a.py`, `b.py`, then `ext:httpx`.
#[test]
fn the_witness_is_the_first_shortest_certain_route_that_avoids_its_steps() {
    let at_import = Loads::AtImport;
    let snapshot = snapshot(
        &["a.py", "b.py", "c.py", "d.py"],
        &[
            (
                "a.py",
                "c.py",
                Certainty::Certain,
                at_import,
                "import statement",
            ),
            (
                "c.py",
                "d.py",
                Certainty::Certain,
                at_import,
                "import statement",
            ),
            (
                "a.py",
                "b.py",
                Certainty::Certain,
                at_import,
                "import statement",
            ),
            (
                "b.py",
                "d.py",
                Certainty::Certain,
                at_import,
                "import statement",
            ),
            (
                "a.py",
                "d.py",
                Certainty::Possible,
                at_import,
                "import statement",
            ),
        ],
        &[("b.py", "httpx")],
    );
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let ask = |asked| witness(&graph, asked, Point::Mentioned);
    let path = |names: &[&str]| Some(names.iter().map(|&name| name.to_owned()).collect());

    let first = ask((&["a.py"], &["d.py"], &[]));
    let around = ask((&["a.py"], &["d.py"], &["b.py"]));
    let blocked = ask((&["a.py"], &["d.py"], &["b.py", "c.py"]));
    let started = ask((&["b.py"], &["d.py"], &["b.py"]));
    let ended = ask((&["a.py"], &["b.py"], &["b.py"]));
    let package = ask((&["a.py"], &["httpx"], &[]));

    assert_eq!(
        route(&graph, first.as_ref()),
        path(&["a.py", "b.py", "d.py"])
    );
    assert_eq!(
        first.map(|chain| chain.certainty()),
        Some(Certainty::Certain)
    );
    assert_eq!(
        route(&graph, around.as_ref()),
        path(&["a.py", "c.py", "d.py"])
    );
    assert_eq!(route(&graph, blocked.as_ref()), path(&["a.py", "d.py"]));
    assert_eq!(
        blocked.map(|chain| chain.certainty()),
        Some(Certainty::Possible)
    );
    assert_eq!(route(&graph, started.as_ref()), path(&["b.py", "d.py"]));
    assert_eq!(route(&graph, ended.as_ref()), path(&["a.py", "b.py"]));
    assert_eq!(
        route(&graph, package.as_ref()),
        path(&["a.py", "b.py", "ext:httpx"])
    );
}

/// A hop shows the first of the edges that join its files, with that edge's line, and a hop into a package given no line keeps none.
///
/// Scenario: `a.py` reaches `b.py` by four edges, on the lines 1 to 4: possible at import by an import statement, certain for types only by an import statement, certain later by `parent package`, and certain later by `import statement`; `b.py` imports `httpx` with no line. The witness from `a.py` to `ext:httpx`, up to `mentioned` and up to `at-import`.
///
/// Expected behavior:
/// - up to `mentioned` the first hop shows the certain edge, later, by `import statement`, on line 4; the chain's weakest hop word is later;
/// - its second hop goes into `httpx` at import, certain, and keeps no line;
/// - up to `at-import` the first hop shows the possible edge on line 1, and the chain is possible.
#[test]
fn a_hop_shows_the_first_edge_that_joins_its_files_with_its_line() {
    let joined = |certainty, loads, mechanism| ("a.py", "b.py", certainty, loads, mechanism);
    let snapshot = snapshot(
        &["a.py", "b.py"],
        &[
            joined(Certainty::Possible, Loads::AtImport, "import statement"),
            joined(Certainty::Certain, Loads::ForTypes, "import statement"),
            joined(Certainty::Certain, Loads::Later, "parent package"),
            joined(Certainty::Certain, Loads::Later, "import statement"),
        ],
        &[("b.py", "httpx")],
    );
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let shown = |hop: Option<&Hop<Head>>| {
        let label = |hop: &Hop<Head>| match hop {
            Hop::File(edge) => graph.label(edge.mechanism),
            Hop::External(_) => Some("import statement"),
        };
        let line = |hop: &Hop<Head>| match hop {
            Hop::File(edge) => graph.line(*edge),
            Hop::External(edge) => graph.external_line(*edge),
        };
        hop.map(|hop| {
            (
                hop.certainty(),
                hop.loads(),
                label(hop),
                line(hop).map(NonZeroU32::get),
            )
        })
    };

    let mentioned = witness(&graph, (&["a.py"], &["httpx"], &[]), Point::Mentioned).unwrap();
    let at_import = witness(&graph, (&["a.py"], &["httpx"], &[]), Point::AtImport).unwrap();

    assert_eq!(
        shown(mentioned.hops.first()),
        Some((
            Certainty::Certain,
            Loads::Later,
            Some("import statement"),
            Some(4)
        ))
    );
    assert_eq!(mentioned.weakest(), Some(Loads::Later));
    assert_eq!(
        shown(mentioned.hops.get(1)),
        Some((
            Certainty::Certain,
            Loads::AtImport,
            Some("import statement"),
            None
        ))
    );
    assert_eq!(
        shown(at_import.hops.first()),
        Some((
            Certainty::Possible,
            Loads::AtImport,
            Some("import statement"),
            Some(1)
        ))
    );
    assert_eq!(at_import.certainty(), Certainty::Possible);
}

/// A hop of a possible chain shows the edge that loads first, a possible edge at import before a certain one for types only, so that the chain never says that its end loads later than the code may load it.
///
/// Scenario: `w.py` imports `pkg/u.py` perhaps, at import, on line 1; `pkg/u.py` imports `a/b/c.py` perhaps at import on line 2, as `from a.b import c` may, and surely for types only on line 3, as `import a.b.c` under `TYPE_CHECKING` does. The witness from `w.py` to `a/b/c.py`, up to `mentioned`.
///
/// Expected behavior:
/// - there is no certain route, and the witness is possible, by `pkg/u.py`;
/// - its second hop shows the possible edge at import, on line 2, and not the certain one for types only;
/// - its weakest hop word is at import.
#[test]
fn a_hop_of_a_possible_chain_shows_the_edge_that_loads_first() {
    let snapshot = snapshot(
        &["w.py", "pkg/u.py", "a/b/c.py"],
        &[
            (
                "w.py",
                "pkg/u.py",
                Certainty::Possible,
                Loads::AtImport,
                "import statement",
            ),
            (
                "pkg/u.py",
                "a/b/c.py",
                Certainty::Possible,
                Loads::AtImport,
                "import statement",
            ),
            (
                "pkg/u.py",
                "a/b/c.py",
                Certainty::Certain,
                Loads::ForTypes,
                "import statement",
            ),
        ],
        &[],
    );
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let found = witness(&graph, (&["w.py"], &["a/b/c.py"], &[]), Point::Mentioned).unwrap();
    let second = found.hops.get(1).map(|hop| match hop {
        Hop::File(edge) => (
            edge.certainty,
            edge.loads,
            graph.line(*edge).map(NonZeroU32::get),
        ),
        Hop::External(edge) => (Certainty::Certain, edge.loads, None),
    });

    assert_eq!(found.certainty(), Certainty::Possible);
    assert_eq!(
        route(&graph, Some(&found)),
        Some(vec![
            "w.py".to_owned(),
            "pkg/u.py".to_owned(),
            "a/b/c.py".to_owned()
        ])
    );
    assert_eq!(
        second,
        Some((Certainty::Possible, Loads::AtImport, Some(2)))
    );
    assert_eq!(found.weakest(), Some(Loads::AtImport));
}

/// A question's reach and dependents hold the possible graph's answer, each member with its certainty.
///
/// Scenario: `a.py` imports `b.py` surely and `c.py` perhaps, and `c.py` imports the package `httpx`; the reach of `a.py`, and the dependents of `ext:httpx`, up to `mentioned`.
///
/// Expected behavior:
/// - the reach holds `a.py` and `b.py` certain, `c.py` possible, and `httpx` possible;
/// - the dependents hold `a.py` possible and `c.py` certain, and `httpx` certain.
#[test]
fn a_question_reaches_the_possible_graph_each_member_with_its_certainty() {
    let snapshot = snapshot(
        &["a.py", "b.py", "c.py"],
        &[
            (
                "a.py",
                "b.py",
                Certainty::Certain,
                Loads::AtImport,
                "import statement",
            ),
            (
                "a.py",
                "c.py",
                Certainty::Possible,
                Loads::AtImport,
                "import statement",
            ),
        ],
        &[("c.py", "httpx")],
    );
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let every = Followed::up_to(Point::Mentioned);
    let none = set(&graph, &[]);
    let named = |reached: crate::Reached<Head>| {
        let files = reached
            .files
            .into_iter()
            .map(|(file, certainty)| (graph.path(file).unwrap_or_default(), certainty));
        let packages = reached.externals.into_iter().map(|(package, certainty)| {
            (graph.external_name(package).unwrap_or_default(), certainty)
        });
        files.chain(packages).collect::<Vec<_>>()
    };

    let reach = graph.reached(&set(&graph, &["a.py"]), &every, &none, Direction::Reach);
    let dependents = graph.reached(
        &set(&graph, &["httpx"]),
        &every,
        &none,
        Direction::Dependents,
    );

    assert_eq!(
        named(reach),
        [
            ("a.py", Certainty::Certain),
            ("b.py", Certainty::Certain),
            ("c.py", Certainty::Possible),
            ("httpx", Certainty::Possible),
        ]
    );
    assert_eq!(
        named(dependents),
        [
            ("a.py", Certainty::Possible),
            ("c.py", Certainty::Certain),
            ("httpx", Certainty::Certain),
        ]
    );
}
