// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a freeze makes of content given twice or out of its order.

use super::given::{STATEMENT, edge};
use crate::{Builder, Certainty, Graph, Head, Kind, Loads};

/// The same content given in another order, and some of it twice, freezes to the same bytes.
///
/// Scenario: two files, an edge between them, a unit and a module name are given to one builder in one order, and to another in the reverse order with each file, the edge and the module name given twice.
///
/// Expected behavior:
/// - both freeze, and to the same bytes.
#[test]
fn the_same_content_given_in_another_order_and_twice_freezes_to_the_same_bytes() {
    let mut first = Builder::default();
    first.file("a.py", Kind::Source);
    first.file("b.py", Kind::Test);
    edge(&mut first, "a.py", "b.py");
    first.unit("u", &["a.py", "b.py"]);
    first.module("a.py", "a");
    let mut second = Builder::default();
    second.module("a.py", "a");
    second.module("a.py", "a");
    second.unit("u", &["b.py", "a.py", "b.py"]);
    edge(&mut second, "a.py", "b.py");
    edge(&mut second, "a.py", "b.py");
    second.file("b.py", Kind::Test);
    second.file("a.py", Kind::Source);
    second.file("b.py", Kind::Test);
    second.file("a.py", Kind::Source);

    let (first, second) = (first.freeze().unwrap(), second.freeze().unwrap());

    assert_eq!(first.as_bytes(), second.as_bytes());
}

/// An edge given as certain and as possible is one certain edge, and edges of another hop word or mechanism stand beside it.
///
/// Scenario: between two files, in one direction, an edge at import by an import statement is given as possible, then as certain, then as possible again; an edge later by an import statement and an edge at import by a parent package are each given once, as possible.
///
/// Expected behavior:
/// - the graph holds 3 edges;
/// - the edge at import by an import statement is certain;
/// - the other two are possible.
#[test]
fn an_edge_given_as_certain_and_as_possible_is_one_certain_edge() {
    let mut builder = Builder::default();
    builder.file("a.py", Kind::Source);
    builder.file("b.py", Kind::Source);
    builder.edge(
        "a.py",
        "b.py",
        Certainty::Possible,
        Loads::AtImport,
        STATEMENT,
        None,
    );
    builder.edge(
        "a.py",
        "b.py",
        Certainty::Certain,
        Loads::AtImport,
        STATEMENT,
        None,
    );
    builder.edge(
        "a.py",
        "b.py",
        Certainty::Possible,
        Loads::AtImport,
        STATEMENT,
        None,
    );
    builder.edge(
        "a.py",
        "b.py",
        Certainty::Possible,
        Loads::Later,
        STATEMENT,
        None,
    );
    builder.edge(
        "a.py",
        "b.py",
        Certainty::Possible,
        Loads::AtImport,
        "parent package",
        None,
    );

    let snapshot = builder.freeze().unwrap();

    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let a = graph.file("a.py").unwrap();
    let manner: Vec<_> = graph
        .edges_from(a)
        .map(|edge| {
            (
                graph.label(edge.mechanism).unwrap(),
                edge.loads,
                edge.certainty,
            )
        })
        .collect();
    assert_eq!(graph.edge_count(), 3);
    assert_eq!(manner[0], (STATEMENT, Loads::AtImport, Certainty::Certain));
    assert_eq!(
        manner[1..],
        [
            (STATEMENT, Loads::Later, Certainty::Possible),
            ("parent package", Loads::AtImport, Certainty::Possible)
        ]
    );
}
