// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the builder: what a freeze makes of content given twice or out of its order, and each thing that makes no graph, in the order in which a freeze looks for it.

use super::{BuildError, Builder};
use crate::{Certainty, Graph, Head, Kind, Loads};

/// The label that these tests give their edges.
const STATEMENT: &str = "import statement";

/// Gives `builder` a certain edge at import, by an import statement.
fn edge(builder: &mut Builder, from: &str, to: &str) {
    builder.edge(from, to, Certainty::Certain, Loads::AtImport, STATEMENT);
}

/// A content that makes no graph: what gives it to a builder, and the
/// refusal that a freeze owes it.
type Refused = (fn(&mut Builder), BuildError);

/// Returns the refusal of `given` once it is frozen.
fn refused(given: fn(&mut Builder)) -> Option<BuildError> {
    let mut builder = Builder::default();
    given(&mut builder);
    builder.freeze().err()
}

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
    );
    builder.edge(
        "a.py",
        "b.py",
        Certainty::Certain,
        Loads::AtImport,
        STATEMENT,
    );
    builder.edge(
        "a.py",
        "b.py",
        Certainty::Possible,
        Loads::AtImport,
        STATEMENT,
    );
    builder.edge("a.py", "b.py", Certainty::Possible, Loads::Later, STATEMENT);
    builder.edge(
        "a.py",
        "b.py",
        Certainty::Possible,
        Loads::AtImport,
        "parent package",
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

/// Gives `builder` four files, `a.py`, `m.py`, `q.py` and `z.py`.
fn four_files(builder: &mut Builder) {
    for path in ["z.py", "q.py", "a.py", "m.py"] {
        builder.file(path, Kind::Source);
    }
}

/// Gives `builder` two files of both kinds, `z.py` before `a.py`.
fn both_kinds(builder: &mut Builder) {
    for path in ["z.py", "a.py"] {
        builder.file(path, Kind::Source);
        builder.file(path, Kind::Test);
    }
}

/// Gives `builder` one file, and edges from `z.py` and to `a.py`, no files.
fn edges_of_strangers(builder: &mut Builder) {
    builder.file("m.py", Kind::Source);
    edge(builder, "z.py", "m.py");
    edge(builder, "m.py", "a.py");
}

/// Gives `builder` the units `z` and `a`, each twice.
fn units_twice(builder: &mut Builder) {
    for unit in ["z", "a", "z", "a"] {
        builder.unit(unit, &[]);
    }
}

/// Gives `builder` one file, and a unit that holds it between `z.py` and
/// `a.py`, no files.
fn unit_of_strangers(builder: &mut Builder) {
    builder.file("m.py", Kind::Source);
    builder.unit("u", &["z.py", "m.py", "a.py"]);
}

/// Gives `builder` four files, and the units `o` and `n` of `a.py` and
/// `z.py`, and `m` of `a.py`.
fn files_in_three_units(builder: &mut Builder) {
    four_files(builder);
    builder.unit("o", &["a.py", "z.py"]);
    builder.unit("n", &["a.py", "z.py"]);
    builder.unit("m", &["a.py"]);
}

/// Gives `builder` module names for `z.py` and `a.py`, no files.
fn modules_of_strangers(builder: &mut Builder) {
    builder.module("z.py", "z");
    builder.module("a.py", "a");
}

/// Gives `builder` four files, and two module names each for `z.py` and
/// `a.py`.
fn two_modules_each(builder: &mut Builder) {
    four_files(builder);
    for (path, module) in [("z.py", "z"), ("z.py", "y"), ("a.py", "b"), ("a.py", "c")] {
        builder.module(path, module);
    }
}

/// Gives `builder` four files, two named `z` and two named `a`.
fn one_module_twice(builder: &mut Builder) {
    four_files(builder);
    for (path, module) in [("m.py", "z"), ("q.py", "z"), ("a.py", "a"), ("z.py", "a")] {
        builder.module(path, module);
    }
}

/// Each thing that makes no graph is refused with its own error, which names what comes first in order.
///
/// Scenario: the members are 8 contents, each with one kind of fault planted twice, the later one in order given first: two files of both kinds; an edge from and an edge to paths that are no files; two pairs of units of one name; a unit that holds two paths that are no files; two files in two units, one of them in a third; module names given to two paths that are no files; two files given two module names each; and two module names given to two files each.
///
/// Expected behavior:
/// - a graph with none of these, whose one file, one edge and one unit's file are each given twice, freezes;
/// - each content is refused with the error of its fault, which names the path, the unit or the module name that comes first in order: `a.py` and not `z.py`, the units `m` and `n` and not `o`, the module name `a` and not `z`.
#[test]
fn each_thing_that_makes_no_graph_is_refused_with_what_comes_first_in_order() {
    let text = |text: &str| text.to_owned();
    let path = text("a.py");
    let cases: [Refused; 8] = [
        (both_kinds, BuildError::Kinds { path: path.clone() }),
        (edges_of_strangers, BuildError::Edge { path: path.clone() }),
        (units_twice, BuildError::Named { unit: text("a") }),
        (
            unit_of_strangers,
            BuildError::Unit {
                unit: text("u"),
                path: path.clone(),
            },
        ),
        (
            files_in_three_units,
            BuildError::Shared {
                path: path.clone(),
                unit: text("m"),
                other: text("n"),
            },
        ),
        (
            modules_of_strangers,
            BuildError::Module { path: path.clone() },
        ),
        (two_modules_each, BuildError::Modules { path }),
        (
            one_module_twice,
            BuildError::Ambiguous { module: text("a") },
        ),
    ];

    let control = refused(|builder| {
        builder.file("a.py", Kind::Source);
        builder.file("a.py", Kind::Source);
        builder.unit("u", &["a.py", "a.py"]);
        builder.module("a.py", "a");
        edge(builder, "a.py", "a.py");
        edge(builder, "a.py", "a.py");
    });

    assert_eq!(control, None);
    for (given, expected) in cases {
        assert_eq!(refused(given), Some(expected));
    }
}

/// Gives `builder` three files, and each fault from the one at `first` to
/// the one at `last`, in the order in which a freeze looks for them.
fn faults(builder: &mut Builder, first: usize, last: usize) {
    let faults: [fn(&mut Builder); 9] = [
        |builder| {
            builder.file("k.py", Kind::Source);
            builder.file("k.py", Kind::Test);
        },
        |builder| edge(builder, "a.py", "nowhere.py"),
        |builder| {
            builder.unit("twice", &[]);
            builder.unit("twice", &[]);
        },
        |builder| builder.unit("stray", &["nowhere.py"]),
        |builder| {
            builder.unit("one", &["a.py"]);
            builder.unit("two", &["a.py"]);
        },
        |builder| builder.module("nowhere.py", "nowhere"),
        |builder| {
            builder.module("a.py", "a");
            builder.module("a.py", "also");
        },
        |builder| {
            builder.module("b.py", "same");
            builder.module("c.py", "same");
        },
        |builder| {
            for label in 0..=65_536 {
                let label = label.to_string();
                builder.edge("a.py", "b.py", Certainty::Certain, Loads::AtImport, &label);
            }
        },
    ];
    for path in ["a.py", "b.py", "c.py"] {
        builder.file(path, Kind::Source);
    }
    for fault in &faults[first..=last] {
        fault(builder);
    }
}

/// A freeze looks for what makes no graph in one order, through its last step.
///
/// Scenario: the members are 9 contents of three files. The first holds one fault of each of the first 8 kinds, and each of the next 7 holds one kind fewer, the kind that the one before it was refused for; the ninth holds the eighth kind, a module name of two files, and the last kind, 65,537 labels.
///
/// Expected behavior:
/// - the first 8 contents are refused, in turn, as `Kinds`, `Edge`, `Named`, `Unit`, `Shared`, `Module`, `Modules` and `Ambiguous`;
/// - the ninth is refused as `Ambiguous` too, and not as `TooLarge`.
#[test]
fn a_freeze_looks_for_what_makes_no_graph_in_one_order_through_its_last_step() {
    let text = |text: &str| text.to_owned();
    let path = text("nowhere.py");
    let ambiguous = BuildError::Ambiguous {
        module: text("same"),
    };
    let expected = [
        (0, 7, BuildError::Kinds { path: text("k.py") }),
        (1, 7, BuildError::Edge { path: path.clone() }),
        (
            2,
            7,
            BuildError::Named {
                unit: text("twice"),
            },
        ),
        (
            3,
            7,
            BuildError::Unit {
                unit: text("stray"),
                path: path.clone(),
            },
        ),
        (
            4,
            7,
            BuildError::Shared {
                path: text("a.py"),
                unit: text("one"),
                other: text("two"),
            },
        ),
        (5, 7, BuildError::Module { path }),
        (6, 7, BuildError::Modules { path: text("a.py") }),
        (7, 7, ambiguous.clone()),
        (7, 8, ambiguous),
    ];

    for (first, last, expected) in expected {
        let mut builder = Builder::default();
        faults(&mut builder, first, last);

        assert_eq!(
            builder.freeze().err(),
            Some(expected),
            "faults {first} to {last}"
        );
    }
}

/// A graph of 65,536 labels freezes, and one of 65,537 is refused as too large.
///
/// Scenario: two graphs of one file are given edges from the file to itself, each by a label of its own: 65,536 of them, as many as the two bytes of an edge's mechanism tell apart, and one more.
///
/// Expected behavior:
/// - the graph of 65,536 labels freezes, and holds 65,536 mechanisms;
/// - the graph of 65,537 labels is refused as `TooLarge`.
#[test]
fn a_graph_of_65_536_labels_freezes_and_one_of_65_537_is_refused_as_too_large() {
    let labelled = |labels: u32| {
        let mut builder = Builder::default();
        builder.file("a.py", Kind::Source);
        for label in 0..labels {
            let label = label.to_string();
            builder.edge("a.py", "a.py", Certainty::Certain, Loads::AtImport, &label);
        }
        builder.freeze()
    };

    let (fits, one_more) = (labelled(65_536), labelled(65_537));

    let fits = fits.unwrap();
    assert_eq!(Graph::<Head>::of(&fits).mechanisms().len(), 65_536);
    assert_eq!(one_more.err(), Some(BuildError::TooLarge));
}
