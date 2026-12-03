// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the file of `a.b` makes and what it loads, asked on each order that counts for a statement `from a.b import c`: the name that an import of that file binds, and the module that each order reads that file as (2.24, 2.52 and 2.57 of `docs/spec/graph.md`). Beside each stands what `CPython` 3.15.2 answered, isolated, on a tree of the same files.

use super::super::{IMPORT_STATEMENT, PARENT_PACKAGE};
use super::{
    built, defines, from, given, loaded, may, module, on_line, said_of, says, stated, sure,
};
use crate::{Certainty, Found, Graph, Head};

/// Returns the facts of an `__init__.py` that binds `__path__` at its top
/// level.
fn extending() -> facts::Facts {
    says(vec![], vec![defines("__path__", &[])])
}

/// Returns the edges of `pa/r1/ns/sub/user.py`, which holds `from . import common`, where `files` stand beside it, its package's file `pa/r1/ns/sub/__init__.py`, which holds `from ns.sub import common`, the module `pa/r1/ns/sub/common.py`, and a second package `ns.sub` of the same project, under `pa/r2`, whose `ns/__init__.py` extends its path and whose `ns/sub/__init__.py` binds `common`.
fn of_the_user(files: Vec<(&'static str, facts::Facts)>, found: &Found) -> Vec<String> {
    let mut all = vec![
        (
            "pa/r1/ns/sub/__init__.py",
            says(vec![from("ns.sub", "common")], vec![]),
        ),
        ("pa/r1/ns/sub/common.py", says(vec![], vec![])),
        (
            "pa/r1/ns/sub/user.py",
            says(vec![from(".", "common")], vec![]),
        ),
        ("pa/r2/ns/__init__.py", extending()),
        (
            "pa/r2/ns/sub/__init__.py",
            says(vec![], vec![defines("common", &[])]),
        ),
    ];
    all.extend(files);
    let snapshot = built(&all, found).freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let edges = loaded(&graph, "pa/r1/ns/sub/user.py");
    let said = edges
        .iter()
        .map(|edge| format!("{} {:?} {}", edge.0, edge.1, edge.3));
    said.collect()
}

/// An import of the package's file binds the name that a `from` statement imports wherever, on the order read, it names another file than the module: the edge to the module is then possible, also where the same import names the module on another order.
///
/// Scenario: the top gives itself as a root, the project `pa` states the roots `pa/r1` and then `pa/r2`, and the project `pb` its own folder. `pa/r1/ns/sub/user.py` holds `from . import common`, beside the module `common.py` and the package's file, which holds `from ns.sub import common`. Under `pa/r2` a package `ns`, whose `__init__.py` extends its path, holds a package `sub` whose file binds `common`. The members are two codebases: in the first `pb/ns/__init__.py` extends its path too, so that the import of the package's file is read with the projects in any order, and names the module `common.py` where `pb` stands before `pa`; in the second `pb` holds no `ns`. The file `user.py` is `pa.r1.ns.sub.user`, by the top's root, and its own statement is read with its own project first: on each of those orders Python ran the package's file, whose import took the name `common` that the package under `pa/r2` binds, and loaded `common.py` under no name.
///
/// Expected behavior:
/// - in the first codebase the edge of `user.py` to `common.py` is possible, and its edge to the package's file certain;
/// - in the second, the same.
#[test]
fn an_import_of_the_package_s_file_binds_the_name_where_it_names_another_file_on_that_order() {
    let found = stated(&[(".", &["."]), ("pa", &["pa/r1", "pa/r2"]), ("pb", &["pb"])]);

    let any_order = of_the_user(vec![("pb/ns/__init__.py", extending())], &found);
    let own_first = of_the_user(vec![("pb/keep.py", says(vec![], vec![]))], &found);

    let expected = [
        format!("pa/r1/ns/sub/__init__.py Certain {PARENT_PACKAGE}"),
        format!("pa/r1/ns/sub/common.py Possible {IMPORT_STATEMENT}"),
    ];
    assert_eq!(any_order, expected);
    assert_eq!(own_first, expected);
}

/// Returns the files of the package `a.b` whose file is `r/a/b/__init__.py`, which holds `imports` and binds `bound`, with its module `c` and a module `b` under `x`, and the file `user`, which holds `from a.b import c`.
fn next_out(
    user: &'static str,
    imports: Vec<super::Placed<facts::Import>>,
    bound: &str,
) -> Vec<(&'static str, facts::Facts)> {
    vec![
        (
            "r/a/b/__init__.py",
            says(imports, vec![defines(bound, &[])]),
        ),
        ("r/a/b/c.py", says(vec![], vec![])),
        ("x/b.py", says(vec![], vec![])),
        (user, says(vec![from("a.b", "c")], vec![])),
    ]
}

/// The projects `d`, `r`, `r/a` and `x`, each stating its own folder.
const FOUR: [(&str, &[&str]); 4] = [
    ("d", &["d"]),
    ("r", &["r"]),
    ("r/a", &["r/a"]),
    ("x", &["x"]),
];

/// The package's file is read, on each order, as the module of the first of its names under the roots for which that order gives it: where its name under the deepest root gives another file on that order, as the module of its name under the next root out.
///
/// Scenario: the roots `x`, `r/a` and `r` are given, in that order. `r/a/b/__init__.py` holds `from . import c` and binds `__getattr__`, beside the module `c.py`; `x/b.py` is a module, which the bare name `b` gives on that order, so that the package's file is `a.b`, by the root `r`, and its statement names `a.b.c`. `r/u.py` holds `from a.b import c`. `CPython` 3.15.2 answered through the repository's asker `[u] - r/a/b/__init__.py r/a/b/c.py`.
///
/// Expected behavior:
/// - `r/u.py` names the module for certain, with the package's file on the way for certain: that file loads the module, read as `a.b`.
#[test]
fn the_package_s_file_is_read_as_the_module_of_its_name_under_the_next_root_out() {
    let files = next_out("r/u.py", vec![from(".", "c")], "__getattr__");

    let snapshot = built(&files, &given(&["x", "r/a", "r"])).freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let expected = [
        sure("r/a/b/__init__.py", PARENT_PACKAGE),
        sure("r/a/b/c.py", IMPORT_STATEMENT),
    ];
    assert_eq!(loaded(&graph, "r/u.py"), expected);
}

/// Where 2.24 asks whether the package's file loads the module, that file is read on each order as the module of the first of its names under the roots for which this order gives it, whatever its own module name is.
///
/// Scenario: the projects `d`, `r`, `r/a` and `x` each state their own folder as their root. `r/a/b/__init__.py` holds `from . import c` and binds `__getattr__`, beside the module `c.py`; its own module name is `b`, by its own project's root. `x/b.py` is a module, and `d/u.py` holds `from a.b import c`. On an order that has `x` before `r/a`, the bare name `b` gives the module of `x`, a run loads the package's file as `a.b`, and its statement names `a.b.c`. On each of the six orders that have `d` first, `CPython` 3.15.2 answered through the repository's asker `[u] - r/a/b/__init__.py r/a/b/c.py`.
///
/// Expected behavior:
/// - `d/u.py` names the module for certain, with the package's file on the way for certain: on every order that file loads the module, as `b.c` or as `a.b.c`;
/// - the package's file has the module name `b`.
#[test]
fn the_package_s_file_is_read_on_each_order_as_the_module_that_the_order_runs_it_as() {
    let files = next_out("d/u.py", vec![from(".", "c")], "__getattr__");

    let snapshot = built(&files, &stated(&FOUR)).freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let expected = [
        sure("r/a/b/__init__.py", PARENT_PACKAGE),
        sure("r/a/b/c.py", IMPORT_STATEMENT),
    ];
    assert_eq!(loaded(&graph, "d/u.py"), expected);
    let init = graph.file("r/a/b/__init__.py").unwrap();
    assert_eq!(graph.module(init), Some("b"));
}

/// The edge to the module is possible where the package's file loads it on some orders alone, each order read by the module that it runs that file as.
///
/// Scenario: the files are those of the test before, save that `r/a/b/__init__.py` binds `c` and holds `import b.c`. Where `r/a` stands before `x`, the bare name `b` gives the package's file, and its statement loads the module, as `b.c`; where `x` stands first, `b` is the module of `x`, in which nothing is looked up, and the statement loads nothing. The codebase is linked with no root given, and under the roots given in each of the six orders that have `d` first. Through the repository's asker `CPython` 3.15.2 answered `[u] - r/a/b/__init__.py` on each order that has `r/a` before `x`: the package's file ran and bound `c`, and the asker names no file for `a.b.c`, the module's file being loaded there as `b.c`, which it does not show. On each order that has `x` first the package's file itself raises, and the asker has no answer: the values of those orders are worked from 2.24.
///
/// Expected behavior:
/// - with no root given `d/u.py` names the module as possible, with the package's file on the way for certain;
/// - under the three orders given that have `r/a` before `x` it names the module for certain, and under the three that have `x` first as possible.
#[test]
fn the_edge_is_possible_where_the_package_s_file_loads_the_module_on_some_orders_alone() {
    let files = next_out("d/u.py", vec![module("b.c")], "c");
    let under = |roots: [&str; 4]| {
        let snapshot = built(&files, &given(&roots)).freeze().unwrap();
        let graph: Graph<'_, Head> = Graph::of(&snapshot);
        let edges = loaded(&graph, "d/u.py");
        let to_the_module = edges.into_iter().find(|edge| edge.0 == "r/a/b/c.py");
        to_the_module.map(|edge| edge.1)
    };

    let snapshot = built(&files, &stated(&FOUR)).freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let loads = [
        ["d", "r", "r/a", "x"],
        ["d", "r/a", "r", "x"],
        ["d", "r/a", "x", "r"],
    ]
    .map(under);
    let loads_nothing = [
        ["d", "r", "x", "r/a"],
        ["d", "x", "r", "r/a"],
        ["d", "x", "r/a", "r"],
    ]
    .map(under);

    let expected = [
        sure("r/a/b/__init__.py", PARENT_PACKAGE),
        may("r/a/b/c.py", IMPORT_STATEMENT),
    ];
    assert_eq!(loaded(&graph, "d/u.py"), expected);
    assert_eq!(loads, [Some(Certainty::Certain); 3]);
    assert_eq!(loads_nothing, [Some(Certainty::Possible); 3]);
}

/// A statement of the package's file that names nothing is passed over, and the statement after it is asked whether it loads the module.
///
/// Scenario: the top is the one root given. `p/__init__.py` binds `n` and holds `from ... import q`, whose level leaves no part of its package, so that it names nothing, and then `import p.n`, beside the module `p/n.py`. `q.py` holds `from p import n`.
///
/// Expected behavior:
/// - `q.py` names `p/n.py` for certain, with the package's file on the way: the second statement of that file loads the module.
#[test]
fn a_statement_of_the_package_s_file_that_names_nothing_is_passed_over() {
    let init = says(
        vec![from("...", "q"), module("p.n")],
        vec![defines("n", &[])],
    );
    let files = [
        ("p/__init__.py", init),
        ("p/n.py", says(vec![], vec![])),
        ("q.py", says(vec![from("p", "n")], vec![])),
    ];

    let snapshot = built(&files, &given(&["."])).freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let expected = [
        sure("p/__init__.py", PARENT_PACKAGE),
        sure("p/n.py", IMPORT_STATEMENT),
    ];
    assert_eq!(loaded(&graph, "q.py"), expected);
}

/// A package's file that the orders run by its name under a root further out, its name under its own root giving another file, is read as that module where it is asked whether it loads the module named.
///
/// Scenario: the top states itself as a root, and the project `pb` the roots `pb/r1` and then `pb/r2`. Each of the two holds a package `ns`; the file of the second binds `sub` and holds `from . import sub`, beside the module `pb/r2/ns/sub.py`. The bare name `ns` gives the package of `pb/r1` on every allowed order, so the file of the second is `pb.r2.ns`, by the top's root, and its statement names `pb.r2.ns.sub`. `top.py` holds `from pb.r2.ns import sub`. On each allowed order `CPython` 3.15.2 answered through the repository's asker `[top] - - pb/r2/ns/__init__.py pb/r2/ns/sub.py`.
///
/// Expected behavior:
/// - `top.py` names the module for certain, with the package's file on the way for certain;
/// - the package's file names the module for certain.
#[test]
fn a_package_s_file_run_by_its_second_name_loads_the_module_that_it_names_by_that_name() {
    let init = says(vec![from(".", "sub")], vec![defines("sub", &[])]);
    let files = [
        ("pb/r1/ns/__init__.py", says(vec![], vec![])),
        ("pb/r2/ns/__init__.py", init),
        ("pb/r2/ns/sub.py", says(vec![], vec![])),
        ("top.py", says(vec![from("pb.r2.ns", "sub")], vec![])),
    ];
    let found = stated(&[(".", &["."]), ("pb", &["pb/r1", "pb/r2"])]);

    let snapshot = built(&files, &found).freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let expected = [
        sure("pb/r2/ns/__init__.py", PARENT_PACKAGE),
        sure("pb/r2/ns/sub.py", IMPORT_STATEMENT),
    ];
    assert_eq!(loaded(&graph, "top.py"), expected);
    let own = [sure("pb/r2/ns/sub.py", IMPORT_STATEMENT)];
    assert_eq!(loaded(&graph, "pb/r2/ns/__init__.py"), own);
}

/// A statement of the package's file that names nothing is passed over also where the file is asked on each order, and the statement after it loads the module.
///
/// Scenario: the top states itself as a root, and the project `pb` the roots `pb/r1` and then `pb/r2`. Each of the two holds a package `ns`. The file of the second holds `from ..... import q`, whose level leaves no part of its package, then `from . import sub`, and under them binds `sub`, beside the module `pb/r2/ns/sub.py`. The bare name `ns` gives the package of `pb/r1` on every allowed order, so the file of the second is `pb.r2.ns`, and is asked on each order what it loads. `top.py` holds `from pb.r2.ns import sub`. On each of the two orders `CPython` 3.15.2, with the first statement in a `try`, answered through the repository's asker `[top] - - pb/r2/ns/__init__.py pb/r2/ns/sub.py`.
///
/// Expected behavior:
/// - `top.py` names the module for certain, with the package's file on the way for certain.
#[test]
fn a_statement_that_names_nothing_is_passed_over_where_the_file_is_asked_on_each_order() {
    let init = says(
        vec![from(".....", "q"), on_line(from(".", "sub"), 2)],
        vec![on_line(defines("sub", &[]), 3)],
    );
    let files = [
        ("pb/r1/ns/__init__.py", says(vec![], vec![])),
        ("pb/r2/ns/__init__.py", init),
        ("pb/r2/ns/sub.py", says(vec![], vec![])),
        ("top.py", says(vec![from("pb.r2.ns", "sub")], vec![])),
    ];
    let found = stated(&[(".", &["."]), ("pb", &["pb/r1", "pb/r2"])]);

    let of_the_top = said_of(&files, &found, "top.py");

    let expected = [
        format!("pb/r2/ns/__init__.py Certain {PARENT_PACKAGE}"),
        format!("pb/r2/ns/sub.py Certain {IMPORT_STATEMENT}"),
    ];
    assert_eq!(of_the_top, expected);
}

/// An import of the package's file that names the module on some ways of its name, and another file on others, is asked on each order: the edge is possible where one order that counts has it name the other file.
///
/// Scenario: the top states itself as a root, the project `pa` the roots `pa`, `pa/ns` and `pa/ns/sub`, and the project `pb` its own folder. `pa/ns/sub/__init__.py` holds `import x`, beside `pa/ns/sub/x.py`, and `pb/x.py` stands under the other project. `use.py`, `pa/use_a.py` and `pb/use_b.py` each hold `from ns.sub import x`. Asked with each of the three on each of the six orders that keep a project's roots together, `CPython` 3.15.2 ran the package's file and held no module `ns.sub.x`; asked with the package's file, its `import x` took `pa/ns/sub/x.py` on the three orders that have the roots of `pa` before `pb`, and `pb/x.py` on the other three.
///
/// Expected behavior:
/// - the edge of `use.py` to `pa/ns/sub/x.py` is possible: of its two orders, one has `pb` first of the two;
/// - the edge of `pb/use_b.py` is possible: on its orders the import names `pb/x.py`;
/// - the edge of `pa/use_a.py` is certain: on its orders the import names that file;
/// - each has the package's file on the way for certain.
#[test]
fn an_import_that_names_the_module_on_some_ways_alone_is_asked_on_each_order() {
    let asks = || says(vec![from("ns.sub", "x")], vec![]);
    let files = [
        ("pa/ns/sub/__init__.py", says(vec![module("x")], vec![])),
        ("pa/ns/sub/x.py", says(vec![], vec![])),
        ("pa/use_a.py", asks()),
        ("pb/use_b.py", asks()),
        ("pb/x.py", says(vec![], vec![])),
        ("use.py", asks()),
    ];
    let roots_of_a: &[&str] = &["pa", "pa/ns", "pa/ns/sub"];
    let found = stated(&[(".", &["."]), ("pa", roots_of_a), ("pb", &["pb"])]);

    let of_the_top = said_of(&files, &found, "use.py");
    let of_a = said_of(&files, &found, "pa/use_a.py");
    let of_b = said_of(&files, &found, "pb/use_b.py");

    let with = |certainty: Certainty| {
        [
            format!("pa/ns/sub/__init__.py Certain {PARENT_PACKAGE}"),
            format!("pa/ns/sub/x.py {certainty:?} {IMPORT_STATEMENT}"),
        ]
    };
    assert_eq!(of_the_top, with(Certainty::Possible));
    assert_eq!(of_b, with(Certainty::Possible));
    assert_eq!(of_a, with(Certainty::Certain));
}

/// An import of the package's file that names the module on the ways that give one package for its name, and a name of another file on the others, leaves the edge possible.
///
/// Scenario: the projects `d`, `pa`, `pa/inner` and `pc` each state their own folder as their root. `pa/inner/q/__init__.py` holds `from inner.q import x`, beside `pa/inner/q/x.py`; `pa/inner/__init__.py` and `pc/inner/__init__.py` say nothing, and `pc/inner/q.py` binds `x`. `d/u.py` holds `from q import x`. Asked with `d/u.py` on each of the 24 orders, `CPython` 3.15.2 ran `pa/inner/q/__init__.py` and held no module `q.x`; asked with that file, run as `q`, it loaded `pa/inner/q/x.py` on the 12 orders that have `pa` before `pc`, and took `x` from `pc/inner/q.py` on the other 12.
///
/// Expected behavior:
/// - the edge of `d/u.py` to `pa/inner/q/x.py` is possible, and its edge to the package's file, on the way, certain.
#[test]
fn an_import_that_names_the_module_through_one_of_two_packages_leaves_the_edge_possible() {
    let empty = || says(vec![], vec![]);
    let files = [
        ("d/u.py", says(vec![from("q", "x")], vec![])),
        ("pa/inner/__init__.py", empty()),
        (
            "pa/inner/q/__init__.py",
            says(vec![from("inner.q", "x")], vec![]),
        ),
        ("pa/inner/q/x.py", empty()),
        ("pc/inner/__init__.py", empty()),
        ("pc/inner/q.py", says(vec![], vec![defines("x", &[])])),
    ];
    let found = stated(&[
        ("d", &["d"]),
        ("pa", &["pa"]),
        ("pa/inner", &["pa/inner"]),
        ("pc", &["pc"]),
    ]);

    let of_the_user = said_of(&files, &found, "d/u.py");

    let expected = [
        format!("pa/inner/q/__init__.py Certain {PARENT_PACKAGE}"),
        format!("pa/inner/q/x.py Possible {IMPORT_STATEMENT}"),
    ];
    assert_eq!(of_the_user, expected);
}

/// A package's file is read, on each order, as the module of the first of its names under the roots for which that order gives it, and not as the module that the statement reached it by: the edge is possible where every run loads the module.
///
/// Scenario: five projects each have their own folder as their one root: `d`, `r`, `r/a`, `x` and `y`. `d/u.py` holds `from a.b import c`. `r/a/b/__init__.py` binds `__path__`, holds `from . import c` under it and, under that, defines a `__getattr__`. `y/a/b/c.py` is the one module of that name, and `x/b/k.py` makes `x/b` a folder of the name `b`. Asked with `d/u.py` on each of the 120 orders of the five roots, `CPython` 3.15.2 ran `r/a/b/__init__.py` as `a.b` and loaded `y/a/b/c.py` on every one: run as `a.b`, the file's `from . import c` asks for `a.b.c`. The page reads the file, on each order, as the module of the first of its names under the roots for which that order gives it (2.52): its name under the deeper root `r/a` is `b`, every order gives the file for `b`, and as `b` its statement asks for `b.c`, which nothing gives.
///
/// Expected behavior:
/// - the edge from `d/u.py` to `r/a/b/__init__.py` is certain, by a parent package;
/// - its edge to `y/a/b/c.py` is possible: the file makes the name `c` by its `__getattr__`, and read as `b` it loads no `y/a/b/c.py`.
#[test]
fn a_package_s_file_is_read_as_the_module_that_each_order_runs_it_as() {
    let init = says(
        vec![on_line(from(".", "c"), 2)],
        vec![
            defines("__path__", &[]),
            on_line(defines("__getattr__", &[]), 3),
        ],
    );
    let files = [
        ("d/u.py", says(vec![from("a.b", "c")], vec![])),
        ("r/a/b/__init__.py", init),
        ("x/b/k.py", says(vec![], vec![])),
        ("y/a/b/c.py", says(vec![], vec![])),
    ];
    let found = stated(&[
        ("d", &["d"]),
        ("r", &["r"]),
        ("r/a", &["r/a"]),
        ("x", &["x"]),
        ("y", &["y"]),
    ]);

    let of_the_user = said_of(&files, &found, "d/u.py");

    let expected = [
        format!("r/a/b/__init__.py Certain {PARENT_PACKAGE}"),
        format!("y/a/b/c.py Possible {IMPORT_STATEMENT}"),
    ];
    assert_eq!(of_the_user, expected);
}

/// Where an import of the package's file names the module on some orders alone, and a statement of that file loads the module on the others, the edge is certain: each order is asked for itself.
///
/// Scenario: five projects each have their own folder as their one root: the top, `d`, `m`, `r` and `r/w`. `m/w/__init__.py` binds `__path__` and holds `lazy import c` and under it `import r.w.c`. The codebase holds `c.py`, `r/w/c.py` and `r/w/r/w/c.py`, and `d/u.py` holds `from w import c`, which names `r/w/c.py`: the package `w` extends over the folder `r/w`. The lazy import binds `c`: on the orders that have the root `r/w` before the top it names `r/w/c.py`, the module itself, and on the others `c.py`. And `import r.w.c` loads `r/w/c.py` on the orders that have the top before `r/w`, and `r/w/r/w/c.py` on the others. Run with `d/u.py` on each of the 120 orders of the five roots, `CPython` 3.15.2 held `r/w/c.py` among its modules on every one: as `r.w.c` on the 60 that have the top first of the two, and as `c`, once the name is read from the package, on the other 60.
///
/// Expected behavior:
/// - the edge from `d/u.py` to `m/w/__init__.py` is certain, by a parent package;
/// - its edge to `r/w/c.py` is certain: on each order either the import that binds `c` names that file, or the statement under it loads it.
#[test]
fn an_edge_is_certain_where_each_order_names_the_module_or_loads_it() {
    let empty = || says(vec![], vec![]);
    let mut lazy = module("c");
    lazy.item.lazy = true;
    let init = says(
        vec![on_line(lazy, 2), on_line(module("r.w.c"), 3)],
        vec![defines("__path__", &[])],
    );
    let files = [
        ("c.py", empty()),
        ("d/u.py", says(vec![from("w", "c")], vec![])),
        ("m/w/__init__.py", init),
        ("r/w/c.py", empty()),
        ("r/w/r/w/c.py", empty()),
    ];
    let found = stated(&[
        (".", &["."]),
        ("d", &["d"]),
        ("m", &["m"]),
        ("r", &["r"]),
        ("r/w", &["r/w"]),
    ]);

    let of_the_user = said_of(&files, &found, "d/u.py");

    let expected = [
        format!("m/w/__init__.py Certain {PARENT_PACKAGE}"),
        format!("r/w/c.py Certain {IMPORT_STATEMENT}"),
    ];
    assert_eq!(of_the_user, expected);
}
