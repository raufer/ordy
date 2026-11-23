// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each thing that makes no graph, with what a freeze names of it, and the order in which a freeze looks for them.

use super::given::edge;
use crate::build::intern::Interner;
use crate::{BuildError, Builder, Certainty, Graph, Head, Kind, Loads};

/// A content that makes no graph: what gives it to a builder, and the
/// refusal that a freeze owes it.
type Refused = (fn(&mut Builder), BuildError);

/// Returns the refusal of `given` once it is frozen.
fn refused(given: fn(&mut Builder)) -> Option<BuildError> {
    let mut builder = Builder::default();
    given(&mut builder);
    builder.freeze().err()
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

/// Gives `builder` four files, the empty module name for `z.py`, and a
/// module name of two dots in a row for `a.py`.
fn hollow_modules(builder: &mut Builder) {
    four_files(builder);
    builder.module("z.py", "");
    builder.module("a.py", "a..b");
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
/// Scenario: the members are 9 contents, each with one kind of fault planted twice, the later one in order given first: two files of both kinds; an edge from and an edge to paths that are no files; two pairs of units of one name; a unit that holds two paths that are no files; two files in two units, one of them in a third; module names given to two paths that are no files; two files given a module name with an empty part; two files given two module names each; and two module names given to two files each.
///
/// Expected behavior:
/// - a graph with none of these, whose one file, one edge and one unit's file are each given twice, freezes;
/// - each content is refused with the error of its fault, which names the path, the unit or the module name that comes first in order: `a.py` and not `z.py`, the units `m` and `n` and not `o`, the module name `a` and not `z`.
#[test]
fn each_thing_that_makes_no_graph_is_refused_with_what_comes_first_in_order() {
    let text = |text: &str| text.to_owned();
    let path = text("a.py");
    let cases: [Refused; 9] = [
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
        (
            hollow_modules,
            BuildError::EmptyPart {
                path: path.clone(),
                module: text("a..b"),
            },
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
    let faults: [fn(&mut Builder); 10] = [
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
        |builder| builder.module("c.py", "c."),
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
/// Scenario: the members are 10 contents of three files. The first holds one fault of each of the first 9 kinds, and each of the next 8 holds one kind fewer, the kind that the one before it was refused for; the tenth holds the ninth kind, a module name of two files, and the last kind, 65,537 labels.
///
/// Expected behavior:
/// - the first 9 contents are refused, in turn, as `Kinds`, `Edge`, `Named`, `Unit`, `Shared`, `Module`, `EmptyPart`, `Modules` and `Ambiguous`;
/// - the tenth is refused as `Ambiguous` too, and not as `TooLarge`.
#[test]
fn a_freeze_looks_for_what_makes_no_graph_in_one_order_through_its_last_step() {
    let text = |text: &str| text.to_owned();
    let path = text("nowhere.py");
    let unit = BuildError::Unit {
        unit: text("stray"),
        path: path.clone(),
    };
    let shared = BuildError::Shared {
        path: text("a.py"),
        unit: text("one"),
        other: text("two"),
    };
    let hollow = BuildError::EmptyPart {
        path: text("c.py"),
        module: text("c."),
    };
    let ambiguous = BuildError::Ambiguous {
        module: text("same"),
    };
    let expected = [
        (0, 8, BuildError::Kinds { path: text("k.py") }),
        (1, 8, BuildError::Edge { path: path.clone() }),
        (
            2,
            8,
            BuildError::Named {
                unit: text("twice"),
            },
        ),
        (3, 8, unit),
        (4, 8, shared),
        (5, 8, BuildError::Module { path }),
        (6, 8, hollow),
        (7, 8, BuildError::Modules { path: text("a.py") }),
        (8, 8, ambiguous.clone()),
        (8, 9, ambiguous),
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
/// - the graph of 65,536 labels freezes, and its bytes open as a graph of 65,536 mechanisms;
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
    let opened = Graph::<Head>::open(fits.as_bytes()).unwrap();
    assert_eq!(opened.mechanisms().len(), 65_536);
    assert_eq!(one_more.err(), Some(BuildError::TooLarge));
}

/// A module name that is empty or has an empty part is refused, and a name of whole parts is not.
///
/// Scenario: the members are 7 module names, each given to the one file of a graph of its own: the empty name, `.`, `.a`, `a.` and `a..b`; then `a` and `a.b`.
///
/// Expected behavior:
/// - each of the first five is refused as `EmptyPart`, with the file's path and the name;
/// - `a` and `a.b` freeze.
#[test]
fn a_module_name_that_is_empty_or_has_an_empty_part_is_refused_and_a_name_of_whole_parts_is_not() {
    let named = |module: &str| {
        let mut builder = Builder::default();
        builder.file("a.py", Kind::Source);
        builder.module("a.py", module);
        builder.freeze().err()
    };

    for module in ["", ".", ".a", "a.", "a..b"] {
        let refused = BuildError::EmptyPart {
            path: "a.py".to_owned(),
            module: module.to_owned(),
        };
        assert_eq!(named(module), Some(refused), "{module}");
    }
    for module in ["a", "a.b"] {
        assert_eq!(named(module), None, "{module}");
    }
}

/// A builder that keeps as many paths as it can keeps no further one, and its freeze is refused as too large.
///
/// Scenario: two builders keep 2 paths at most, where a builder keeps as many as there are numbers of 4 bytes below the last, which stands for none. Each is given 2 files, the first of them twice; the second is then given a third file.
///
/// Expected behavior:
/// - the first freezes, to a graph of 2 files;
/// - the second is refused as `TooLarge`.
#[test]
fn a_builder_that_keeps_as_many_paths_as_it_can_is_refused_as_too_large_at_one_more() {
    let given = |paths: &[&str]| {
        let mut builder = Builder {
            paths: Interner::keeping(2),
            ..Builder::default()
        };
        for path in paths {
            builder.file(path, Kind::Source);
        }
        builder.freeze()
    };

    let fits = given(&["a.py", "b.py", "a.py"]);
    let one_more = given(&["a.py", "b.py", "a.py", "c.py"]);

    let fits = fits.unwrap();
    assert_eq!(Graph::<Head>::of(&fits).files().len(), 2);
    assert_eq!(one_more.err(), Some(BuildError::TooLarge));
}
