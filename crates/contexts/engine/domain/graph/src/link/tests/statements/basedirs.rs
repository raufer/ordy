// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a statement names through the basedirs that pytest puts on Python's path: the basedir of each file that pytest imports by its path, the files that stand in one, a name read through the file's own, and one read through another (2.77 to 2.81 of `docs/spec/graph.md`).

use std::num::NonZeroU32;

use facts::{Body, Facts, Within};

use super::super::super::{BASEDIR, IMPORT_STATEMENT, PARENT_PACKAGE};
use super::super::{
    Loaded, defines, lacks, linked, may, module, on_line, outside, says, standing, sure,
};
use crate::{Certainty, Graph, Head, Loads};

/// Returns the facts of a file whose statements are `import` of each of
/// `modules`, at the top level.
pub(super) fn importing(modules: &[&str]) -> Facts {
    says(
        modules.iter().map(|name| module(name)).collect(),
        Vec::new(),
    )
}

/// Returns the edges that a statement gives from the file at `path` in
/// `graph`, those that keep a line, in the order of `loaded`: the edges
/// of pytest's loading that no statement gives left out (2.66).
pub(super) fn named<'bytes>(graph: &Graph<'bytes, Head>, path: &str) -> Vec<Loaded<'bytes>> {
    let file = graph.file(path).unwrap();
    let mut given: Vec<Loaded<'bytes>> = graph
        .edges_from(file)
        .filter(|edge| graph.line(*edge).is_some())
        .map(|edge| {
            let to = graph.path(edge.to).unwrap();
            (
                to,
                edge.certainty,
                edge.loads,
                graph.label(edge.mechanism).unwrap(),
            )
        })
        .collect();
    given.sort_unstable_by_key(|(to, _, loads, label)| (*to, *label, *loads));
    given
}

/// A test imports a helper of its basedir by its bare name, and a helper that stands in that basedir imports another so, each by the mechanism `basedir` with its certainty, hop word and line, while a name that the basedir does not hold is read on the roots alone.
///
/// Scenario: under the root `src`, given, the package `src/app` holds `core.py`; the folder `tests`, which holds no `__init__.py`, holds `conftest.py`, `helpers.py`, `fakes.py`, `test_a.py` and the package `tests/pkg` with `data.py` and `test_b.py`. `tests/test_a.py` holds `import helpers` on line 3, `import helpers.nothing` on line 4, `import ext.nothing`, where `tests/ext/__init__.py` binds `__path__`, `import app.core`, `import app.nothing`, `import requests`, and `import fakes` in a function's body; `tests/helpers.py` holds `import fakes`; `tests/conftest.py` holds `import helpers`; `tests/pkg/test_b.py` holds `import helpers` and `import pkg.data`. pytest imports `tests/test_a.py` as `test_a`, with `tests` first on Python's path, and `tests/pkg/test_b.py` as `pkg.test_b`, with `tests` too.
///
/// Expected behavior:
/// - `tests/test_a.py` has a certain edge at import by `basedir` to `tests/helpers.py`, keeping line 3, the one that `helpers.nothing` gives on its way among it, and one later to `tests/fakes.py`; and to `src/app/core.py` by an import statement and to `src/app/__init__.py` by a parent package, as the roots give them;
/// - it has a certain edge by `basedir` to `tests/ext/__init__.py`;
/// - it writes the missing import `app.nothing`, read on the roots, and none of `helpers.nothing`, read through the basedir; and names the external package `requests`, and none of `helpers`, `fakes` or `ext.nothing`, read through the basedir;
/// - `tests/helpers.py` has a certain edge at import to `tests/fakes.py`, and `tests/conftest.py` one to `tests/helpers.py`;
/// - `tests/pkg/test_b.py` has one to `tests/helpers.py`, one to `tests/pkg/data.py` and one to `tests/pkg/__init__.py`, on the way, each by `basedir`.
#[test]
fn a_test_and_its_helpers_import_a_helper_of_their_basedir_by_its_bare_name() {
    let function = Within::Body(Body::Function { name: "f".into() });
    let test_a = says(
        vec![
            on_line(module("helpers"), 3),
            on_line(module("helpers.nothing"), 4),
            module("ext.nothing"),
            module("app.core"),
            module("app.nothing"),
            module("requests"),
            standing(module("fakes"), &[function]),
        ],
        Vec::new(),
    );
    let files = [
        ("src/app/__init__.py", importing(&[])),
        ("src/app/core.py", importing(&[])),
        ("tests/conftest.py", importing(&["helpers"])),
        ("tests/helpers.py", importing(&["fakes"])),
        ("tests/fakes.py", importing(&[])),
        (
            "tests/ext/__init__.py",
            says(Vec::new(), vec![defines("__path__", &[])]),
        ),
        ("tests/test_a.py", test_a),
        ("tests/pkg/__init__.py", importing(&[])),
        ("tests/pkg/data.py", importing(&[])),
        ("tests/pkg/test_b.py", importing(&["helpers", "pkg.data"])),
    ];

    let snapshot = linked(&files, &["src"]);

    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let later = ("tests/fakes.py", Certainty::Certain, Loads::Later, BASEDIR);
    let expected: [(&str, Vec<Loaded<'_>>); 4] = [
        (
            "tests/test_a.py",
            vec![
                sure("src/app/__init__.py", PARENT_PACKAGE),
                sure("src/app/core.py", IMPORT_STATEMENT),
                sure("tests/ext/__init__.py", BASEDIR),
                later,
                sure("tests/helpers.py", BASEDIR),
            ],
        ),
        ("tests/helpers.py", vec![sure("tests/fakes.py", BASEDIR)]),
        ("tests/conftest.py", vec![sure("tests/helpers.py", BASEDIR)]),
        (
            "tests/pkg/test_b.py",
            vec![
                sure("tests/helpers.py", BASEDIR),
                sure("tests/pkg/__init__.py", BASEDIR),
                sure("tests/pkg/data.py", BASEDIR),
            ],
        ),
    ];
    for (path, edges) in expected {
        assert_eq!(named(&graph, path), edges, "{path}");
    }
    let test_a = graph.file("tests/test_a.py").unwrap();
    let helpers = graph.file("tests/helpers.py").unwrap();
    let edge = graph
        .edges_from(test_a)
        .find(|edge| edge.to == helpers)
        .unwrap();
    assert_eq!(graph.line(edge), NonZeroU32::new(3));
    assert_eq!(lacks(&graph, "tests/test_a.py"), ["app.nothing"]);
    assert_eq!(outside(&graph), ["requests"]);
}

/// A basedir's package or module of a name decides before any root's, its folder with no `__init__.py` decides nothing, and a basedir that is a root reads as that root.
///
/// Scenario: under the roots `lib` and then the top, given, `lib` holds `utils.py`, `helpers.py` and the package `lib/app` with `core.py`; the top holds `helpers.py` and `test_top.py`; the folder `tests`, with no `__init__.py`, holds `utils.py`, `test_a.py` and the folder `tests/app` with no `__init__.py`, which holds `extra.py`, and the folder `tests/solo` with no `__init__.py`, which holds `x.py` and the package `tests/solo/pkg`. `tests/test_a.py` holds `import utils`, `import app.core`, `import solo.x` and `import solo.pkg.nothing`; `test_top.py`, whose basedir is the top, a root, holds `import helpers`.
///
/// Expected behavior:
/// - `tests/test_a.py` has a certain edge by `basedir` to `tests/utils.py`, and a possible one by an import statement to `lib/utils.py`, the roots' reading beside it, which a whole run may have loaded first;
/// - it has a certain edge to `lib/app/core.py` by an import statement and to `lib/app/__init__.py` by a parent package, the root's regular package deciding before the basedir's folder;
/// - it has a possible edge by `basedir` to `tests/solo/x.py`, a portion of a namespace package that Python takes where no other folder holds `solo`, and to `tests/solo/pkg/__init__.py`, on the way to a name that gives nothing, as its own basedir is read whole; and names the external package `solo`, as the roots read it, and no missing import;
/// - `test_top.py` has a certain edge to `lib/helpers.py`, the first root's, and none to the top's `helpers.py`.
#[test]
fn a_basedir_decides_before_the_roots_and_one_that_is_a_root_reads_as_that_root() {
    let files = [
        ("lib/utils.py", importing(&[])),
        ("lib/helpers.py", importing(&[])),
        ("lib/app/__init__.py", importing(&[])),
        ("lib/app/core.py", importing(&[])),
        ("helpers.py", importing(&[])),
        ("test_top.py", importing(&["helpers"])),
        ("tests/utils.py", importing(&[])),
        (
            "tests/test_a.py",
            importing(&["utils", "app.core", "solo.x", "solo.pkg.nothing"]),
        ),
        ("tests/app/extra.py", importing(&[])),
        ("tests/solo/x.py", importing(&[])),
        ("tests/solo/pkg/__init__.py", importing(&[])),
    ];

    let snapshot = linked(&files, &["lib", "."]);

    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    assert_eq!(
        named(&graph, "tests/test_a.py"),
        [
            sure("lib/app/__init__.py", PARENT_PACKAGE),
            sure("lib/app/core.py", IMPORT_STATEMENT),
            may("lib/utils.py", IMPORT_STATEMENT),
            may("tests/solo/pkg/__init__.py", BASEDIR),
            may("tests/solo/x.py", BASEDIR),
            sure("tests/utils.py", BASEDIR),
        ]
    );
    assert_eq!(outside(&graph), ["solo"]);
    assert_eq!(lacks(&graph, "tests/test_a.py"), [""; 0]);
    assert_eq!(
        named(&graph, "test_top.py"),
        [sure("lib/helpers.py", IMPORT_STATEMENT)]
    );
}

/// A test's basedir is the first folder upward that holds no `__init__.py` or whose name is no identifier, a keyword being one; the `__init__.py` of a package above a test module gives a basedir of its own; and a file whose folder by that rule is no basedir stands in none.
///
/// Scenario: under the top, given, each test below imports a helper by its bare name. `top/gap/inner/test_b.py`, in a package `top/gap/inner` under the folder `top/gap` with no `__init__.py`, holds `import h1`, and `top/gap/h1.py` stands there; `my-app/tests/test_c.py`, in a package `my-app/tests` of the package `my-app`, whose name is no identifier, holds `import tests.h2`, with `my-app/tests/h2.py`; `k/class/test_d.py`, in a package named by the keyword `class` under `k`, which holds no `__init__.py`, holds `import h3`, with `k/h3.py` and `k/class/h3.py`; `outer/deep/__init__.py`, the package of `outer/deep/a/test_e.py` across the folder `a` with no `__init__.py`, holds `import h4`, with `outer/h4.py`; and `tests/support/h5.py`, in a folder with no `__init__.py` and no test, holds `import helpers`, with `tests/test_f.py` and `tests/helpers.py` above it.
///
/// Expected behavior:
/// - `top/gap/inner/test_b.py` has a certain edge by `basedir` to `top/gap/h1.py`;
/// - `my-app/tests/test_c.py` has one to `my-app/tests/h2.py` and one to `my-app/tests/__init__.py`, on the way;
/// - `k/class/test_d.py` has one to `k/h3.py`, and none to `k/class/h3.py`;
/// - `outer/deep/__init__.py` has one to `outer/h4.py`;
/// - `tests/support/h5.py` has none, and the external package `helpers` is named.
#[test]
fn a_basedir_is_the_first_folder_upward_that_is_no_package_of_an_identifier() {
    let files = [
        ("top/__init__.py", importing(&[])),
        ("top/gap/h1.py", importing(&[])),
        ("top/gap/inner/__init__.py", importing(&[])),
        ("top/gap/inner/test_b.py", importing(&["h1"])),
        ("my-app/__init__.py", importing(&[])),
        ("my-app/tests/__init__.py", importing(&[])),
        ("my-app/tests/h2.py", importing(&[])),
        ("my-app/tests/test_c.py", importing(&["tests.h2"])),
        ("k/h3.py", importing(&[])),
        ("k/class/__init__.py", importing(&[])),
        ("k/class/h3.py", importing(&[])),
        ("k/class/test_d.py", importing(&["h3"])),
        ("outer/h4.py", importing(&[])),
        ("outer/deep/__init__.py", importing(&["h4"])),
        ("outer/deep/a/test_e.py", importing(&[])),
        ("tests/helpers.py", importing(&[])),
        ("tests/test_f.py", importing(&[])),
        ("tests/support/h5.py", importing(&["helpers"])),
    ];

    let snapshot = linked(&files, &["."]);

    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let expected: [(&str, Vec<Loaded<'_>>); 5] = [
        (
            "top/gap/inner/test_b.py",
            vec![sure("top/gap/h1.py", BASEDIR)],
        ),
        (
            "my-app/tests/test_c.py",
            vec![
                sure("my-app/tests/__init__.py", BASEDIR),
                sure("my-app/tests/h2.py", BASEDIR),
            ],
        ),
        ("k/class/test_d.py", vec![sure("k/h3.py", BASEDIR)]),
        ("outer/deep/__init__.py", vec![sure("outer/h4.py", BASEDIR)]),
        ("tests/support/h5.py", Vec::new()),
    ];
    for (path, edges) in expected {
        assert_eq!(named(&graph, path), edges, "{path}");
    }
    assert_eq!(outside(&graph), ["helpers"]);
}

/// A name that several basedirs hold is read through the file's own with its certainty and through each other as possible where that one names a file for the whole name, a reading through another names no external package, and a file that stands in no basedir reads none.
///
/// Scenario: under the root `src`, given, the folders `a/tests`, `b/tests` and `c/tests`, none of which holds an `__init__.py`, each hold a `conftest.py` and a test module, and `b/tests` holds `shared.py`, `c/tests` a folder `shared` with no `__init__.py`, which holds `x.py`. `b/tests` and `c/tests` each hold a package `kit`, and only `c/tests/kit` holds `part.py`. `a/tests/test_a.py` holds `import conftest`, `import shared`, `import shared.x` and `import kit.part`; `src/app.py` holds `import conftest`.
///
/// Expected behavior:
/// - `a/tests/test_a.py` has a certain edge by `basedir` to `a/tests/conftest.py`, and a possible one to `b/tests/conftest.py` and to `c/tests/conftest.py`;
/// - it has a possible edge to `b/tests/shared.py`, none into `c/tests/shared`, a folder, for `shared`, and a possible one to `c/tests/shared/x.py` for `shared.x`, through the portion of a namespace package that a whole run makes there, `b/tests/shared.py` being a module that lacks `x`;
/// - it has a possible edge to `c/tests/kit/part.py` and to `c/tests/kit/__init__.py`, and none to `b/tests/kit/__init__.py`, whose package lacks `part`, so that an import there fails;
/// - `shared` and `kit`, which the file's own basedir does not hold, name the external packages `shared` and `kit` as the roots read them, and `conftest` names none;
/// - `src/app.py` has no edge, and names the external package `conftest`.
#[test]
fn a_name_that_several_basedirs_hold_is_possible_through_each_other_one() {
    let files = [
        ("src/app.py", importing(&["conftest"])),
        ("a/tests/conftest.py", importing(&[])),
        (
            "a/tests/test_a.py",
            importing(&["conftest", "shared", "shared.x", "kit.part"]),
        ),
        ("b/tests/conftest.py", importing(&[])),
        ("b/tests/test_b.py", importing(&[])),
        ("b/tests/shared.py", importing(&[])),
        ("c/tests/conftest.py", importing(&[])),
        ("c/tests/test_c.py", importing(&[])),
        ("c/tests/shared/x.py", importing(&[])),
        ("b/tests/kit/__init__.py", importing(&[])),
        ("c/tests/kit/__init__.py", importing(&[])),
        ("c/tests/kit/part.py", importing(&[])),
    ];

    let snapshot = linked(&files, &["src"]);

    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    assert_eq!(
        named(&graph, "a/tests/test_a.py"),
        [
            sure("a/tests/conftest.py", BASEDIR),
            may("b/tests/conftest.py", BASEDIR),
            may("b/tests/shared.py", BASEDIR),
            may("c/tests/conftest.py", BASEDIR),
            may("c/tests/kit/__init__.py", BASEDIR),
            may("c/tests/kit/part.py", BASEDIR),
            may("c/tests/shared/x.py", BASEDIR),
        ]
    );
    assert_eq!(named(&graph, "src/app.py"), []);
    assert_eq!(outside(&graph), ["conftest", "kit", "shared"]);
}
