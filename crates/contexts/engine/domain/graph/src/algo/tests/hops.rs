// SPDX-License-Identifier: MIT OR Apache-2.0
//! The edge that a hop shows where several join its files at one hop word and one certainty: one that keeps a line before one that keeps none (3.11 of `docs/spec/graph.md`).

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
