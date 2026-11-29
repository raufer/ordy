// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of a part that several portions of a namespace package hold, looked up in the portions' order as far as it is known, at one level and at two, and of the `__init__.py` files of one project that bear one name, each against a statement of `docs/spec/graph.md` (1.11, 2.38, 2.41 to 2.46 and 2.50). Beside each stands what `CPython` 3.15.2 answered, isolated, on a tree of the same files under each order of its path.

use crate::graph::IMPORT_STATEMENT;
use crate::written::{Given, PARENT_PACKAGE, module_name, read};

use super::namespace::{by_project, certain, gives, possible};
use super::reading::{module, sorted};

/// Three projects, each rooted at its own folder.
const THREE: [(&str, &[&str]); 3] = [("ra", &["ra"]), ("rb", &["rb"]), ("rc", &["rc"])];

/// Where one `__init__.py` bears a namespace package's name, its portion stands first, so a module or a regular package that it holds is taken, for certain, over the importing file's own project's.
///
/// Scenario: of three projects, `rb` alone holds an `__init__.py` of `crate`, which binds `__path__`. `ra` and `rb` each hold `crate/item.py` and a regular package `crate/box`, and `ra` alone holds `crate/box/lid.py`. `ra/app.py` holds `import crate.item` and `import crate.box.lid`. On every order of its path Python loads `rb/crate/item.py` and `rb/crate/box/__init__.py`, never those of `ra`, and fails on `crate.box.lid`.
///
/// Expected behavior:
/// - `ra/app.py` names `rb/crate/item.py` for certain, and no edge goes to `ra/crate/item.py`, which bears no module name;
/// - `import crate.box.lid` writes the missing import `crate.box.lid` and names `rb/crate/box/__init__.py`;
/// - `rb/crate/__init__.py` is loaded on the way, for certain.
#[test]
fn the_portion_of_the_one_init_stands_first_whatever_the_own_project_holds() {
    let (app, init, taken) = ("ra/app.py", "rb/crate/__init__.py", "rb/crate/item.py");
    let files = [
        app,
        "ra/crate/box/__init__.py",
        "ra/crate/box/lid.py",
        "ra/crate/item.py",
        init,
        "rb/crate/box/__init__.py",
        taken,
    ];
    let imports = [(app, module("crate.item")), (app, module("crate.box.lid"))];
    let codebase = by_project(&files, &THREE, &imports, &[(init, "__path__")]);

    let read = read(&codebase);

    assert_eq!(
        read.edges,
        sorted(&[
            certain(app, init, PARENT_PACKAGE),
            certain(app, "rb/crate/box/__init__.py", IMPORT_STATEMENT),
            certain(app, taken, IMPORT_STATEMENT),
        ])
    );
    assert_eq!(module_name("ra/crate/item.py", &codebase), None);
    let missing: Vec<&str> = read.missing.iter().map(|lacks| &*lacks.name).collect();
    assert_eq!(missing, ["crate.box.lid"]);
}

/// Folders with no `__init__.py` inside a namespace package stand in the order of that package's portions, so a module two levels down is the first portion's too.
///
/// Scenario: `rb` alone holds an `__init__.py` of `crate`, which binds `__path__`; `ra` and `rb` each hold `crate/deep/item.py`, in a folder with no `__init__.py`; and `ra` and `rc` each hold `crate/far/item.py`, where `rb` holds `crate/far/other.py`. `ra/app.py` and `rb/app.py` each hold `import crate.deep.item` and `import crate.far.item`. Python loads `rb/crate/deep/item.py` on every order of its path; and of `crate.far.item`, the one of the root that its path gives first.
///
/// Expected behavior:
/// - both files name `rb/crate/deep/item.py` for certain, and no edge goes to the one of `ra`;
/// - `ra/app.py` names its own project's `crate/far/item.py` for certain, the first portion holding none;
/// - `rb/app.py`, whose own project holds none, has a possible edge to each of the two.
#[test]
fn folders_inside_a_namespace_package_stand_in_the_order_of_its_portions() {
    let (mine, theirs, init) = ("ra/app.py", "rb/app.py", "rb/crate/__init__.py");
    let (deep, far) = ("rb/crate/deep/item.py", "ra/crate/far/item.py");
    let files = [
        mine,
        "ra/crate/deep/item.py",
        far,
        theirs,
        init,
        deep,
        "rb/crate/far/other.py",
        "rc/crate/far/item.py",
    ];
    let imports = [mine, theirs]
        .map(|app| {
            [
                (app, module("crate.deep.item")),
                (app, module("crate.far.item")),
            ]
        })
        .concat();

    let read = read(&by_project(&files, &THREE, &imports, &[(init, "__path__")]));

    assert_eq!(
        read.edges,
        sorted(&[
            certain(mine, init, PARENT_PACKAGE),
            certain(mine, deep, IMPORT_STATEMENT),
            certain(mine, far, IMPORT_STATEMENT),
            certain(theirs, init, PARENT_PACKAGE),
            certain(theirs, deep, IMPORT_STATEMENT),
            possible(theirs, far, IMPORT_STATEMENT),
            possible(theirs, "rc/crate/far/item.py", IMPORT_STATEMENT),
        ])
    );
}

/// Where several `__init__.py` bear a namespace package's name, which portion stands first is not known, so a module that several portions hold is each one's, as possible, also for a file whose own project holds one.
///
/// Scenario: `rb` and `rc` each hold an `__init__.py` of `crate` that binds `__path__`; `ra` and `rc` each hold `crate/tag.py`. `ra/app.py` and `rc/app.py` each hold `import crate.tag`. Python loads `ra/crate/tag.py` where the `__init__.py` of `rb` runs, since that portion holds none and `ra` comes next on the path, and `rc/crate/tag.py` where the one of `rc` runs.
///
/// Expected behavior:
/// - `crate.tag`, looked up for `ra/app.py`, has two readings, its own project's first;
/// - each of the two files has a possible edge to each `tag.py` and, on the way, to each `__init__.py`, and no certain edge;
/// - both `tag.py` bear the module name `crate.tag`.
#[test]
fn a_module_of_several_portions_is_each_one_s_where_several_inits_bear_the_package_s_name() {
    let (mine, theirs) = ("ra/app.py", "rc/app.py");
    let (first, second) = ("rb/crate/__init__.py", "rc/crate/__init__.py");
    let (own, other) = ("ra/crate/tag.py", "rc/crate/tag.py");
    let files = [mine, own, first, theirs, second, other];
    let imports = [(mine, module("crate.tag")), (theirs, module("crate.tag"))];
    let binds = [(first, "__path__"), (second, "__path__")];
    let codebase = by_project(&files, &THREE, &imports, &binds);

    let readings = gives("crate.tag", mine, &codebase);
    let read = read(&codebase);

    assert_eq!(
        readings,
        [Given::File(own.to_owned()), Given::File(other.to_owned())]
    );
    let each = |app: &'static str| {
        [
            possible(app, own, IMPORT_STATEMENT),
            possible(app, other, IMPORT_STATEMENT),
            possible(app, first, PARENT_PACKAGE),
            possible(app, second, PARENT_PACKAGE),
        ]
    };
    assert_eq!(read.edges, sorted(&[each(mine), each(theirs)].concat()));
    let named = [own, other].map(|file| module_name(file, &codebase));
    assert_eq!(
        named,
        [Some("crate.tag".to_owned()), Some("crate.tag".to_owned())]
    );
}

/// Folders with no `__init__.py` inside a namespace package that several `__init__.py` bear stand in an order that is not known either, so a module two levels down is each portion's, as possible.
///
/// Scenario: `rb` and `rc` each hold an `__init__.py` of `crate` that binds `__path__`, and each holds `crate/deep/item.py`, in a folder with no `__init__.py`. `rb/app.py` holds `import crate.deep.item`. Python loads the `item.py` of the root whose `__init__.py` runs: that of `rb` on a path that puts `rb` first, and that of `rc` on one that puts `rc` first.
///
/// Expected behavior:
/// - `rb/app.py` has a possible edge to each `item.py`, and no certain edge to its own project's;
/// - it has a possible edge by a parent package to each `__init__.py`.
#[test]
fn folders_inside_a_namespace_package_of_several_inits_stand_in_no_known_order() {
    let (app, first, second) = ("rb/app.py", "rb/crate/__init__.py", "rc/crate/__init__.py");
    let files = [
        app,
        first,
        "rb/crate/deep/item.py",
        second,
        "rc/crate/deep/item.py",
    ];
    let imports = [(app, module("crate.deep.item"))];
    let binds = [(first, "__path__"), (second, "__path__")];

    let read = read(&by_project(&files, &THREE, &imports, &binds));

    assert_eq!(
        read.edges,
        sorted(&[
            possible(app, first, PARENT_PACKAGE),
            possible(app, second, PARENT_PACKAGE),
            possible(app, "rb/crate/deep/item.py", IMPORT_STATEMENT),
            possible(app, "rc/crate/deep/item.py", IMPORT_STATEMENT),
        ])
    );
}

/// Where the portion of the one `__init__.py` lacks a module, the other portions hold it in the search order: the own project's for certain, and each as possible for a file whose own project holds none.
///
/// Scenario: `rb` alone holds an `__init__.py` of `crate`, which binds `__path__`, and no `crate/item.py`; `ra` and `rc` each hold one. `ra/app.py` and `rb/app.py` each hold `import crate.item`. Python loads `ra/crate/item.py` on a path that gives `ra` before `rc`, and `rc/crate/item.py` on one that gives `rc` first.
///
/// Expected behavior:
/// - `ra/app.py` names its own project's `item.py` for certain, and no edge goes from it to the one of `rc`;
/// - `rb/app.py` has a possible edge to each;
/// - each has a certain edge by a parent package to the one `__init__.py`, save `rb/app.py`, whose statement has two readings and so gives it as possible.
#[test]
fn a_module_that_the_first_portion_lacks_is_looked_up_in_the_search_order() {
    let (mine, theirs, init) = ("ra/app.py", "rb/app.py", "rb/crate/__init__.py");
    let files = [mine, "ra/crate/item.py", theirs, init, "rc/crate/item.py"];
    let imports = [(mine, module("crate.item")), (theirs, module("crate.item"))];

    let read = read(&by_project(&files, &THREE, &imports, &[(init, "__path__")]));

    assert_eq!(
        read.edges,
        sorted(&[
            certain(mine, init, PARENT_PACKAGE),
            certain(mine, "ra/crate/item.py", IMPORT_STATEMENT),
            possible(theirs, init, PARENT_PACKAGE),
            possible(theirs, "ra/crate/item.py", IMPORT_STATEMENT),
            possible(theirs, "rc/crate/item.py", IMPORT_STATEMENT),
        ])
    );
}

/// Each `__init__.py` that bears a namespace package's name is possible where no root is given, two of one project among them, while of a module in two roots of one project the first is taken.
///
/// Scenario: one project gives two roots, `p/one` and `p/two`, in that order; each holds a package `crate` whose `__init__.py` binds `__path__`, and each holds `tool.py`. `p/one/app.py` holds `import crate` and `import tool`. Python runs the `__init__.py` of whichever of the two roots its path gives first, and loads the `tool.py` of that root.
///
/// Expected behavior:
/// - `crate` gives both `__init__.py` files together, and `app.py` has a possible edge to each;
/// - `tool` gives the one of the first root alone, for certain, and the one of the second root bears no module name.
#[test]
fn two_inits_of_one_project_each_get_a_possible_edge_and_the_first_of_two_modules_is_taken() {
    let (app, first, second) = (
        "p/one/app.py",
        "p/one/crate/__init__.py",
        "p/two/crate/__init__.py",
    );
    let files = [app, first, "p/one/tool.py", second, "p/two/tool.py"];
    let projects: [(&str, &[&str]); 1] = [("p", &["p/one", "p/two"])];
    let imports = [(app, module("crate")), (app, module("tool"))];
    let binds = [(first, "__path__"), (second, "__path__")];
    let codebase = by_project(&files, &projects, &imports, &binds);

    let package = gives("crate", app, &codebase);
    let read = read(&codebase);

    assert_eq!(
        package,
        [Given::Several(vec![first.to_owned(), second.to_owned()])]
    );
    assert_eq!(
        read.edges,
        sorted(&[
            possible(app, first, IMPORT_STATEMENT),
            possible(app, second, IMPORT_STATEMENT),
            certain(app, "p/one/tool.py", IMPORT_STATEMENT),
        ])
    );
    assert_eq!(module_name("p/two/tool.py", &codebase), None);
}

/// Where each of two roots of one project holds an `__init__.py` of a namespace package and a module of one name in it, the module of each root gets a possible edge, and the first root's is not taken alone.
///
/// Scenario: the project `app` states the roots `app/core` and `app/plug`, in that order. Each holds a package `suite` whose `__init__.py` binds `__path__`, and `suite/gear.py`. `app/core/run.py` holds `import suite.gear`. Python loads the `__init__.py` and the `gear.py` of whichever of the two roots its path gives first.
///
/// Expected behavior:
/// - `app/core/run.py` has a possible edge to each `gear.py` and, on the way, to each `__init__.py`, and no certain edge;
/// - each `gear.py` bears the module name `suite.gear`.
#[test]
fn a_module_in_the_portions_of_two_roots_of_one_project_is_each_one_s_where_each_holds_an_init() {
    let run = "app/core/run.py";
    let (first, second) = ("app/core/suite/__init__.py", "app/plug/suite/__init__.py");
    let (near, far) = ("app/core/suite/gear.py", "app/plug/suite/gear.py");
    let projects: [(&str, &[&str]); 1] = [("app", &["app/core", "app/plug"])];
    let binds = [(first, "__path__"), (second, "__path__")];
    let imports = [(run, module("suite.gear"))];
    let codebase = by_project(
        &[run, first, near, second, far],
        &projects,
        &imports,
        &binds,
    );

    let read = read(&codebase);

    assert_eq!(
        read.edges,
        sorted(&[
            possible(run, first, PARENT_PACKAGE),
            possible(run, near, IMPORT_STATEMENT),
            possible(run, second, PARENT_PACKAGE),
            possible(run, far, IMPORT_STATEMENT),
        ])
    );
    let name = Some("suite.gear".to_owned());
    assert_eq!(module_name(near, &codebase), name);
    assert_eq!(module_name(far, &codebase), name);
}

/// A regular package that one portion alone holds is taken over a folder with no `__init__.py` of its name, also where that folder stands in the portion of the one `__init__.py`.
///
/// Scenario: of three projects, `pa` alone holds an `__init__.py` of `suite`, which binds `__path__`, and under it `suite/gear/cog.py`, in a folder with no `__init__.py`; `pb` holds a regular package `suite/gear` with `cog.py`. `pc/run.py` holds `import suite.gear.cog`. On every order of its path Python loads `pa/suite/__init__.py`, `pb/suite/gear/__init__.py` and `pb/suite/gear/cog.py`.
///
/// Expected behavior:
/// - `pc/run.py` names `pb/suite/gear/cog.py` for certain, with `pa/suite/__init__.py` and `pb/suite/gear/__init__.py` on the way, each for certain, and has no other edge;
/// - `pa/suite/gear/cog.py` bears no module name.
#[test]
fn a_regular_package_of_one_portion_is_taken_over_a_folder_of_the_one_init_s_portion() {
    let (run, init) = ("pc/run.py", "pa/suite/__init__.py");
    let (hidden, package, taken) = (
        "pa/suite/gear/cog.py",
        "pb/suite/gear/__init__.py",
        "pb/suite/gear/cog.py",
    );
    let projects: [(&str, &[&str]); 3] = [("pa", &["pa"]), ("pb", &["pb"]), ("pc", &["pc"])];
    let imports = [(run, module("suite.gear.cog"))];
    let files = [init, hidden, package, taken, run];
    let codebase = by_project(&files, &projects, &imports, &[(init, "__path__")]);

    let read = read(&codebase);

    assert_eq!(
        read.edges,
        sorted(&[
            certain(run, init, PARENT_PACKAGE),
            certain(run, package, PARENT_PACKAGE),
            certain(run, taken, IMPORT_STATEMENT),
        ])
    );
    assert_eq!(module_name(hidden, &codebase), None);
}

/// A folder with no `__init__.py` that the portion of the one `__init__.py` lacks has no first portion that is known: a module that two of its portions hold is the own project's for a file of a project that holds one, and each one's, as possible, for a file of a project that holds none.
///
/// Scenario: of four projects, `pa` alone holds an `__init__.py` of `suite`, which binds `__path__`, and nothing else of it; `pb` and `pc` each hold `suite/gear/cog.py`, in a folder with no `__init__.py`. `pb/run.py` and `pd/run.py` each hold `import suite.gear.cog`. Python loads `pa/suite/__init__.py` and the `cog.py` of whichever of `pb` and `pc` its path gives first.
///
/// Expected behavior:
/// - `pb/run.py` names its own project's `cog.py` for certain, with `pa/suite/__init__.py` on the way for certain, and has no edge to the one of `pc`;
/// - `pd/run.py` has a possible edge to each `cog.py`, and a possible one to `pa/suite/__init__.py` on the way, though each time it is read gives that edge.
#[test]
fn a_folder_that_the_one_init_s_portion_lacks_has_no_known_first_portion() {
    let (mine, theirs, init) = ("pb/run.py", "pd/run.py", "pa/suite/__init__.py");
    let (own, other) = ("pb/suite/gear/cog.py", "pc/suite/gear/cog.py");
    let projects: [(&str, &[&str]); 4] = [
        ("pa", &["pa"]),
        ("pb", &["pb"]),
        ("pc", &["pc"]),
        ("pd", &["pd"]),
    ];
    let imports = [mine, theirs].map(|run| (run, module("suite.gear.cog")));
    let files = [init, mine, own, other, theirs];
    let codebase = by_project(&files, &projects, &imports, &[(init, "__path__")]);

    let read = read(&codebase);

    assert_eq!(
        read.edges,
        sorted(&[
            certain(mine, init, PARENT_PACKAGE),
            certain(mine, own, IMPORT_STATEMENT),
            possible(theirs, init, PARENT_PACKAGE),
            possible(theirs, own, IMPORT_STATEMENT),
            possible(theirs, other, IMPORT_STATEMENT),
        ])
    );
}

/// A package that extends its path, in the portion of the one `__init__.py` of the package above it, gives its own `__init__.py` alone, though another portion holds an `__init__.py` of it, and its modules are found in each of its portions.
///
/// Scenario: of three projects, `pa` alone holds an `__init__.py` of `suite`, which binds `__path__`. `pa` and `pb` each hold `suite/kit/__init__.py`, each of which binds `__path__`, and `pb` alone holds `suite/kit/bolt.py`. `pc/first.py` holds `import suite.kit`, and `pc/second.py` holds `import suite.kit.bolt`. On every order of its path Python runs `pa/suite/kit/__init__.py`, never the one of `pb`, and loads `pb/suite/kit/bolt.py`.
///
/// Expected behavior:
/// - `pc/first.py` names `pa/suite/kit/__init__.py` for certain, with `pa/suite/__init__.py` on the way, and has no edge to the `__init__.py` of `pb`;
/// - `pc/second.py` names `pb/suite/kit/bolt.py` for certain, with the two `__init__.py` of `pa` on the way, each for certain;
/// - `pb/suite/kit/__init__.py` bears no module name.
#[test]
fn a_nested_extending_package_in_the_one_init_s_portion_gives_its_own_init_alone() {
    let (first, second) = ("pc/first.py", "pc/second.py");
    let (outer, inner) = ("pa/suite/__init__.py", "pa/suite/kit/__init__.py");
    let (unrun, bolt) = ("pb/suite/kit/__init__.py", "pb/suite/kit/bolt.py");
    let projects: [(&str, &[&str]); 3] = [("pa", &["pa"]), ("pb", &["pb"]), ("pc", &["pc"])];
    let binds = [outer, inner, unrun].map(|init| (init, "__path__"));
    let imports = [
        (first, module("suite.kit")),
        (second, module("suite.kit.bolt")),
    ];
    let files = [outer, inner, unrun, bolt, first, second];
    let codebase = by_project(&files, &projects, &imports, &binds);

    let read = read(&codebase);

    assert_eq!(
        read.edges,
        sorted(&[
            certain(first, outer, PARENT_PACKAGE),
            certain(first, inner, IMPORT_STATEMENT),
            certain(second, outer, PARENT_PACKAGE),
            certain(second, inner, PARENT_PACKAGE),
            certain(second, bolt, IMPORT_STATEMENT),
        ])
    );
    assert_eq!(module_name(unrun, &codebase), None);
}
