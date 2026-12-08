// SPDX-License-Identifier: MIT OR Apache-2.0
//! A root that two projects give: each one's own, where its own order of roots has it, and standing once on a run's path, where the first of them has it (2.36 and 2.57 of `docs/spec/graph.md`). Beside the first stands what `CPython` 3.15.2 answered, isolated, on each project's own path.

use super::super::{IMPORT_STATEMENT, PARENT_PACKAGE};
use super::{built, defines, lacks, loaded, may, module, says, stated, sure};
use crate::{Graph, Head};

/// A root that two projects give is each one's own, where its own order of roots has it, so a file of a third project, whose statements are read on each order of the two, gets a possible edge to what each order gives.
///
/// Scenario: the project `left` states the roots `left` and `shared`, in that order, the project `right` states `shared` and `right`, and `third` states its own folder. `left` and `shared` each hold `tool.py` and a regular package `pack`, of which the one in `shared` alone holds `deep.py`; `right` holds `other.py`. `third/main.py` holds `import tool` and `import pack.deep`. Python loads `left/tool.py` on the path of `left`, and `shared/tool.py` on the path of `right`.
///
/// Expected behavior:
/// - `third/main.py` has a possible edge to each `tool.py`, and no certain one;
/// - it writes no missing import: the order that has `right` before `left` gives `pack.deep`;
/// - its edges of `import pack.deep` are possible: by a parent package to `left/pack/__init__.py`, which the order that has `left` before `right` loads on the way where the statement fails, and to `shared/pack/deep.py`, with `shared/pack/__init__.py` on the way.
#[test]
fn a_root_that_two_projects_give_is_each_one_s_own_at_its_own_place() {
    let main = vec![module("tool"), module("pack.deep")];
    let empty = || says(vec![], vec![]);
    let files = [
        ("left/pack/__init__.py", empty()),
        ("left/tool.py", empty()),
        ("right/other.py", empty()),
        ("shared/pack/__init__.py", empty()),
        ("shared/pack/deep.py", empty()),
        ("shared/tool.py", empty()),
        ("third/main.py", says(main, vec![])),
    ];
    let found = stated(&[
        ("left", &["left", "shared"]),
        ("right", &["shared", "right"]),
        ("third", &["third"]),
    ]);

    let snapshot = built(&files, &found).freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let expected = [
        may("left/pack/__init__.py", PARENT_PACKAGE),
        may("left/tool.py", IMPORT_STATEMENT),
        may("shared/pack/__init__.py", PARENT_PACKAGE),
        may("shared/pack/deep.py", IMPORT_STATEMENT),
        may("shared/tool.py", IMPORT_STATEMENT),
    ];
    assert_eq!(loaded(&graph, "third/main.py"), expected);
    assert_eq!(lacks(&graph, "third/main.py"), [""; 0]);
}

/// A root that two projects give stands once on a run's path, where the first of them has it, so a module that one portion under another root holds is found once, and for certain.
///
/// Scenario: the project `left` states the roots `shared` and `left`, and the project `right` states `shared` alone. `shared` and `left` each hold a package `crate` whose `__init__.py` binds `__path__`, and `left/crate/tag.py` is the one module of the name. `left/app.py` holds `import crate.tag`. Whichever project brings `shared`, it stands before `left` on every allowed order, also with the projects in any order.
///
/// Expected behavior:
/// - `left/app.py` names `left/crate/tag.py` for certain;
/// - it has a certain edge to the `__init__.py` of `shared` on the way, none to the one of `left`, and no other edge.
#[test]
fn a_root_that_two_projects_give_is_tried_once() {
    let extending = || says(vec![], vec![defines("__path__", &[])]);
    let files = [
        ("left/app.py", says(vec![module("crate.tag")], vec![])),
        ("left/crate/__init__.py", extending()),
        ("left/crate/tag.py", says(vec![], vec![])),
        ("right/app.py", says(vec![], vec![])),
        ("shared/crate/__init__.py", extending()),
    ];
    let found = stated(&[("left", &["shared", "left"]), ("right", &["shared"])]);

    let snapshot = built(&files, &found).freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let expected = [
        sure("left/crate/tag.py", IMPORT_STATEMENT),
        sure("shared/crate/__init__.py", PARENT_PACKAGE),
    ];
    assert_eq!(loaded(&graph, "left/app.py"), expected);
}

/// A module that two roots hold is, for a file of a third project, the one of the root that stands first on each order of the other two projects, each of which gives its roots in its own order.
///
/// Scenario: the project `left` states the roots `shared` and `left`, the project `right` states `right` and then `shared`, and `third` states its own folder. `shared` and `right` each hold `gear.py`. `third/main.py` holds `import gear`. Python loads `shared/gear.py` on the path of `left`, and `right/gear.py` on the path of `right`.
///
/// Expected behavior:
/// - `third/main.py` has a possible edge to each `gear.py`, and no certain one.
#[test]
fn each_project_s_copy_is_the_first_in_its_own_order() {
    let empty = || says(vec![], vec![]);
    let files = [
        ("left/app.py", empty()),
        ("right/gear.py", empty()),
        ("shared/gear.py", empty()),
        ("third/main.py", says(vec![module("gear")], vec![])),
    ];
    let found = stated(&[
        ("left", &["shared", "left"]),
        ("right", &["right", "shared"]),
        ("third", &["third"]),
    ]);

    let snapshot = built(&files, &found).freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let expected = [
        may("right/gear.py", IMPORT_STATEMENT),
        may("shared/gear.py", IMPORT_STATEMENT),
    ];
    assert_eq!(loaded(&graph, "third/main.py"), expected);
}

/// A package under a root that two projects give is taken once for a file of a third project: the name gives it alone, for certain.
///
/// Scenario: the projects `left` and `right` each state the one root `shared`, which holds a regular package `kit` with `bolt.py`; no other root holds a `kit`. `third/run.py`, of a third project, holds `import kit.bolt`. Python loads `shared/kit/__init__.py` and `shared/kit/bolt.py` on any path that holds `shared`.
///
/// Expected behavior:
/// - `third/run.py` names `shared/kit/bolt.py` for certain, with `shared/kit/__init__.py` on the way for certain, and has no possible edge;
/// - it writes no missing import.
#[test]
fn a_package_under_a_root_that_two_projects_give_is_taken_once_by_a_third() {
    let empty = || says(vec![], vec![]);
    let files = [
        ("shared/kit/__init__.py", empty()),
        ("shared/kit/bolt.py", empty()),
        ("third/run.py", says(vec![module("kit.bolt")], vec![])),
    ];
    let found = stated(&[
        ("left", &["shared"]),
        ("right", &["shared"]),
        ("third", &["third"]),
    ]);

    let snapshot = built(&files, &found).freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let expected = [
        sure("shared/kit/__init__.py", PARENT_PACKAGE),
        sure("shared/kit/bolt.py", IMPORT_STATEMENT),
    ];
    assert_eq!(loaded(&graph, "third/run.py"), expected);
    assert_eq!(lacks(&graph, "third/run.py"), [""; 0]);
}
