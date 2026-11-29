// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of a file's search order and of a regular package or a module that several projects hold: the own project's, whole and certain, a possible edge to each for a file whose own project holds none, and what the reading keeps of the names that several files bear, each against a statement of `docs/spec/graph.md` (1.10, 1.11, 2.36, 2.39, 2.40, 2.47 to 2.49 and 2.53).

use std::collections::BTreeMap;

use crate::graph::IMPORT_STATEMENT;
use crate::written::{Borne, Given, PARENT_PACKAGE, Way, module_name, read};

use super::namespace::{by_project, certain, given, gives, possible};
use super::owned;
use super::reading::{module, name, sorted};

/// Three projects, each rooted at its own folder: `a` and `b` each hold a
/// regular package `utils`, with the module `x` in the one and `y` in the
/// other, and `c` holds `main.py` alone.
const THREE: [&str; 5] = [
    "a/utils/__init__.py",
    "a/utils/x.py",
    "b/utils/__init__.py",
    "b/utils/y.py",
    "c/main.py",
];

/// The projects of [`THREE`], each with its root.
const PROJECTS: [(&str, &[&str]); 3] = [("a", &["a"]), ("b", &["b"]), ("c", &["c"])];

/// Returns the names of the missing imports that reading `codebase` keeps.
fn missing(read: &crate::written::AsRead) -> Vec<&str> {
    read.missing
        .iter()
        .map(|missing| missing.name.as_str())
        .collect()
}

/// A file tries its own project's roots first, so a module that two projects each hold is, for a file of either, its own project's.
///
/// Scenario: the projects `a` and `b`, each rooted at its own folder, each hold `utils.py` and `main.py`, and each `main.py` holds `import utils`.
///
/// Expected behavior:
/// - `utils`, looked up for `b/main.py`, gives `b/utils.py` alone, though `a` comes first in the codebase's order;
/// - each `main.py` has one certain edge, to its own project's `utils.py`, and no edge goes to the other's.
#[test]
fn a_file_tries_its_own_project_s_roots_first() {
    let files = ["a/main.py", "a/utils.py", "b/main.py", "b/utils.py"];
    let projects: [(&str, &[&str]); 2] = [("a", &["a"]), ("b", &["b"])];
    let imports = [
        ("a/main.py", module("utils")),
        ("b/main.py", module("utils")),
    ];
    let codebase = by_project(&files, &projects, &imports, &[]);

    let own = gives("utils", "b/main.py", &codebase);
    let read = read(&codebase);

    assert_eq!(own, [Given::File("b/utils.py".to_owned())]);
    assert_eq!(
        read.edges,
        sorted(&[
            certain("a/main.py", "a/utils.py", IMPORT_STATEMENT),
            certain("b/main.py", "b/utils.py", IMPORT_STATEMENT),
        ])
    );
}

/// The own project's regular package is taken whole, so a module that only another project's package of that name holds is a missing import.
///
/// Scenario: the projects `a` and `b`, each rooted at its own folder, each hold a regular package `tests`: `a` with `helpers.py` and `test_x.py`, `b` with `only_b.py`. `a/tests/test_x.py` holds `import tests.helpers` and `import tests.only_b`.
///
/// Expected behavior:
/// - `import tests.helpers` gives a certain edge to its own project's `helpers.py`, with its own `__init__.py` on the way;
/// - `import tests.only_b` writes the missing import `tests.only_b` and names its own project's `__init__.py`, the last file on the way;
/// - no edge goes to a file of `b`.
#[test]
fn the_own_project_s_regular_package_is_whole_and_what_only_another_s_holds_is_missing() {
    let (init, test) = ("a/tests/__init__.py", "a/tests/test_x.py");
    let files = [
        init,
        "a/tests/helpers.py",
        test,
        "b/tests/__init__.py",
        "b/tests/only_b.py",
    ];
    let projects: [(&str, &[&str]); 2] = [("a", &["a"]), ("b", &["b"])];
    let imports = [
        (test, module("tests.helpers")),
        (test, module("tests.only_b")),
    ];

    let read = read(&by_project(&files, &projects, &imports, &[]));

    assert_eq!(
        read.edges,
        sorted(&[
            certain(test, init, PARENT_PACKAGE),
            certain(test, "a/tests/helpers.py", IMPORT_STATEMENT),
            certain(test, init, IMPORT_STATEMENT),
        ])
    );
    assert_eq!(missing(&read), ["tests.only_b"]);
    assert!(read.edges.iter().all(|edge| !edge.to.starts_with("b/")));
}

/// A regular package that one other project alone holds is that one, certain, for a file whose own project holds none.
///
/// Scenario: the project `a` holds `main.py` alone, and the project `b` the regular package `utils` with the module `x`; each is rooted at its own folder. `a/main.py` holds `import utils.x`.
///
/// Expected behavior:
/// - the reading holds a certain edge by a parent package to `b/utils/__init__.py` and a certain edge by an import statement to `b/utils/x.py`, and no other.
#[test]
fn a_regular_package_that_one_other_project_holds_is_certain() {
    let files = ["a/main.py", "b/utils/__init__.py", "b/utils/x.py"];
    let projects: [(&str, &[&str]); 2] = [("a", &["a"]), ("b", &["b"])];
    let imports = [("a/main.py", module("utils.x"))];

    let read = read(&by_project(&files, &projects, &imports, &[]));

    assert_eq!(
        read.edges,
        sorted(&[
            certain("a/main.py", "b/utils/__init__.py", PARENT_PACKAGE),
            certain("a/main.py", "b/utils/x.py", IMPORT_STATEMENT),
        ])
    );
}

/// A regular package that two other projects hold is read once in each, and every edge so read is possible.
///
/// Scenario: on the three projects, `c/main.py`, whose own project holds no `utils`, holds `import utils.x`, which the package of `a` alone holds, and `from utils import y`, which the package of `b` alone holds.
///
/// Expected behavior:
/// - `utils`, looked up for `c/main.py`, gives one reading for each project, in the codebase's order;
/// - `import utils.x` gives, in `a`, the edge to `x.py` with the `__init__.py` on the way, and in `b`, where the name is held no further, the edge to its `__init__.py`, the last file on the way; `from utils import y` gives, in `a`, the edge to its `__init__.py`, and in `b` the edge to `y.py` with the `__init__.py` on the way; each of the six is possible, and there is no other edge;
/// - no missing import is written, since each name is held in one of the two.
#[test]
fn a_regular_package_of_two_other_projects_is_read_in_each_as_possible() {
    let main = "c/main.py";
    let (first, second) = ("a/utils/__init__.py", "b/utils/__init__.py");
    let imports = [(main, module("utils.x")), (main, name("utils", "y"))];
    let codebase = by_project(&THREE, &PROJECTS, &imports, &[]);

    let each = gives("utils", main, &codebase);
    let read = read(&codebase);

    assert_eq!(
        each,
        [
            Given::File(first.to_owned()),
            Given::File(second.to_owned())
        ]
    );
    assert_eq!(
        read.edges,
        sorted(&[
            possible(main, "a/utils/x.py", IMPORT_STATEMENT),
            possible(main, first, PARENT_PACKAGE),
            possible(main, second, IMPORT_STATEMENT),
            possible(main, first, IMPORT_STATEMENT),
            possible(main, "b/utils/y.py", IMPORT_STATEMENT),
            possible(main, second, PARENT_PACKAGE),
        ])
    );
    assert_eq!(missing(&read), Vec::<&str>::new());
}

/// A statement that is read once in each of several projects writes a missing import only where each reading writes one.
///
/// Scenario: on the three projects, `c/main.py` holds `import utils.z`, a module that neither package `utils` holds.
///
/// Expected behavior:
/// - the missing import `utils.z` is kept once;
/// - the statement names the `__init__.py` of each of the two packages, the last file on the way in each, as possible.
#[test]
fn a_missing_import_is_written_only_where_each_reading_writes_one() {
    let main = "c/main.py";
    let imports = [(main, module("utils.z"))];

    let read = read(&by_project(&THREE, &PROJECTS, &imports, &[]));

    assert_eq!(missing(&read), ["utils.z"]);
    assert_eq!(
        read.edges,
        sorted(&[
            possible(main, "a/utils/__init__.py", IMPORT_STATEMENT),
            possible(main, "b/utils/__init__.py", IMPORT_STATEMENT),
        ])
    );
}

/// Where roots are given, the order given is every file's search order, and what Python takes first on that path is certain, of a regular module as of a namespace package's `__init__.py`.
///
/// Scenario: under the given roots `r1` and `r2`, each root holds the package `pkg`, whose `__init__.py` binds `__path__`, and the module `utils.py`; `r1` holds `pkg/a.py` and `r2` holds `pkg/b.py` and `main.py`, which holds `import pkg.b` and `import utils`.
///
/// Expected behavior:
/// - `main.py` has a certain edge by a parent package to the `__init__.py` of `r1`, the first in the order given, and none to the one of `r2`; a certain edge to `r2/pkg/b.py`, in the other portion; and a certain edge to `r1/utils.py`, though `main.py` stands under `r2`;
/// - the `__init__.py` of `r2` bears no name, and the reading keeps no name that several files bear.
#[test]
fn given_roots_are_one_search_order_and_the_first_on_it_is_certain() {
    let main = "r2/main.py";
    let files = [
        "r1/pkg/__init__.py",
        "r1/pkg/a.py",
        "r1/utils.py",
        "r2/pkg/__init__.py",
        "r2/pkg/b.py",
        "r2/utils.py",
        main,
    ];
    let binds = [
        ("r1/pkg/__init__.py", "__path__"),
        ("r2/pkg/__init__.py", "__path__"),
    ];
    let imports = [(main, module("pkg.b")), (main, module("utils"))];
    let codebase = given(&files, &["r1", "r2"], &imports, &binds);

    let read = read(&codebase);

    assert_eq!(
        read.edges,
        sorted(&[
            certain(main, "r1/pkg/__init__.py", PARENT_PACKAGE),
            certain(main, "r2/pkg/b.py", IMPORT_STATEMENT),
            certain(main, "r1/utils.py", IMPORT_STATEMENT),
        ])
    );
    assert_eq!(module_name("r2/pkg/__init__.py", &codebase), None);
    assert_eq!(read.borne, BTreeMap::new());
}

/// A file's own project is the deepest that it stands under, and a project that encloses it is another project.
///
/// Scenario: the projects `a`, `b` and `b/inner`, each rooted at its `src`: `a` and `b` each hold `utils.py`, `b` holds `x.py`, and `b/inner` holds `main.py`. Both `x.py` and `main.py` hold `import utils`.
///
/// Expected behavior:
/// - `b/src/x.py` has a certain edge to its own project's `utils.py`;
/// - `b/inner/src/main.py`, whose own project holds none, has a possible edge to each of the two, the enclosing project's among them.
#[test]
fn an_enclosing_project_is_another_project() {
    let (main, x) = ("b/inner/src/main.py", "b/src/x.py");
    let files = ["a/src/utils.py", "b/src/utils.py", x, main];
    let projects: [(&str, &[&str]); 3] = [
        ("a", &["a/src"]),
        ("b", &["b/src"]),
        ("b/inner", &["b/inner/src"]),
    ];
    let imports = [(x, module("utils")), (main, module("utils"))];

    let read = read(&by_project(&files, &projects, &imports, &[]));

    assert_eq!(
        read.edges,
        sorted(&[
            certain(x, "b/src/utils.py", IMPORT_STATEMENT),
            possible(main, "a/src/utils.py", IMPORT_STATEMENT),
            possible(main, "b/src/utils.py", IMPORT_STATEMENT),
        ])
    );
}

/// What a name is, is what the importing file's own project holds of it: a namespace package over another project's regular package, and a regular package that closes the name before another project's namespace package.
///
/// Scenario: the projects `a` and `b`, each rooted at its own folder, each hold the package `pkg`: the `__init__.py` of `a` binds `__path__`, with the module `m`, and the one of `b` binds none, with the module `n`. `a/pkg/own.py` holds `import pkg.n`, and `b/pkg/own.py` holds `import pkg.m`.
///
/// Expected behavior:
/// - for the file of `a`, `pkg` is a namespace package: a certain edge to `b/pkg/n.py`, and a possible edge by a parent package to each of the two `__init__.py`;
/// - for the file of `b`, `pkg` is its own regular package: `pkg.m` is a missing import, which names its own `__init__.py`, and no edge goes to a file of `a`.
#[test]
fn what_the_own_project_holds_decides_what_a_name_is_over_another_project_s() {
    let (extends, regular) = ("a/pkg/__init__.py", "b/pkg/__init__.py");
    let (over, closed) = ("a/pkg/own.py", "b/pkg/own.py");
    let files = [extends, "a/pkg/m.py", over, regular, "b/pkg/n.py", closed];
    let projects: [(&str, &[&str]); 2] = [("a", &["a"]), ("b", &["b"])];
    let imports = [(over, module("pkg.n")), (closed, module("pkg.m"))];

    let read = read(&by_project(
        &files,
        &projects,
        &imports,
        &[(extends, "__path__")],
    ));

    assert_eq!(
        read.edges,
        sorted(&[
            certain(over, "b/pkg/n.py", IMPORT_STATEMENT),
            possible(over, extends, PARENT_PACKAGE),
            possible(over, regular, PARENT_PACKAGE),
            certain(closed, regular, IMPORT_STATEMENT),
        ])
    );
    assert_eq!(missing(&read), ["pkg.m"]);
}

/// Where the importing file's own project holds none of a name, the first of the other projects, in the codebase's order, decides what the name is.
///
/// Scenario: the projects `a`, `b` and `c`, each rooted at its own folder: `a` and `b` each hold the package `pkg`, `b` with the module `n`, and `c/main.py` holds `import pkg.n`. The codebase is read twice: where the `__init__.py` of `a`, the first, binds `__path__`, and where the one of `b` does.
///
/// Expected behavior:
/// - where the first extends its path, `pkg` is a namespace package: a certain edge to `b/pkg/n.py`, and a possible edge by a parent package to each `__init__.py`;
/// - where the first is a regular package, the name is read once in each project, each closed in its own folder: a possible edge to the `__init__.py` of `a`, where the name is held no further, a possible edge to `b/pkg/n.py`, and a possible edge by a parent package to the `__init__.py` of `b`;
/// - neither reading writes a missing import.
#[test]
fn the_first_of_the_others_decides_what_a_name_is_where_the_own_project_holds_none() {
    let (first, second, main) = ("a/pkg/__init__.py", "b/pkg/__init__.py", "c/main.py");
    let files = [first, second, "b/pkg/n.py", main];
    let imports = [(main, module("pkg.n"))];
    let reading = |extends: &str| {
        read(&by_project(
            &files,
            &PROJECTS,
            &imports,
            &[(extends, "__path__")],
        ))
    };

    let (namespace, regular) = (reading(first), reading(second));

    assert_eq!(
        namespace.edges,
        sorted(&[
            certain(main, "b/pkg/n.py", IMPORT_STATEMENT),
            possible(main, first, PARENT_PACKAGE),
            possible(main, second, PARENT_PACKAGE),
        ])
    );
    assert_eq!(
        regular.edges,
        sorted(&[
            possible(main, first, IMPORT_STATEMENT),
            possible(main, "b/pkg/n.py", IMPORT_STATEMENT),
            possible(main, second, PARENT_PACKAGE),
        ])
    );
    assert_eq!(
        (missing(&namespace), missing(&regular)),
        (Vec::new(), Vec::new())
    );
}

/// Two files of two projects bear one module name, each from its own project, and a file that an earlier root of its own project hides bears none.
///
/// Scenario: the project `a` states two roots, `a/one` and `a/two`, each with `utils.py`, and the project `b`, rooted at its own folder, holds `utils.py` too.
///
/// Expected behavior:
/// - `a/one/utils.py` and `b/utils.py` each have the module name `utils`;
/// - `a/two/utils.py`, which the first root of its own project hides, has none.
#[test]
fn two_files_of_two_projects_bear_one_module_name_and_a_hidden_file_bears_none() {
    let files = ["a/one/utils.py", "a/two/utils.py", "b/utils.py"];
    let projects: [(&str, &[&str]); 2] = [("a", &["a/one", "a/two"]), ("b", &["b"])];
    let codebase = by_project(&files, &projects, &[], &[]);

    let names = files.map(|file| module_name(file, &codebase));

    assert_eq!(
        names,
        [Some("utils".to_owned()), None, Some("utils".to_owned())]
    );
}

/// The reading keeps each name that several files bear, with its files in the order of their paths and with which way it is.
///
/// Scenario: the projects `billing` and `core`, each rooted at its `src`, each hold the package `acme`, whose `__init__.py` binds `__path__`, and the module `utils.py`; `core` holds `acme/ledger.py` too. The codebase is read by project, and then with the two `src` folders as given roots.
///
/// Expected behavior:
/// - by project, two names are kept: `acme`, the two `__init__.py` of a namespace package, and `utils`, a module of several projects, each with its two files in the order of their paths; `acme.ledger`, which one file bears, is not kept;
/// - under the given roots, where the first of each is taken alone, no name is kept.
#[test]
fn the_reading_keeps_each_name_that_several_files_bear_with_its_way() {
    let inits = ["billing/src/acme/__init__.py", "core/src/acme/__init__.py"];
    let modules = ["billing/src/utils.py", "core/src/utils.py"];
    let files = [
        inits[0],
        inits[1],
        modules[0],
        modules[1],
        "core/src/acme/ledger.py",
    ];
    let projects: [(&str, &[&str]); 2] = [("billing", &["billing/src"]), ("core", &["core/src"])];
    let binds = inits.map(|init| (init, "__path__"));

    let by_project = read(&by_project(&files, &projects, &[], &binds));
    let given = read(&given(&files, &["billing/src", "core/src"], &[], &binds));

    let kept = |way: Way, files: [&str; 2]| Borne {
        way,
        files: owned(&files),
    };
    assert_eq!(
        by_project.borne,
        BTreeMap::from([
            ("acme".to_owned(), kept(Way::NamespacePackage, inits)),
            ("utils".to_owned(), kept(Way::SeveralProjects, modules)),
        ])
    );
    assert_eq!(given.borne, BTreeMap::new());
}

/// A root that a file's own project gives is its own project's for that file, though an earlier project gives the same folder too.
///
/// Scenario: the project `a` states the root `lib`; the project `b` states `lib` too, and then its own folder; and the project `c` is rooted at its own folder. `lib` and `c` each hold `utils.py`, and `b/main.py` holds `import utils`.
///
/// Expected behavior:
/// - the one edge of the reading goes from `b/main.py` to `lib/utils.py`, certain: the module under the root that its own project gives is its own project's, and no edge goes to the one of `c`.
#[test]
fn a_root_that_an_earlier_project_gives_too_is_the_own_project_s_for_its_files() {
    let files = ["lib/utils.py", "c/utils.py", "b/main.py"];
    let projects: [(&str, &[&str]); 3] = [("a", &["lib"]), ("b", &["lib", "b"]), ("c", &["c"])];
    let imports = [("b/main.py", module("utils"))];

    let read = read(&by_project(&files, &projects, &imports, &[]));

    assert_eq!(
        read.edges,
        [certain("b/main.py", "lib/utils.py", IMPORT_STATEMENT)]
    );
}

/// A module that an earlier root of its own project hides gives a file of a third project no reading of its own.
///
/// Scenario: the project `a` states two roots, `a/one` and `a/two`, each with `utils.py`; the project `b`, rooted at its own folder, holds `utils.py` too; and `c/main.py`, of a third project, holds `import utils`.
///
/// Expected behavior:
/// - `c/main.py` has a possible edge to `a/one/utils.py`, the one that the project `a` itself takes, and a possible edge to `b/utils.py`, and none to `a/two/utils.py`.
#[test]
fn a_module_that_its_own_project_hides_gives_a_third_project_no_reading() {
    let files = [
        "a/one/utils.py",
        "a/two/utils.py",
        "b/utils.py",
        "c/main.py",
    ];
    let projects: [(&str, &[&str]); 3] = [("a", &["a/one", "a/two"]), ("b", &["b"]), ("c", &["c"])];
    let imports = [("c/main.py", module("utils"))];

    let read = read(&by_project(&files, &projects, &imports, &[]));

    assert_eq!(
        read.edges,
        sorted(&[
            possible("c/main.py", "a/one/utils.py", IMPORT_STATEMENT),
            possible("c/main.py", "b/utils.py", IMPORT_STATEMENT),
        ])
    );
}
