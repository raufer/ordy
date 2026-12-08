// SPDX-License-Identifier: MIT OR Apache-2.0
//! A part that several portions of a namespace package hold, looked up in the portions' order on each allowed order, at one level and at two; the `__init__.py` files under two roots of one project; and what extends a path (1.11, 2.36 to 2.38 and 2.57 of `docs/spec/graph.md`). Beside each stands what `CPython` 3.15.2 answered, isolated, on a tree of the same files under each order of its path.

use facts::{Body, Clause, Guard, Within};

use super::super::{IMPORT_STATEMENT, PARENT_PACKAGE};
use super::{built, defines, lacks, linked, loaded, may, module, says, stated, sure};
use crate::{Found, Given, Graph, Head};

/// Returns what is found of the roots of the projects `ra`, `rb` and `rc`,
/// each of which states its own folder.
fn three() -> Found {
    stated(&[("ra", &["ra"]), ("rb", &["rb"]), ("rc", &["rc"])])
}

/// Returns the facts of an `__init__.py` that binds `__path__` at its top
/// level.
fn extending() -> facts::Facts {
    says(vec![], vec![defines("__path__", &[])])
}

/// Where one `__init__.py` bears a namespace package's name, its portion stands first: what it holds is taken for certain over the importing file's own project's, at one level and through a folder with no `__init__.py`.
///
/// Scenario: of three projects, `rb` alone holds an `__init__.py` of `crate`, which binds `__path__`. `ra` and `rb` each hold `crate/item.py`, a regular package `crate/box` and `crate/deep/item.py`, and `ra` alone holds `crate/box/lid.py`. `ra/app.py` holds `import crate.item`, `import crate.box.lid` and `import crate.deep.item`. On every order of its path Python loads the three of `rb`, never those of `ra`, and fails on `crate.box.lid`.
///
/// Expected behavior:
/// - `ra/app.py` names `rb/crate/item.py` and `rb/crate/deep/item.py`, each for certain, and loads `rb/crate/box/__init__.py` for certain on the way of its missing import, which names no file, with `rb/crate/__init__.py` on the way of each, and has no edge to a file of `ra`;
/// - its one missing import is `crate.box.lid`;
/// - `ra/crate/item.py` has no module name.
#[test]
fn the_portion_of_the_one_init_stands_first_whatever_the_own_project_holds() {
    let app = vec![
        module("crate.item"),
        module("crate.box.lid"),
        module("crate.deep.item"),
    ];
    let empty = || says(vec![], vec![]);
    let files = [
        ("ra/app.py", says(app, vec![])),
        ("ra/crate/box/__init__.py", empty()),
        ("ra/crate/box/lid.py", empty()),
        ("ra/crate/deep/item.py", empty()),
        ("ra/crate/item.py", empty()),
        ("rb/crate/__init__.py", extending()),
        ("rb/crate/box/__init__.py", empty()),
        ("rb/crate/deep/item.py", empty()),
        ("rb/crate/item.py", empty()),
    ];

    let snapshot = built(&files, &three()).freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let expected = [
        sure("rb/crate/__init__.py", PARENT_PACKAGE),
        sure("rb/crate/box/__init__.py", PARENT_PACKAGE),
        sure("rb/crate/deep/item.py", IMPORT_STATEMENT),
        sure("rb/crate/item.py", IMPORT_STATEMENT),
    ];
    assert_eq!(loaded(&graph, "ra/app.py"), expected);
    assert_eq!(lacks(&graph, "ra/app.py"), ["crate.box.lid"]);
    let hidden = graph.file("ra/crate/item.py").unwrap();
    assert_eq!(graph.module(hidden), None);
}

/// Where several `__init__.py` bear a namespace package's name, which portion stands first is not known: a module that several portions hold is each one's, as possible, at one level and through a folder with no `__init__.py`.
///
/// Scenario: `rb` and `rc` each hold an `__init__.py` of `crate` that binds `__path__`. `ra` and `rc` each hold `crate/tag.py`, and `rb` and `rc` each hold `crate/deep/item.py`. `ra/app.py` holds `import crate.tag`, and `rb/app.py` holds `import crate.deep.item`. Python loads `ra/crate/tag.py` where the `__init__.py` of `rb` runs and `rc/crate/tag.py` where the one of `rc` runs, and the `deep/item.py` of the root whose `__init__.py` runs.
///
/// Expected behavior:
/// - `ra/app.py` has a possible edge to each `tag.py`, its own project's among them, and to each `__init__.py` on the way, and no certain edge;
/// - `rb/app.py` has a possible edge to each `deep/item.py` and to each `__init__.py`, and no certain edge to its own project's.
#[test]
fn a_module_of_several_portions_is_each_one_s_where_several_inits_bear_the_package_s_name() {
    let empty = || says(vec![], vec![]);
    let files = [
        ("ra/app.py", says(vec![module("crate.tag")], vec![])),
        ("ra/crate/tag.py", empty()),
        ("rb/app.py", says(vec![module("crate.deep.item")], vec![])),
        ("rb/crate/__init__.py", extending()),
        ("rb/crate/deep/item.py", empty()),
        ("rc/crate/__init__.py", extending()),
        ("rc/crate/deep/item.py", empty()),
        ("rc/crate/tag.py", empty()),
    ];

    let snapshot = built(&files, &three()).freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let expected = [
        may("ra/crate/tag.py", IMPORT_STATEMENT),
        may("rb/crate/__init__.py", PARENT_PACKAGE),
        may("rc/crate/__init__.py", PARENT_PACKAGE),
        may("rc/crate/tag.py", IMPORT_STATEMENT),
    ];
    assert_eq!(loaded(&graph, "ra/app.py"), expected);
    let expected = [
        may("rb/crate/__init__.py", PARENT_PACKAGE),
        may("rb/crate/deep/item.py", IMPORT_STATEMENT),
        may("rc/crate/__init__.py", PARENT_PACKAGE),
        may("rc/crate/deep/item.py", IMPORT_STATEMENT),
    ];
    assert_eq!(loaded(&graph, "rb/app.py"), expected);
}

/// Where the portion of the one `__init__.py` lacks a module, the other portions stand as their roots do: the own project's module for certain, and each as possible for a file whose own project holds none, at one level and through a folder with no `__init__.py`.
///
/// Scenario: `rb` alone holds an `__init__.py` of `crate`, which binds `__path__`, and holds `crate/far/other.py`; `ra` and `rc` each hold `crate/item.py` and `crate/far/item.py`. `ra/app.py` and `rb/app.py` each hold `import crate.item` and `import crate.far.item`. Python loads, of each, the one of whichever of `ra` and `rc` its path gives first.
///
/// Expected behavior:
/// - `ra/app.py` names its own project's two modules for certain, and has no edge to those of `rc`;
/// - `rb/app.py`, whose own project holds neither, has a possible edge to each of the four;
/// - each has a certain edge by a parent package to the one `__init__.py`, which every order runs.
#[test]
fn a_module_that_the_first_portion_lacks_is_looked_up_as_the_roots_stand() {
    let app = || {
        let imports = vec![module("crate.item"), module("crate.far.item")];
        says(imports, vec![])
    };
    let empty = || says(vec![], vec![]);
    let files = [
        ("ra/app.py", app()),
        ("ra/crate/far/item.py", empty()),
        ("ra/crate/item.py", empty()),
        ("rb/app.py", app()),
        ("rb/crate/__init__.py", extending()),
        ("rb/crate/far/other.py", empty()),
        ("rc/crate/far/item.py", empty()),
        ("rc/crate/item.py", empty()),
    ];

    let snapshot = built(&files, &three()).freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let expected = [
        sure("ra/crate/far/item.py", IMPORT_STATEMENT),
        sure("ra/crate/item.py", IMPORT_STATEMENT),
        sure("rb/crate/__init__.py", PARENT_PACKAGE),
    ];
    assert_eq!(loaded(&graph, "ra/app.py"), expected);
    let expected = [
        may("ra/crate/far/item.py", IMPORT_STATEMENT),
        may("ra/crate/item.py", IMPORT_STATEMENT),
        sure("rb/crate/__init__.py", PARENT_PACKAGE),
        may("rc/crate/far/item.py", IMPORT_STATEMENT),
        may("rc/crate/item.py", IMPORT_STATEMENT),
    ];
    assert_eq!(loaded(&graph, "rb/app.py"), expected);
}

/// Of two `__init__.py` of one namespace package under two roots of one project, the earlier root's runs on every allowed order, as the earlier root's module is taken.
///
/// Scenario: one project states two roots, `p/one` and `p/two`, in that order; each holds a package `crate` whose `__init__.py` binds `__path__`, and each holds `tool.py`. `p/one/app.py` holds `import crate` and `import tool`. A project gives its roots together and in its own order, so Python runs the `__init__.py` of `p/one` on every allowed order.
///
/// Expected behavior:
/// - the name `crate` gives the `__init__.py` of `p/one` alone, and `app.py` names it for certain, with no edge to the one of `p/two`;
/// - `app.py` names `p/one/tool.py` for certain, and `p/two/tool.py` has no module name.
#[test]
fn of_two_inits_under_two_roots_of_one_project_the_earlier_root_s_runs_on_every_order() {
    let app = says(vec![module("crate"), module("tool")], vec![]);
    let empty = || says(vec![], vec![]);
    let files = [
        ("p/one/app.py", app),
        ("p/one/crate/__init__.py", extending()),
        ("p/one/tool.py", empty()),
        ("p/two/crate/__init__.py", extending()),
        ("p/two/tool.py", empty()),
    ];
    let found = stated(&[("p", &["p/one", "p/two"])]);

    let snapshot = built(&files, &found).freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let file = |path: &str| graph.file(path).unwrap();
    let earlier = file("p/one/crate/__init__.py");
    assert_eq!(graph.gives("crate"), Given::File(earlier));
    let expected = [
        sure("p/one/crate/__init__.py", IMPORT_STATEMENT),
        sure("p/one/tool.py", IMPORT_STATEMENT),
    ];
    assert_eq!(loaded(&graph, "p/one/app.py"), expected);
    assert_eq!(graph.module(file("p/two/tool.py")), None);
}

/// An assignment of `__path__` in the body of a class or of an `if TYPE_CHECKING:` extends nothing.
///
/// Scenario: the members are three codebases under the given roots `r1` and `r2`, each with `r1/crate/__init__.py`, `r2/crate/far.py` and `r1/app.py`, which holds `import crate.far`. The `__init__.py` assigns `__path__` in the body of a class; in the body of an `if TYPE_CHECKING:`; and at its top level.
///
/// Expected behavior:
/// - in the first two the package is regular: `crate.far` is a missing import, and `app.py` names no file;
/// - in the third `app.py` names `r2/crate/far.py`, in the other portion, and writes no missing import.
#[test]
fn an_assignment_of_the_path_in_a_class_body_or_under_type_checking_extends_nothing() {
    let class = Within::Body(Body::Class {
        name: "Holder".into(),
    });
    let checking = Within::Guard(Guard::TypeChecking);
    let read = |within: &[Within]| {
        let files = [
            ("r1/app.py", says(vec![module("crate.far")], vec![])),
            (
                "r1/crate/__init__.py",
                says(vec![], vec![defines("__path__", within)]),
            ),
            ("r2/crate/far.py", says(vec![], vec![])),
        ];
        let snapshot = linked(&files, &["r1", "r2"]);
        let graph: Graph<'_, Head> = Graph::of(&snapshot);
        let named: Vec<String> = loaded(&graph, "r1/app.py")
            .iter()
            .filter(|edge| edge.3 == IMPORT_STATEMENT)
            .map(|edge| edge.0.to_owned())
            .collect();
        (named, graph.missing_count())
    };

    let regular = (Vec::<String>::new(), 1);
    assert_eq!(read(&[class]), regular);
    assert_eq!(read(&[checking]), regular);
    assert_eq!(read(&[]), (vec!["r2/crate/far.py".to_owned()], 0));
}

/// Where each of two roots of one project holds an `__init__.py` of a namespace package and a module of one name in it, the earlier root's `__init__.py` and its module are taken on every allowed order.
///
/// Scenario: the project `app` states the roots `app/core` and `app/plug`, in that order. Each holds a package `suite` whose `__init__.py` binds `__path__`, and `suite/gear.py`. `app/core/run.py` holds `import suite.gear`. A project gives its roots together and in its own order, so Python loads the `__init__.py` and the `gear.py` of `app/core` on every allowed order.
///
/// Expected behavior:
/// - `app/core/run.py` names the `gear.py` of `app/core` for certain, with its `__init__.py` on the way for certain, and has no edge to a file of `app/plug`;
/// - the `gear.py` of `app/core` has the module name `suite.gear`, and the one of `app/plug`, which no allowed order gives, has none.
#[test]
fn a_module_in_two_roots_of_one_project_that_each_hold_an_init_is_the_earlier_root_s() {
    let empty = || says(vec![], vec![]);
    let files = [
        ("app/core/run.py", says(vec![module("suite.gear")], vec![])),
        ("app/core/suite/__init__.py", extending()),
        ("app/core/suite/gear.py", empty()),
        ("app/plug/suite/__init__.py", extending()),
        ("app/plug/suite/gear.py", empty()),
    ];
    let found = stated(&[("app", &["app/core", "app/plug"])]);

    let snapshot = built(&files, &found).freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let expected = [
        sure("app/core/suite/__init__.py", PARENT_PACKAGE),
        sure("app/core/suite/gear.py", IMPORT_STATEMENT),
    ];
    assert_eq!(loaded(&graph, "app/core/run.py"), expected);
    let name = |path| graph.file(path).and_then(|file| graph.module(file));
    assert_eq!(name("app/core/suite/gear.py"), Some("suite.gear"));
    assert_eq!(name("app/plug/suite/gear.py"), None);
}

/// A regular package that one portion alone holds is taken over a folder with no `__init__.py` of its name, also where that folder stands in the portion of the one `__init__.py`.
///
/// Scenario: of three projects, `pa` alone holds an `__init__.py` of `suite`, which binds `__path__`, and under it `suite/gear/cog.py`, in a folder with no `__init__.py`; `pb` holds a regular package `suite/gear` with `cog.py`. `pc/run.py` holds `import suite.gear.cog`. On every order of its path Python loads `pa/suite/__init__.py`, `pb/suite/gear/__init__.py` and `pb/suite/gear/cog.py`.
///
/// Expected behavior:
/// - `pc/run.py` names `pb/suite/gear/cog.py` for certain, with `pa/suite/__init__.py` and `pb/suite/gear/__init__.py` on the way, each for certain, and has no other edge;
/// - `pa/suite/gear/cog.py` has no module name.
#[test]
fn a_regular_package_of_one_portion_is_taken_over_a_folder_of_the_one_init_s_portion() {
    let empty = || says(vec![], vec![]);
    let files = [
        ("pa/suite/__init__.py", extending()),
        ("pa/suite/gear/cog.py", empty()),
        ("pb/suite/gear/__init__.py", empty()),
        ("pb/suite/gear/cog.py", empty()),
        ("pc/run.py", says(vec![module("suite.gear.cog")], vec![])),
    ];
    let found = stated(&[("pa", &["pa"]), ("pb", &["pb"]), ("pc", &["pc"])]);

    let snapshot = built(&files, &found).freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let expected = [
        sure("pa/suite/__init__.py", PARENT_PACKAGE),
        sure("pb/suite/gear/__init__.py", PARENT_PACKAGE),
        sure("pb/suite/gear/cog.py", IMPORT_STATEMENT),
    ];
    assert_eq!(loaded(&graph, "pc/run.py"), expected);
    let hidden = graph.file("pa/suite/gear/cog.py").unwrap();
    assert_eq!(graph.module(hidden), None);
}

/// A folder with no `__init__.py` that the portion of the one `__init__.py` lacks has its portions as their roots stand: a module that two of them hold is the own project's for a file of a project that holds one, and each one's, as possible, for a file of a project that holds none.
///
/// Scenario: of four projects, `pa` alone holds an `__init__.py` of `suite`, which binds `__path__`, and nothing else of it; `pb` and `pc` each hold `suite/gear/cog.py`, in a folder with no `__init__.py`. `pb/run.py` and `pd/run.py` each hold `import suite.gear.cog`. Python loads `pa/suite/__init__.py` and the `cog.py` of whichever of `pb` and `pc` its path gives first.
///
/// Expected behavior:
/// - `pb/run.py` names its own project's `cog.py` for certain, with `pa/suite/__init__.py` on the way for certain, and has no edge to the one of `pc`;
/// - `pd/run.py` has a possible edge to each `cog.py`, and a certain one to `pa/suite/__init__.py` on the way, which every order runs.
#[test]
fn a_folder_that_the_one_init_s_portion_lacks_has_its_portions_as_their_roots_stand() {
    let run = || says(vec![module("suite.gear.cog")], vec![]);
    let files = [
        ("pa/suite/__init__.py", extending()),
        ("pb/run.py", run()),
        ("pb/suite/gear/cog.py", says(vec![], vec![])),
        ("pc/suite/gear/cog.py", says(vec![], vec![])),
        ("pd/run.py", run()),
    ];
    let found = stated(&[
        ("pa", &["pa"]),
        ("pb", &["pb"]),
        ("pc", &["pc"]),
        ("pd", &["pd"]),
    ]);

    let snapshot = built(&files, &found).freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let own = [
        sure("pa/suite/__init__.py", PARENT_PACKAGE),
        sure("pb/suite/gear/cog.py", IMPORT_STATEMENT),
    ];
    assert_eq!(loaded(&graph, "pb/run.py"), own);
    let each = [
        sure("pa/suite/__init__.py", PARENT_PACKAGE),
        may("pb/suite/gear/cog.py", IMPORT_STATEMENT),
        may("pc/suite/gear/cog.py", IMPORT_STATEMENT),
    ];
    assert_eq!(loaded(&graph, "pd/run.py"), each);
}

/// A package that extends its path, in the portion of the one `__init__.py` of the package above it, gives its own `__init__.py` alone, though another portion holds an `__init__.py` of it, and its modules are found in each of its portions.
///
/// Scenario: of three projects, `pa` alone holds an `__init__.py` of `suite`, which binds `__path__`. `pa` and `pb` each hold `suite/kit/__init__.py`, each of which binds `__path__`, and `pb` alone holds `suite/kit/bolt.py`. `pc/first.py` holds `import suite.kit`, and `pc/second.py` holds `import suite.kit.bolt`. On every order of its path Python runs `pa/suite/kit/__init__.py`, never the one of `pb`, and loads `pb/suite/kit/bolt.py`.
///
/// Expected behavior:
/// - `pc/first.py` names `pa/suite/kit/__init__.py` for certain, with `pa/suite/__init__.py` on the way, and has no edge to the `__init__.py` of `pb`;
/// - `pc/second.py` names `pb/suite/kit/bolt.py` for certain, with the two `__init__.py` of `pa` on the way, each for certain;
/// - `pb/suite/kit/__init__.py` has no module name.
#[test]
fn a_nested_extending_package_in_the_one_init_s_portion_gives_its_own_init_alone() {
    let files = [
        ("pa/suite/__init__.py", extending()),
        ("pa/suite/kit/__init__.py", extending()),
        ("pb/suite/kit/__init__.py", extending()),
        ("pb/suite/kit/bolt.py", says(vec![], vec![])),
        ("pc/first.py", says(vec![module("suite.kit")], vec![])),
        ("pc/second.py", says(vec![module("suite.kit.bolt")], vec![])),
    ];
    let found = stated(&[("pa", &["pa"]), ("pb", &["pb"]), ("pc", &["pc"])]);

    let snapshot = built(&files, &found).freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let named = [
        sure("pa/suite/__init__.py", PARENT_PACKAGE),
        sure("pa/suite/kit/__init__.py", IMPORT_STATEMENT),
    ];
    assert_eq!(loaded(&graph, "pc/first.py"), named);
    let through = [
        sure("pa/suite/__init__.py", PARENT_PACKAGE),
        sure("pa/suite/kit/__init__.py", PARENT_PACKAGE),
        sure("pb/suite/kit/bolt.py", IMPORT_STATEMENT),
    ];
    assert_eq!(loaded(&graph, "pc/second.py"), through);
    let unrun = graph.file("pb/suite/kit/__init__.py").unwrap();
    assert_eq!(graph.module(unrun), None);
}

/// An assignment of `__path__` in an `except` clause at the top level of an `__init__.py` extends its path, as Python runs that clause with the top level.
///
/// Scenario: under the given roots `r1` and `r2`, `r1/crate/__init__.py` assigns `__path__` in the `except` clause of a `try` statement at its top level, `r2/crate/far.py` is a module of the other folder of the name, and `r1/app.py` holds `import crate.far`. Python, whose `try` clause raises there, runs the assignment and loads `r2/crate/far.py`.
///
/// Expected behavior:
/// - `r1/app.py` names `r2/crate/far.py`, in the other portion, with `r1/crate/__init__.py` on the way, each for certain;
/// - it writes no missing import.
#[test]
fn an_assignment_of_the_path_in_an_except_clause_extends_it() {
    let clause = Within::Guard(Guard::Try(Clause::Except { finally: false }));
    let files = [
        ("r1/app.py", says(vec![module("crate.far")], vec![])),
        (
            "r1/crate/__init__.py",
            says(vec![], vec![defines("__path__", &[clause])]),
        ),
        ("r2/crate/far.py", says(vec![], vec![])),
    ];

    let snapshot = linked(&files, &["r1", "r2"]);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let expected = [
        sure("r1/crate/__init__.py", PARENT_PACKAGE),
        sure("r2/crate/far.py", IMPORT_STATEMENT),
    ];
    assert_eq!(loaded(&graph, "r1/app.py"), expected);
    assert_eq!(graph.missing_count(), 0);
}
