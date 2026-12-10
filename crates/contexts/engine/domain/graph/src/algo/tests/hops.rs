// SPDX-License-Identifier: MIT OR Apache-2.0
//! The edge that a hop shows where several join its files at one hop word: a certain one before a possible one, then one that keeps a line before one that keeps none, then one by an import statement before any other (3.11 of `docs/spec/graph.md`).

use std::num::NonZeroU32;

use crate::{Builder, Certainty, Followed, Graph, Head, Hop, Kind, Loads, Point, Set};

/// A hop shows an edge that keeps a line before one that keeps none, where both join its files at one hop word and one certainty; the hop word and the certainty still come first.
///
/// Scenario: `t.py` reaches `c.py` by two certain edges at import, by `conftest` with no line and by `import statement` on line 7; `t.py` reaches `p.py` certainly at import by `parent package` with no line, and certainly later by `import statement` on line 9. The witnesses from `t.py` to `c.py` and to `p.py`, up to `mentioned`.
///
/// Expected behavior:
/// - the hop to `c.py` shows the edge by `import statement` on line 7, though `conftest` comes first by its label;
/// - the hop to `p.py` shows the edge by `parent package` at import, which keeps no line, since an edge at import comes before one that loads later.
#[test]
fn a_hop_shows_an_edge_that_keeps_a_line_before_one_that_keeps_none() {
    let mut builder = Builder::default();
    for file in ["t.py", "c.py", "p.py"] {
        builder.file(file, Kind::Source);
    }
    let (certain, at_import) = (Certainty::Certain, Loads::AtImport);
    builder.edge("t.py", "c.py", certain, at_import, "conftest", None);
    builder.edge(
        "t.py",
        "c.py",
        certain,
        at_import,
        "import statement",
        NonZeroU32::new(7),
    );
    builder.edge("t.py", "p.py", certain, at_import, "parent package", None);
    builder.edge(
        "t.py",
        "p.py",
        certain,
        Loads::Later,
        "import statement",
        NonZeroU32::new(9),
    );
    let snapshot = builder.freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let shown = |to: &str| {
        let ends =
            |names: &[&str]| Set::of_files(names.iter().filter_map(|name| graph.file(name)), []);
        let followed = Followed::up_to(Point::Mentioned);
        let witness = graph
            .witness(&ends(&["t.py"]), &ends(&[to]), &followed, &ends(&[]))
            .unwrap();
        match witness.hops.as_slice() {
            [Hop::File(edge)] => Some((
                edge.loads,
                graph.label(edge.mechanism),
                graph.line(*edge).map(NonZeroU32::get),
            )),
            _ => None,
        }
    };

    assert_eq!(
        shown("c.py"),
        Some((Loads::AtImport, Some("import statement"), Some(7)))
    );
    assert_eq!(
        shown("p.py"),
        Some((Loads::AtImport, Some("parent package"), None))
    );
}

/// A hop shows a certain edge before a possible one, where both join its files at one hop word, though only the possible one keeps a line: the certainty comes before the line.
///
/// Scenario: `t.py` reaches `c.py` at import by a certain edge by `conftest` with no line and by a possible edge by `string` on line 4. The chain from `t.py` to `c.py` on the possible graph, up to `mentioned`, which follows both.
///
/// Expected behavior:
/// - the one hop shows the certain edge by `conftest`, which keeps no line, and not the possible one, which keeps line 4.
#[test]
fn a_hop_shows_a_certain_edge_before_a_possible_one_that_keeps_a_line() {
    let mut builder = Builder::default();
    for file in ["t.py", "c.py"] {
        builder.file(file, Kind::Source);
    }
    let at_import = Loads::AtImport;
    builder.edge(
        "t.py",
        "c.py",
        Certainty::Certain,
        at_import,
        "conftest",
        None,
    );
    let line = NonZeroU32::new(4);
    builder.edge(
        "t.py",
        "c.py",
        Certainty::Possible,
        at_import,
        "string",
        line,
    );
    let snapshot = builder.freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let ends = |names: &[&str]| Set::of_files(names.iter().filter_map(|name| graph.file(name)), []);
    let view = graph.view(Certainty::Possible, &Followed::up_to(Point::Mentioned));

    let chains = view.chains(&ends(&["t.py"]), &ends(&["c.py"]), &ends(&[]));

    let shown: Vec<_> = chains
        .iter()
        .map(|chain| match chain.hops.as_slice() {
            [Hop::File(edge)] => Some((
                edge.certainty,
                graph.label(edge.mechanism),
                graph.line(*edge).map(NonZeroU32::get),
            )),
            _ => None,
        })
        .collect();
    assert_eq!(shown, [Some((Certainty::Certain, Some("conftest"), None))]);
}

/// A hop shows an edge by an import statement before one by any other mechanism, where both join its files at one hop word and one certainty and each keeps a line, whatever the labels' order.
///
/// Scenario: `a.py` reaches `b.py` by two certain edges at import that keep a line: by `declared` on line 32 and by `import statement` on line 2. The witness from `a.py` to `b.py`, up to `mentioned`.
///
/// Expected behavior:
/// - the one hop shows the edge by `import statement` on line 2, though `declared` comes first by its label.
#[test]
fn a_hop_shows_an_import_statement_before_another_mechanism_of_equal_standing() {
    let mut builder = Builder::default();
    for file in ["a.py", "b.py"] {
        builder.file(file, Kind::Source);
    }
    let (certain, at_import) = (Certainty::Certain, Loads::AtImport);
    builder.edge(
        "a.py",
        "b.py",
        certain,
        at_import,
        "declared",
        NonZeroU32::new(32),
    );
    let statement = NonZeroU32::new(2);
    builder.edge(
        "a.py",
        "b.py",
        certain,
        at_import,
        "import statement",
        statement,
    );
    let snapshot = builder.freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let ends = |names: &[&str]| Set::of_files(names.iter().filter_map(|name| graph.file(name)), []);
    let followed = Followed::up_to(Point::Mentioned);

    let witness = graph.witness(&ends(&["a.py"]), &ends(&["b.py"]), &followed, &ends(&[]));

    let shown = witness.map(|witness| match witness.hops.as_slice() {
        [Hop::File(edge)] => Some((
            graph.label(edge.mechanism),
            graph.line(*edge).map(NonZeroU32::get),
        )),
        _ => None,
    });
    assert_eq!(shown, Some(Some((Some("import statement"), Some(2)))));
}
