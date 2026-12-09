// SPDX-License-Identifier: MIT OR Apache-2.0
//! The line that a freeze keeps for an edge, an edge into an external package and a missing import, of the lines that each is given with (2.32, 2.33 and 2.35 of `docs/spec/graph.md`).

use std::num::NonZeroU32;

use super::given::STATEMENT;
use crate::Fails;
use crate::line::numbered as line;
use crate::{Builder, Certainty, Graph, Head, Kind, Loads, Snapshot};

/// The label of the second mechanism that these tests give their edges.
const PACKAGE: &str = "parent package";

/// The three hop words.
const HOP_WORDS: [Loads; 3] = [Loads::AtImport, Loads::Later, Loads::ForTypes];

/// Returns a builder that holds the source files at `paths`.
fn files(paths: &[&str]) -> Builder {
    let mut builder = Builder::default();
    for path in paths {
        builder.file(path, Kind::Source);
    }
    builder
}

/// Returns each edge that goes from `a.py` in the graph of `snapshot`, as
/// the path that it goes to, its certainty, its hop word, its label and
/// the line that it keeps, by the path, then the label, then the hop word:
/// the order that these tests write them in.
fn kept(snapshot: &Snapshot) -> Vec<(&str, Certainty, Loads, &str, Option<NonZeroU32>)> {
    let graph: Graph<'_, Head> = Graph::of(snapshot);
    let from = graph.file("a.py").unwrap();
    let mut kept: Vec<_> = graph
        .edges_from(from)
        .map(|edge| {
            (
                graph.path(edge.to).unwrap(),
                edge.certainty,
                edge.loads,
                graph.label(edge.mechanism).unwrap(),
                graph.line(edge),
            )
        })
        .collect();
    kept.sort_unstable_by_key(|(to, _, loads, label, _)| (*to, *label, *loads));
    kept
}

/// An edge that is given on several lines keeps the least of them, in whatever order they are given.
///
/// Scenario: from `a.py` to `b.py`, an edge at import by an import statement is given as certain on the lines 14, 5 and 9, an edge later by an import statement on line 30 alone, and an edge at import by a parent package on the lines 9 and 12. A second builder is given the same six in the opposite order.
///
/// Expected behavior:
/// - the edge at import by an import statement keeps line 5, the least of 14, 5 and 9;
/// - the edge later keeps line 30, and the edge by a parent package line 9: each of three edges between the two files keeps its own line;
/// - the second builder freezes to the same bytes.
#[test]
fn an_edge_given_on_several_lines_keeps_the_least_of_them_in_whatever_order() {
    let given = [
        (Loads::AtImport, STATEMENT, 14),
        (Loads::AtImport, PACKAGE, 9),
        (Loads::AtImport, STATEMENT, 5),
        (Loads::Later, STATEMENT, 30),
        (Loads::AtImport, PACKAGE, 12),
        (Loads::AtImport, STATEMENT, 9),
    ];
    let frozen = |order: &mut dyn Iterator<Item = &(Loads, &str, u32)>| {
        let mut builder = files(&["a.py", "b.py"]);
        for (loads, label, number) in order {
            let certain = Certainty::Certain;
            builder.edge("a.py", "b.py", certain, *loads, label, line(*number));
        }
        builder.freeze().unwrap()
    };

    let snapshot = frozen(&mut given.iter());
    let reversed = frozen(&mut given.iter().rev());

    let edge = |loads, label, number| ("b.py", Certainty::Certain, loads, label, line(number));
    assert_eq!(
        kept(&snapshot),
        [
            edge(Loads::AtImport, STATEMENT, 5),
            edge(Loads::Later, STATEMENT, 30),
            edge(Loads::AtImport, PACKAGE, 9),
        ]
    );
    assert_eq!(snapshot.as_bytes(), reversed.as_bytes());
}

/// A certain edge keeps the least line that it is given with as certain, and a possible edge the least of all, at each hop word.
///
/// Scenario: the members are the three hop words. At each, from `a.py`, an edge to `b.py` is given as possible on line 4, then as certain on the lines 11 and 8; an edge to `c.py` as certain on line 9, then as possible on line 2; and an edge to `d.py` as possible on the lines 10 and 3.
///
/// Expected behavior:
/// - at each hop word, the edge to `b.py` is certain and keeps line 8: neither 4, where it is given as possible, nor 11;
/// - the edge to `c.py` is certain and keeps line 9: the possible giving on line 2, given after it, lends it nothing;
/// - the edge to `d.py` is possible and keeps line 3, the lesser of its two lines.
#[test]
fn a_certain_edge_keeps_the_least_line_given_as_certain_and_a_possible_edge_the_least_of_all() {
    let (certain, possible) = (Certainty::Certain, Certainty::Possible);
    let given = [
        ("b.py", possible, 4),
        ("b.py", certain, 11),
        ("b.py", certain, 8),
        ("c.py", certain, 9),
        ("c.py", possible, 2),
        ("d.py", possible, 10),
        ("d.py", possible, 3),
    ];

    for loads in HOP_WORDS {
        let mut builder = files(&["a.py", "b.py", "c.py", "d.py"]);
        for (to, certainty, number) in given {
            builder.edge("a.py", to, certainty, loads, STATEMENT, line(number));
        }

        let snapshot = builder.freeze().unwrap();

        let expected = [
            ("b.py", certain, loads, STATEMENT, line(8)),
            ("c.py", certain, loads, STATEMENT, line(9)),
            ("d.py", possible, loads, STATEMENT, line(3)),
        ];
        assert_eq!(kept(&snapshot), expected, "{loads:?}");
    }
}

/// An edge that is given with no statement keeps no line, and none is made up for it.
///
/// Scenario: from `a.py`, each edge at import by an import statement: to `b.py` it is given once, with no line; to `c.py` as certain with no line and as certain on line 7; to `d.py` as certain with no line and as possible on line 4; to `e.py` as possible on line 6 and as possible with no line; to `f.py` on line 1 and on line 2; and to `g.py` with no line and on the last line that a number of 4 bytes counts, 4,294,967,295.
///
/// Expected behavior:
/// - the edge to `b.py` keeps no line;
/// - the edge to `c.py` keeps line 7: the giving with no line lends none, and takes none away;
/// - the edge to `d.py` is certain and keeps no line: nothing gives it as certain on a line, and line 4, where it is given as possible, is not taken;
/// - the edge to `e.py` is possible and keeps line 6;
/// - the edge to `f.py` keeps line 1, and the edge to `g.py` line 4,294,967,295: the first line and the last are each a line, and neither stands for none.
#[test]
fn an_edge_given_with_no_statement_keeps_no_line_and_none_is_made_up() {
    let (certain, possible) = (Certainty::Certain, Certainty::Possible);
    let given = [
        ("b.py", certain, None),
        ("c.py", certain, None),
        ("c.py", certain, line(7)),
        ("d.py", certain, None),
        ("d.py", possible, line(4)),
        ("e.py", possible, line(6)),
        ("e.py", possible, None),
        ("f.py", certain, line(2)),
        ("f.py", certain, line(1)),
        ("g.py", certain, None),
        ("g.py", certain, line(u32::MAX)),
    ];
    let paths = ["a.py", "b.py", "c.py", "d.py", "e.py", "f.py", "g.py"];
    let mut builder = files(&paths);
    for (to, certainty, on) in given {
        builder.edge("a.py", to, certainty, Loads::AtImport, STATEMENT, on);
    }

    let snapshot = builder.freeze().unwrap();

    let edge = |to, certainty, on| (to, certainty, Loads::AtImport, STATEMENT, on);
    assert_eq!(
        kept(&snapshot),
        [
            edge("b.py", certain, None),
            edge("c.py", certain, line(7)),
            edge("d.py", certain, None),
            edge("e.py", possible, line(6)),
            edge("f.py", certain, line(1)),
            edge("g.py", certain, line(4_294_967_295)),
        ]
    );
}

/// An edge into an external package and a missing import each keep the least line that they are given with, or none, at each hop word.
///
/// Scenario: the members are the three hop words. At each, `a.py` is given an edge into `httpx` on the lines 9 and 3, one into `attr` with no line, and one into `yaml` with no line and on line 5; and the missing import `pkg.gone` on the lines 20 and 6, `.rel` with no line, and `pkg.lost` on line 12 and with no line. The name `pkg` gives a package with no file. A second builder is given the same in the opposite order.
///
/// Expected behavior:
/// - at each hop word, the edge into `attr` keeps no line, the one into `httpx` line 3 and the one into `yaml` line 5;
/// - the missing import `.rel` keeps no line, `pkg.gone` line 6 and `pkg.lost` line 12;
/// - the second builder freezes to the same bytes.
#[test]
fn an_external_edge_and_a_missing_import_keep_their_least_line_or_none_at_each_hop_word() {
    let external = [
        ("httpx", 9),
        ("attr", 0),
        ("yaml", 0),
        ("httpx", 3),
        ("yaml", 5),
    ];
    let missing = [
        ("pkg.gone", 20),
        (".rel", 0),
        ("pkg.lost", 12),
        ("pkg.gone", 6),
        ("pkg.lost", 0),
    ];

    for loads in HOP_WORDS {
        let frozen = |turned: bool| {
            let mut builder = files(&["a.py"]);
            builder.package("pkg");
            let (mut external, mut missing) = (external, missing);
            if turned {
                external.reverse();
                missing.reverse();
            }
            for (package, number) in external {
                builder.external("a.py", package, loads, line(number));
            }
            for (name, number) in missing {
                builder.missing("a.py", name, loads, line(number), Fails::default());
            }
            builder.freeze().unwrap()
        };

        let (snapshot, turned) = (frozen(false), frozen(true));

        let graph: Graph<'_, Head> = Graph::of(&snapshot);
        let from = graph.file("a.py").unwrap();
        let entered: Vec<_> = graph
            .externals_from(from)
            .map(|edge| {
                (
                    graph.import_root(edge.package).unwrap(),
                    graph.external_line(edge),
                )
            })
            .collect();
        let written: Vec<_> = graph
            .missing_from(from)
            .map(|import| (import.name, graph.missing_line(import)))
            .collect();
        assert_eq!(
            entered,
            [("attr", None), ("httpx", line(3)), ("yaml", line(5))],
            "{loads:?}"
        );
        assert_eq!(
            written,
            [
                (".rel", None),
                ("pkg.gone", line(6)),
                ("pkg.lost", line(12))
            ],
            "{loads:?}"
        );
        assert_eq!(snapshot.as_bytes(), turned.as_bytes(), "{loads:?}");
    }
}

/// What a file keeps of one external package and of one missing name stands by its hop word, whatever lines it keeps, and the bytes so written open.
///
/// Scenario: `a.py` is given edges into `numpy` on lines that fall as the hop words rise: at import on the lines 61 and 40, later on line 17, and for types only on the lines 50 and 2; and the missing import `pkg.gone` at import on line 33, later on line 8 and for types only on line 5. The name `pkg` gives a package with no file. The snapshot's bytes are then opened as any bytes are.
///
/// Expected behavior:
/// - the bytes open;
/// - the edges into `numpy` are three, at import, later and for types only in that order, and keep the lines 40, 17 and 2;
/// - the missing imports of `pkg.gone` are three, in the same order of hop words, and keep the lines 33, 8 and 5.
#[test]
fn what_a_file_keeps_of_one_package_and_of_one_missing_name_stands_by_hop_word_whatever_its_lines()
{
    let (at_import, later, for_types) = (Loads::AtImport, Loads::Later, Loads::ForTypes);
    let entering = [
        (for_types, 50),
        (at_import, 61),
        (later, 17),
        (for_types, 2),
        (at_import, 40),
    ];
    let missing = [(later, 8), (for_types, 5), (at_import, 33)];
    let mut builder = files(&["a.py"]);
    builder.package("pkg");
    for (loads, number) in entering {
        builder.external("a.py", "numpy", loads, line(number));
    }
    for (loads, number) in missing {
        builder.missing("a.py", "pkg.gone", loads, line(number), Fails::default());
    }

    let snapshot = builder.freeze().unwrap();
    let opened = Snapshot::open(snapshot.as_bytes().to_vec()).map(|_| ());

    assert_eq!(opened, Ok(()));
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let from = graph.file("a.py").unwrap();
    let entered: Vec<_> = graph
        .externals_from(from)
        .map(|edge| {
            let root = graph.import_root(edge.package).unwrap();
            (root, edge.loads, graph.external_line(edge))
        })
        .collect();
    let written: Vec<_> = graph
        .missing_from(from)
        .map(|import| (import.name, import.loads, graph.missing_line(import)))
        .collect();
    assert_eq!(
        entered,
        [
            ("numpy", at_import, line(40)),
            ("numpy", later, line(17)),
            ("numpy", for_types, line(2)),
        ]
    );
    assert_eq!(
        written,
        [
            ("pkg.gone", at_import, line(33)),
            ("pkg.gone", later, line(8)),
            ("pkg.gone", for_types, line(5)),
        ]
    );
}
