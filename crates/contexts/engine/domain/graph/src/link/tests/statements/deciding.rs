// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which basedir decides a name's first part and what stands beside it: the file's own, else the nearest conftest's above it; the roots' reading beside it as possible; a missing import where nothing gives the whole name; no name of the standard library; and a test module named by the suffix `_test.py` (2.77, 2.79 and 2.80 of `docs/spec/graph.md`).

use super::super::super::{BASEDIR, IMPORT_STATEMENT, PARENT_PACKAGE};
use super::super::{lacks, linked, may, outside, sure};
use super::basedirs::{importing, named};
use crate::{Graph, Head};

/// A conftest's basedir above a test decides a name that the test's own does not hold, after the test's own and before the roots, as pytest's path holds them; another basedir that holds the name, and an ancestor's where the own one decides, give it as possible.
///
/// Scenario: under the root `src`, given, the folder `tests`, with no `__init__.py`, holds `conftest.py` and `helpers.py`; below it, the folders `tests/unit/sub` and `tests/unit/near`, with no `__init__.py`, each hold a test, `test_s.py` and `test_n.py`, and `near` its own `helpers.py`, `sub` its own `data_s.py`; the folder `tests/integ`, with no `__init__.py`, holds `conftest.py` and `helpers.py`. `test_s.py` holds `import helpers` and `import data_s`; `test_n.py` holds `import helpers`. pytest imports `tests/conftest.py` before either test, with `tests` on Python's path, and each test with its own folder before it.
///
/// Expected behavior:
/// - `tests/unit/sub/test_s.py` has a certain edge by `basedir` to `tests/helpers.py`, through its conftest's basedir, and to `tests/unit/sub/data_s.py`, through its own, and a possible one to `tests/integ/helpers.py` and to `tests/unit/near/helpers.py`, which a whole run may have loaded first;
/// - `tests/unit/near/test_n.py` has a certain edge to `tests/unit/near/helpers.py`, its own basedir's, and a possible one to `tests/helpers.py` and to `tests/integ/helpers.py`;
/// - no external package `helpers` is named.
#[test]
fn a_conftest_s_basedir_above_a_test_decides_after_the_test_s_own() {
    let files = [
        ("src/app.py", importing(&[])),
        ("tests/conftest.py", importing(&[])),
        ("tests/helpers.py", importing(&[])),
        (
            "tests/unit/sub/test_s.py",
            importing(&["helpers", "data_s"]),
        ),
        ("tests/unit/sub/data_s.py", importing(&[])),
        ("tests/unit/near/test_n.py", importing(&["helpers"])),
        ("tests/unit/near/helpers.py", importing(&[])),
        ("tests/integ/conftest.py", importing(&[])),
        ("tests/integ/helpers.py", importing(&[])),
    ];

    let snapshot = linked(&files, &["src"]);

    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    assert_eq!(
        named(&graph, "tests/unit/sub/test_s.py"),
        [
            sure("tests/helpers.py", BASEDIR),
            may("tests/integ/helpers.py", BASEDIR),
            may("tests/unit/near/helpers.py", BASEDIR),
            sure("tests/unit/sub/data_s.py", BASEDIR),
        ]
    );
    assert_eq!(
        named(&graph, "tests/unit/near/test_n.py"),
        [
            may("tests/helpers.py", BASEDIR),
            may("tests/integ/helpers.py", BASEDIR),
            sure("tests/unit/near/helpers.py", BASEDIR),
        ]
    );
    assert_eq!(outside(&graph), [""; 0]);
}

/// Of the conftests' basedirs above a test, the nearest decides a name that the test's own does not hold, as pytest's path holds them nearest first; a farther one that holds the name gives it as possible.
///
/// Scenario: under the top as the one root, given, the top holds the package `app`; the folder `a`, with no `__init__.py`, holds `conftest.py` and `helpers.py`; the folder `a/b`, with no `__init__.py`, holds `conftest.py` and `helpers.py`; the folder `a/b/c`, with no `__init__.py`, holds `test_x.py`, which holds `import helpers`. pytest imports `a/conftest.py`, then `a/b/conftest.py`, then the test, with Python's path `a/b/c`, `a/b`, `a`.
///
/// Expected behavior:
/// - `a/b/c/test_x.py` has a certain edge by `basedir` to `a/b/helpers.py`, through its nearer conftest's basedir, and a possible one to `a/helpers.py`;
/// - no external package `helpers` is named.
#[test]
fn the_nearest_conftest_s_basedir_above_a_test_decides_before_a_farther_one() {
    let files = [
        ("app/__init__.py", importing(&[])),
        ("a/conftest.py", importing(&[])),
        ("a/helpers.py", importing(&[])),
        ("a/b/conftest.py", importing(&[])),
        ("a/b/helpers.py", importing(&[])),
        ("a/b/c/test_x.py", importing(&["helpers"])),
    ];

    let snapshot = linked(&files, &["."]);

    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    assert_eq!(
        named(&graph, "a/b/c/test_x.py"),
        [
            sure("a/b/helpers.py", BASEDIR),
            may("a/helpers.py", BASEDIR),
        ]
    );
    assert_eq!(outside(&graph), [""; 0]);
}

/// Where a basedir decides a first part that the roots give too, the roots' reading stands beside it, possible and by its own mechanism, since a whole run may have loaded the roots' module first; so two files close a possible cycle through it.
///
/// Scenario: under the top as the one root, given, the top holds the package `utils` and the module `y.py`, which holds `import testing.x`; the folder `checks`, with no `__init__.py`, holds `utils.py` and `test_b.py`, which holds `import utils`; the folder `alpha`, with no `__init__.py`, holds `test_c.py`, which holds `import utils`; the folder `testing`, with no `__init__.py`, holds `conftest.py`, `y.py` and `x.py`, which holds `import y`.
///
/// Expected behavior:
/// - `checks/test_b.py` has a certain edge by `basedir` to `checks/utils.py` and a possible one by an import statement to `utils/__init__.py`;
/// - `alpha/test_c.py`, whose basedir holds no `utils`, has a certain edge by an import statement to `utils/__init__.py`, and a possible one by `basedir` to `checks/utils.py`;
/// - `testing/x.py` has a certain edge by `basedir` to `testing/y.py` and a possible one by an import statement to `y.py`, which has a certain one by an import statement to `testing/x.py`: a cycle at import, possible.
#[test]
fn the_roots_reading_stands_beside_a_basedir_that_decides_as_possible() {
    let files = [
        ("utils/__init__.py", importing(&[])),
        ("y.py", importing(&["testing.x"])),
        ("checks/utils.py", importing(&[])),
        ("checks/test_b.py", importing(&["utils"])),
        ("alpha/test_c.py", importing(&["utils"])),
        ("testing/conftest.py", importing(&[])),
        ("testing/x.py", importing(&["y"])),
        ("testing/y.py", importing(&[])),
    ];

    let snapshot = linked(&files, &["."]);

    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    assert_eq!(
        named(&graph, "checks/test_b.py"),
        [
            sure("checks/utils.py", BASEDIR),
            may("utils/__init__.py", IMPORT_STATEMENT),
        ]
    );
    assert_eq!(
        named(&graph, "alpha/test_c.py"),
        [
            may("checks/utils.py", BASEDIR),
            sure("utils/__init__.py", IMPORT_STATEMENT),
        ]
    );
    assert_eq!(
        named(&graph, "testing/x.py"),
        [sure("testing/y.py", BASEDIR), may("y.py", IMPORT_STATEMENT),]
    );
    assert_eq!(
        named(&graph, "y.py"),
        [sure("testing/x.py", IMPORT_STATEMENT)]
    );
}

/// A name whose first part a basedir decides and whose later part gives nothing there writes the missing import that the roots write, as they write it, where no reading gives a file for the whole name; where another basedir gives one, or the roots give the first part nothing, it writes none. The roots' package on the way stands beside, possible.
///
/// Scenario: under the top as the one root, given, the top holds the packages `a` and `kit`; the folder `testing`, with no `__init__.py`, holds `conftest.py`, the module `a.py`, `helpers.py`, the package `kit` with `part.py`, and `c.py`, which holds `import a.nothing`, `import a.more`, `import helpers.nothing` and `import kit.part`; the folder `other/tests`, with no `__init__.py`, holds `conftest.py` and the package `a` with `more.py`.
///
/// Expected behavior:
/// - `testing/c.py` writes the missing import `a.nothing`, which pytest's run of it raises, and none of `a.more`, which a whole run may take from `other/tests`, of `helpers.nothing`, whose first part the roots do not give, or of `kit.part`, which its basedir gives, though the roots' `kit` lacks `part`;
/// - it has a certain edge by `basedir` to `testing/a.py` and to `testing/helpers.py`, on the way, and a possible one to `other/tests/a/more.py` and to `other/tests/a/__init__.py`;
/// - it has a certain edge by `basedir` to `testing/kit/part.py` and to `testing/kit/__init__.py`;
/// - it has a possible edge by a parent package to `a/__init__.py` and to `kit/__init__.py`, on the roots' ways;
/// - no external package is named.
#[test]
fn a_name_that_a_deciding_basedir_does_not_give_whole_is_a_missing_import_where_nothing_gives_it() {
    let files = [
        ("a/__init__.py", importing(&[])),
        ("testing/conftest.py", importing(&[])),
        ("testing/a.py", importing(&[])),
        ("testing/helpers.py", importing(&[])),
        ("kit/__init__.py", importing(&[])),
        ("testing/kit/__init__.py", importing(&[])),
        ("testing/kit/part.py", importing(&[])),
        (
            "testing/c.py",
            importing(&["a.nothing", "a.more", "helpers.nothing", "kit.part"]),
        ),
        ("other/tests/conftest.py", importing(&[])),
        ("other/tests/a/__init__.py", importing(&[])),
        ("other/tests/a/more.py", importing(&[])),
    ];

    let snapshot = linked(&files, &["."]);

    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    assert_eq!(lacks(&graph, "testing/c.py"), ["a.nothing"]);
    assert_eq!(
        named(&graph, "testing/c.py"),
        [
            may("a/__init__.py", PARENT_PACKAGE),
            may("kit/__init__.py", PARENT_PACKAGE),
            may("other/tests/a/__init__.py", BASEDIR),
            may("other/tests/a/more.py", BASEDIR),
            sure("testing/a.py", BASEDIR),
            sure("testing/helpers.py", BASEDIR),
            sure("testing/kit/__init__.py", BASEDIR),
            sure("testing/kit/part.py", BASEDIR),
        ]
    );
    assert_eq!(outside(&graph), [""; 0]);
}

/// No basedir decides a first part of the standard library, which Python has mostly loaded before pytest imports a test: the basedir's module of that name is possible, and the statement names the external package as before.
///
/// Scenario: under the root `src`, given, the folder `tests`, with no `__init__.py`, holds `types.py`, `calendar.py`, the folder `json` with no `__init__.py`, which holds `x.py`, and `test_t.py`, which holds `import types`, `import calendar` and `import json.x`. A run of it takes `types` from the modules Python has loaded, and `calendar` from `tests`, since nothing loaded it before.
///
/// Expected behavior:
/// - `tests/test_t.py` has a possible edge by `basedir` to `tests/types.py` and to `tests/calendar.py`, and none into `tests/json`, a folder;
/// - the external packages `calendar`, `json` and `types` are named.
#[test]
fn a_basedir_decides_no_first_part_of_the_standard_library() {
    let files = [
        ("src/app.py", importing(&[])),
        ("tests/types.py", importing(&[])),
        ("tests/calendar.py", importing(&[])),
        ("tests/json/x.py", importing(&[])),
        (
            "tests/test_t.py",
            importing(&["types", "calendar", "json.x"]),
        ),
    ];

    let snapshot = linked(&files, &["src"]);

    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    assert_eq!(
        named(&graph, "tests/test_t.py"),
        [
            may("tests/calendar.py", BASEDIR),
            may("tests/types.py", BASEDIR),
        ]
    );
    assert_eq!(outside(&graph), ["calendar", "json", "types"]);
}

/// A test module named by the suffix `_test.py` gives its folder as a basedir, as one named by the prefix `test_` does; and a folder with no `__init__.py` that only another basedir holds gives a possible edge where it holds the whole name, the portion of the namespace package that a whole run makes there.
///
/// Scenario: under the root `src`, given, the folder `gamma`, with no `__init__.py`, holds `sub_test.py`, which holds `import helper_g`, and `helper_g.py`, and no other test or conftest; the folder `alpha`, with no `__init__.py`, holds `test_x.py` and the folder `kit` with no `__init__.py`, which holds `part.py`; the folder `beta`, with no `__init__.py`, holds `test_b.py`, which holds `import kit.part`. pytest's run of every test takes `alpha/kit/part.py` for `beta/test_b.py`, and its run of that test alone fails.
///
/// Expected behavior:
/// - `gamma/sub_test.py` has a certain edge by `basedir` to `gamma/helper_g.py`;
/// - `beta/test_b.py` has a possible edge by `basedir` to `alpha/kit/part.py`, and names the external package `kit`, as the roots read it.
#[test]
fn a_test_named_by_the_suffix_gives_a_basedir_and_another_basedir_s_portion_is_possible() {
    let files = [
        ("src/app.py", importing(&[])),
        ("gamma/sub_test.py", importing(&["helper_g"])),
        ("gamma/helper_g.py", importing(&[])),
        ("alpha/test_x.py", importing(&[])),
        ("alpha/kit/part.py", importing(&[])),
        ("beta/test_b.py", importing(&["kit.part"])),
    ];

    let snapshot = linked(&files, &["src"]);

    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    assert_eq!(
        named(&graph, "gamma/sub_test.py"),
        [sure("gamma/helper_g.py", BASEDIR)]
    );
    assert_eq!(
        named(&graph, "beta/test_b.py"),
        [may("alpha/kit/part.py", BASEDIR)]
    );
    assert_eq!(outside(&graph), ["kit"]);
}
