// SPDX-License-Identifier: MIT OR Apache-2.0
//! A regular package, a module, a namespace package and its portions, under roots that are given, so that the one order given is the one allowed and each name gives what Python takes first on that path (2.19, 2.20, 2.26, 2.27 and 2.36 to 2.38 of `docs/spec/graph.md`).

use super::super::{IMPORT_STATEMENT, PARENT_PACKAGE};
use super::{built, defines, from, given, lacks, linked, loaded, module, says};
use crate::{Certainty, Given, Graph, Head, Loads};

/// The edge that a statement at the top level gives as certain, to `to`,
/// by the label `label`.
fn certain<'given>(
    to: &'given str,
    label: &'given str,
) -> (&'given str, Certainty, Loads, &'given str) {
    (to, Certainty::Certain, Loads::AtImport, label)
}

/// A package whose `__init__.py` binds `__path__` takes every folder of its name, and under given roots its first `__init__.py` alone is run.
///
/// Scenario: the roots `r1`, `r2` and `r3` are given. `r1/pkg/__init__.py` binds `__path__` by an assignment at its top level and stands beside `r1/pkg/a.py`; `r2/pkg/__init__.py` binds nothing and stands beside `r2/pkg/b.py`; `r3/pkg/c.py` stands in a folder with no `__init__.py`. `r1/app.py` holds `import pkg.a`, `import pkg.b` and `import pkg.c`.
///
/// Expected behavior:
/// - `app.py` loads the three modules, each in its own portion, by an import statement, and `r1/pkg/__init__.py` by a parent package, each edge certain, and no edge goes to `r2/pkg/__init__.py`;
/// - `r2/pkg/__init__.py` has no module name, and `r2/pkg/b.py` and `r3/pkg/c.py` are `pkg.b` and `pkg.c`;
/// - the name `pkg` gives `r1/pkg/__init__.py` alone.
#[test]
fn a_package_that_extends_its_path_takes_every_folder_of_its_name_and_its_first_init_alone_runs() {
    let extends = says(vec![], vec![defines("__path__", &[])]);
    let app = says(
        vec![module("pkg.a"), module("pkg.b"), module("pkg.c")],
        vec![],
    );
    let empty = || says(vec![], vec![]);
    let files = [
        ("r1/app.py", app),
        ("r1/pkg/__init__.py", extends),
        ("r1/pkg/a.py", empty()),
        ("r2/pkg/__init__.py", empty()),
        ("r2/pkg/b.py", empty()),
        ("r3/pkg/c.py", empty()),
    ];

    let snapshot = linked(&files, &["r1", "r2", "r3"]);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let expected = [
        certain("r1/pkg/__init__.py", PARENT_PACKAGE),
        certain("r1/pkg/a.py", IMPORT_STATEMENT),
        certain("r2/pkg/b.py", IMPORT_STATEMENT),
        certain("r3/pkg/c.py", IMPORT_STATEMENT),
    ];
    assert_eq!(loaded(&graph, "r1/app.py"), expected);
    let named = |path: &str| graph.file(path).and_then(|file| graph.module(file));
    assert_eq!(named("r2/pkg/__init__.py"), None);
    assert_eq!(named("r2/pkg/b.py"), Some("pkg.b"));
    assert_eq!(named("r3/pkg/c.py"), Some("pkg.c"));
    assert_eq!(
        Some(graph.gives("pkg")),
        graph.file("r1/pkg/__init__.py").map(Given::File)
    );
}

/// A regular package closes its name where it is found, whatever folders of its name stand before it and after it.
///
/// Scenario: the roots `r1`, `r2` and `r3` are given. `r1/pkg/x.py` stands in a folder with no `__init__.py`; `r2/pkg/__init__.py` binds nothing and stands beside `r2/pkg/a.py`; `r3/pkg/__init__.py` stands beside `r3/pkg/b.py`. `r1/app.py` holds `import pkg.a`, `import pkg.x` and `import pkg.b`.
///
/// Expected behavior:
/// - `app.py` loads `r2/pkg/a.py` and, on the way of each of its three statements, `r2/pkg/__init__.py`, each edge certain, and nothing under `r1/pkg` or `r3/pkg`;
/// - `pkg.x` and `pkg.b`, which the regular package lacks, are missing imports of `app.py`, and no external package is named.
#[test]
fn a_regular_package_closes_its_name_whatever_folders_stand_before_and_after_it() {
    let app = says(
        vec![module("pkg.a"), module("pkg.x"), module("pkg.b")],
        vec![],
    );
    let empty = || says(vec![], vec![]);
    let files = [
        ("r1/app.py", app),
        ("r1/pkg/x.py", empty()),
        ("r2/pkg/__init__.py", empty()),
        ("r2/pkg/a.py", empty()),
        ("r3/pkg/__init__.py", empty()),
        ("r3/pkg/b.py", empty()),
    ];

    let snapshot = linked(&files, &["r1", "r2", "r3"]);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let expected = [
        certain("r2/pkg/__init__.py", PARENT_PACKAGE),
        certain("r2/pkg/a.py", IMPORT_STATEMENT),
    ];
    assert_eq!(loaded(&graph, "r1/app.py"), expected);
    let app = graph.file("r1/app.py").unwrap();
    let missing: Vec<&str> = graph.missing_from(app).map(|import| import.name).collect();
    assert_eq!(missing, ["pkg.b", "pkg.x"]);
    assert_eq!(graph.externals().len(), 0);
}

/// A module closes its name and gives no portion, and in one place a package is taken before a module of its name.
///
/// Scenario: the roots `r1` and `r2` are given. `r1/m.py` is a module, and `r2/m/__init__.py` a package of its name with `r2/m/s.py`; `r1/k.py` stands beside the package `r1/k/__init__.py`; `r1/q/__init__.py` binds `__path__`, and `r2/q.py` is a module beside the folder `r2/q` with `r2/q/b.py`. `r1/app.py` holds `import m.s`, `import k` and `import q.b`.
///
/// Expected behavior:
/// - `app.py` loads `r1/m.py` on the way of its missing import `m.s`, which names no file, the package `r1/k/__init__.py` and not `r1/k.py`, and `r1/q/__init__.py` on the way, each edge certain;
/// - `m.s` is the one missing import, and `q.b`, a part that the namespace package `q` lacks since the place of the module `r2/q.py` gives no portion, is an external package named `q.b`.
#[test]
fn a_module_closes_its_name_and_gives_no_portion_and_a_package_is_taken_before_a_module() {
    let app = says(vec![module("m.s"), module("k"), module("q.b")], vec![]);
    let extends = says(vec![], vec![defines("__path__", &[])]);
    let empty = || says(vec![], vec![]);
    let files = [
        ("r1/app.py", app),
        ("r1/k.py", empty()),
        ("r1/k/__init__.py", empty()),
        ("r1/m.py", empty()),
        ("r1/q/__init__.py", extends),
        ("r2/m/__init__.py", empty()),
        ("r2/m/s.py", empty()),
        ("r2/q.py", empty()),
        ("r2/q/b.py", empty()),
    ];

    let snapshot = linked(&files, &["r1", "r2"]);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let expected = [
        certain("r1/k/__init__.py", IMPORT_STATEMENT),
        certain("r1/m.py", PARENT_PACKAGE),
        certain("r1/q/__init__.py", PARENT_PACKAGE),
    ];
    assert_eq!(loaded(&graph, "r1/app.py"), expected);
    let app = graph.file("r1/app.py").unwrap();
    let missing: Vec<&str> = graph.missing_from(app).map(|import| import.name).collect();
    assert_eq!(missing, ["m.s"]);
    let external: Vec<&str> = graph
        .externals()
        .filter_map(|id| graph.external_name(id))
        .collect();
    assert_eq!(external, ["q.b"]);
}

/// A part that a namespace package lacks names an external package by its dotted name down to that part, whose import root is its first part.
///
/// Scenario: the top is the one root given. `zope/interface/__init__.py` is a regular package in the folder `zope`, which has no `__init__.py`, and `zope/interface/sub.py` holds `from .. import event`. `app.py` holds, on the lines 1 to 4, `import zope.event.tests`, `from zope import schema`, `from zope.interface import gone` and `import zope.interface.gone`.
///
/// Expected behavior:
/// - the external packages are `zope.event` and `zope.schema`, each of the import root `zope`, and `app.py` has an edge into each, and `sub.py` one into `zope.event`, named from the top and not by its dots;
/// - `app.py` loads `zope/interface/__init__.py` alone: by an import statement, which `from zope.interface import gone` names, and by a parent package, on the way of the missing import `zope.interface.gone`, which names no file;
/// - the statements that name an external package are three, counted together under the import root `zope`, and one statement writes a missing import.
#[test]
fn a_part_that_a_namespace_package_lacks_names_an_external_package_by_its_dotted_name() {
    let lines = [
        module("zope.event.tests"),
        from("zope", "schema"),
        from("zope.interface", "gone"),
        module("zope.interface.gone"),
    ];
    let numbered = lines
        .into_iter()
        .zip(1..)
        .map(|(import, line)| super::statements::at_line(import, line));
    let files = [
        ("app.py", says(numbered.collect(), vec![])),
        ("zope/interface/__init__.py", says(vec![], vec![])),
        (
            "zope/interface/sub.py",
            says(vec![from("..", "event")], vec![]),
        ),
    ];

    let builder = built(&files, &given(&["."]));
    let counted = builder.statements();
    let snapshot = builder.freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let named = |id| {
        (
            graph.external_name(id).unwrap(),
            graph.import_root(id).unwrap(),
        )
    };
    let external: Vec<(&str, &str)> = graph.externals().map(named).collect();
    assert_eq!(external, [("zope.event", "zope"), ("zope.schema", "zope")]);
    let into = |path: &str| -> Vec<&str> {
        let edges = graph.externals_from(graph.file(path).unwrap());
        edges
            .filter_map(|edge| graph.external_name(edge.package))
            .collect()
    };
    assert_eq!(into("app.py"), ["zope.event", "zope.schema"]);
    assert_eq!(into("zope/interface/sub.py"), ["zope.event"]);
    let init = "zope/interface/__init__.py";
    let both = [
        certain(init, IMPORT_STATEMENT),
        certain(init, PARENT_PACKAGE),
    ];
    assert_eq!(loaded(&graph, "app.py"), both);
    let app = graph.file("app.py").unwrap();
    let missing: Vec<&str> = graph.missing_from(app).map(|import| import.name).collect();
    assert_eq!(missing, ["zope.interface.gone"]);
    assert_eq!(counted.external, 3);
    assert_eq!(
        counted.packages.into_iter().collect::<Vec<_>>(),
        [("zope".to_owned(), 3)]
    );
    assert_eq!(counted.missing, 1);
}

/// A module of a namespace package is found in whichever portion holds it, a relative name among them, and of one module in two portions the first on the given order is taken.
///
/// Scenario: the roots `r1` and `r2` are given, and the folders `r1/ns` and `r2/ns` hold no `__init__.py`. `r1/ns/a.py` holds `from . import b` and `import ns.c`; `r2/ns/b.py` holds nothing; and both folders hold a `c.py`.
///
/// Expected behavior:
/// - `r1/ns/a.py` loads `r2/ns/b.py`, in the other portion, and `r1/ns/c.py`, the first on the order, each by an import statement and certain, and nothing else;
/// - `r2/ns/c.py`, which the first hides, has no module name, and `ns` gives a package with no file.
#[test]
fn a_module_of_a_namespace_package_is_found_in_whichever_portion_holds_it() {
    let empty = || says(vec![], vec![]);
    let files = [
        (
            "r1/ns/a.py",
            says(vec![from(".", "b"), module("ns.c")], vec![]),
        ),
        ("r1/ns/c.py", empty()),
        ("r2/ns/b.py", empty()),
        ("r2/ns/c.py", empty()),
    ];

    let snapshot = linked(&files, &["r1", "r2"]);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let expected = [
        certain("r1/ns/c.py", IMPORT_STATEMENT),
        certain("r2/ns/b.py", IMPORT_STATEMENT),
    ];
    assert_eq!(loaded(&graph, "r1/ns/a.py"), expected);
    let hidden = graph.file("r2/ns/c.py").unwrap();
    assert_eq!(graph.module(hidden), None);
    assert_eq!(graph.gives("ns"), Given::Package);
}

/// An `__init__.py` extends its path by an assignment at its top level alone.
///
/// Scenario: the members are three codebases under the given roots `r1` and `r2`, each with `r1/pkg/__init__.py`, `r2/pkg/b.py` and `r1/app.py`, which holds `import pkg.b`. The `__init__.py` binds `__path__` by an assignment at its top level; by an assignment in the body of a function; and by a `def` statement at its top level.
///
/// Expected behavior:
/// - in the first, `app.py` loads `r2/pkg/b.py`, in the other portion, and writes no missing import;
/// - in the second and the third, the package is regular: `pkg.b` is a missing import, and no edge goes to `r2/pkg/b.py`.
#[test]
fn an_init_extends_its_path_by_an_assignment_at_its_top_level_alone() {
    let function = facts::Within::Body(facts::Body::Function { name: "f".into() });
    let mut by_def = defines("__path__", &[]);
    by_def.item.defined = facts::Defined::Function;
    let linked_with = |definition| {
        let files = [
            ("r1/app.py", says(vec![module("pkg.b")], vec![])),
            ("r1/pkg/__init__.py", says(vec![], vec![definition])),
            ("r2/pkg/b.py", says(vec![], vec![])),
        ];
        linked(&files, &["r1", "r2"])
    };
    let read = |snapshot: &crate::Snapshot| {
        let graph: Graph<'_, Head> = Graph::of(snapshot);
        let to: Vec<String> = loaded(&graph, "r1/app.py")
            .iter()
            .map(|edge| edge.0.to_owned())
            .collect();
        (
            to.contains(&"r2/pkg/b.py".to_owned()),
            graph.missing_count(),
        )
    };

    let extends = linked_with(defines("__path__", &[]));
    let in_a_function = linked_with(defines("__path__", &[function]));
    let by_def = linked_with(by_def);

    assert_eq!(read(&extends), (true, 0));
    assert_eq!(read(&in_a_function), (false, 1));
    assert_eq!(read(&by_def), (false, 1));
}

/// The edge of `from pkg import c` to a module in another portion is possible where the `__init__.py` that runs may make the name, and certain where it may not.
///
/// Scenario: the members are two codebases under the given roots `r1` and `r2`, each with `r1/pkg/__init__.py`, which binds `__path__`, `r2/pkg/c.py`, and `r1/app.py`, which holds `from pkg import c`. In the first the `__init__.py` also binds `c` by an assignment; in the second it binds nothing else.
///
/// Expected behavior:
/// - in the first, the edge from `app.py` to `r2/pkg/c.py` is possible;
/// - in the second, it is certain;
/// - in both, the edge to `r1/pkg/__init__.py`, by a parent package, is certain.
#[test]
fn a_name_from_a_namespace_package_is_possible_where_its_init_may_make_it() {
    let linked_with = |definitions| {
        let files = [
            ("r1/app.py", says(vec![from("pkg", "c")], vec![])),
            ("r1/pkg/__init__.py", says(vec![], definitions)),
            ("r2/pkg/c.py", says(vec![], vec![])),
        ];
        linked(&files, &["r1", "r2"])
    };
    let read = |snapshot: &crate::Snapshot| -> Vec<(String, Certainty, String)> {
        let graph: Graph<'_, Head> = Graph::of(snapshot);
        let edges = loaded(&graph, "r1/app.py").into_iter();
        edges
            .map(|edge| (edge.0.to_owned(), edge.1, edge.3.to_owned()))
            .collect()
    };
    let edge = |to: &str, certainty, label: &str| (to.to_owned(), certainty, label.to_owned());

    let makes = linked_with(vec![defines("__path__", &[]), defines("c", &[])]);
    let plain = linked_with(vec![defines("__path__", &[])]);

    let parent = edge("r1/pkg/__init__.py", Certainty::Certain, PARENT_PACKAGE);
    let possible = edge("r2/pkg/c.py", Certainty::Possible, IMPORT_STATEMENT);
    let sure = edge("r2/pkg/c.py", Certainty::Certain, IMPORT_STATEMENT);
    assert_eq!(read(&makes), [parent.clone(), possible]);
    assert_eq!(read(&plain), [parent, sure]);
}

/// Under given roots a namespace package's first portion is the one that Python searches first, so a module that two portions hold is the first portion's, for certain.
///
/// Scenario: under the given roots `pa` and `pb`, each root holds the package `suite`, whose `__init__.py` binds `__path__`, and `suite/gear.py`. `pb/run.py` holds `import suite.gear`. On that path Python runs `pa/suite/__init__.py` and loads `pa/suite/gear.py`.
///
/// Expected behavior:
/// - `pb/run.py` names `pa/suite/gear.py` for certain, with `pa/suite/__init__.py` on the way, and has no edge to a file of `pb`;
/// - `pb/suite/gear.py` has no module name.
#[test]
fn under_given_roots_a_module_of_two_portions_is_the_first_portion_s() {
    let extending = || says(vec![], vec![defines("__path__", &[])]);
    let files = [
        ("pa/suite/__init__.py", extending()),
        ("pa/suite/gear.py", says(vec![], vec![])),
        ("pb/run.py", says(vec![module("suite.gear")], vec![])),
        ("pb/suite/__init__.py", extending()),
        ("pb/suite/gear.py", says(vec![], vec![])),
    ];

    let snapshot = built(&files, &given(&["pa", "pb"])).freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let expected = [
        certain("pa/suite/__init__.py", PARENT_PACKAGE),
        certain("pa/suite/gear.py", IMPORT_STATEMENT),
    ];
    assert_eq!(loaded(&graph, "pb/run.py"), expected);
    let hidden = graph.file("pb/suite/gear.py").unwrap();
    assert_eq!(graph.module(hidden), None);
}

/// Under given roots a package two levels down keeps the order of the path above it: the folder of the `__init__.py` that ran above stands before the roots' order.
///
/// Scenario: the members are the six orders of the given roots `r0`, `r1` and `r2`. `r2/ns/__init__.py` binds `__path__`, and so does `r1/ns/sub/__init__.py`; `r0/ns/sub/x.py` and `r2/ns/sub/x.py` are two modules; `r0/u.py` holds `import ns.sub.x`. On every order Python puts the folder `r2/ns` first on the path of `ns`, and so, after the folder of the `__init__.py` of `ns.sub`, the folder `r2/ns/sub` on the path of `ns.sub`.
///
/// Expected behavior:
/// - on each order `r0/u.py` names `r2/ns/sub/x.py` for certain, with the two `__init__.py` on the way, and has no edge to `r0/ns/sub/x.py`, also where `r0` is given first.
#[test]
fn under_given_roots_a_package_two_levels_down_keeps_the_order_of_the_path_above_it() {
    let extending = || says(vec![], vec![defines("__path__", &[])]);
    let files = [
        ("r0/ns/sub/x.py", says(vec![], vec![])),
        ("r0/u.py", says(vec![module("ns.sub.x")], vec![])),
        ("r1/ns/sub/__init__.py", extending()),
        ("r2/ns/__init__.py", extending()),
        ("r2/ns/sub/x.py", says(vec![], vec![])),
    ];
    let orders = [
        ["r0", "r1", "r2"],
        ["r0", "r2", "r1"],
        ["r1", "r0", "r2"],
        ["r1", "r2", "r0"],
        ["r2", "r0", "r1"],
        ["r2", "r1", "r0"],
    ];

    for order in orders {
        let snapshot = built(&files, &given(&order)).freeze().unwrap();
        let graph: Graph<'_, Head> = Graph::of(&snapshot);

        let expected = [
            certain("r1/ns/sub/__init__.py", PARENT_PACKAGE),
            certain("r2/ns/__init__.py", PARENT_PACKAGE),
            certain("r2/ns/sub/x.py", IMPORT_STATEMENT),
        ];
        assert_eq!(loaded(&graph, "r0/u.py"), expected, "{order:?}");
    }
}

/// The part `__init__` gives nothing, also where a folder bears that name.
///
/// Scenario: the top is the one root given. `pkg/__init__.py` is a regular package, and a folder `pkg/__init__` holds `x.py`. `app.py` holds `import pkg.__init__.x`.
///
/// Expected behavior:
/// - `app.py` writes the missing import `pkg.__init__.x`, names no file and loads the package's file on the way, with no edge to `pkg/__init__/x.py`;
/// - `pkg/__init__/x.py` has no module name.
#[test]
fn the_part_init_gives_nothing_also_where_a_folder_bears_that_name() {
    let files = [
        ("app.py", says(vec![module("pkg.__init__.x")], vec![])),
        ("pkg/__init__.py", says(vec![], vec![])),
        ("pkg/__init__/x.py", says(vec![], vec![])),
    ];

    let snapshot = linked(&files, &["."]);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    assert_eq!(lacks(&graph, "app.py"), ["pkg.__init__.x"]);
    let expected = [certain("pkg/__init__.py", PARENT_PACKAGE)];
    assert_eq!(loaded(&graph, "app.py"), expected);
    let folder = graph.file("pkg/__init__/x.py").unwrap();
    assert_eq!(graph.module(folder), None);
}
