// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the edges that a namespace package gives: to each of the several `__init__.py` that bear its name, to its modules, between its own `__init__.py` files, and into the external package of a part that it lacks, each against a statement of `docs/spec/graph.md` (2.21 to 2.26, 2.39, 2.41, 2.42, 2.45 and 2.52).

use crate::graph::{IMPORT_STATEMENT, Loads};
use crate::written::{External, Given, Import, Imported, Origin, PARENT_PACKAGE, read};

use super::super::owned;
use super::super::reading::{module, name, relative, sorted};
use super::{by_project, certain, given, gives, possible};

/// The two distributions of one namespace package `acme`, each with an
/// `__init__.py` under its own `src`.
const ACME: [&str; 4] = [
    "billing/src/acme/__init__.py",
    "billing/src/acme/invoice.py",
    "core/src/acme/__init__.py",
    "core/src/acme/ledger.py",
];

/// The two projects of [`ACME`], each with its root.
const DISTRIBUTIONS: [(&str, &[&str]); 2] =
    [("billing", &["billing/src"]), ("core", &["core/src"])];

/// Both `__init__.py` files of [`ACME`], as files that bind `__path__`.
const EXTEND: [(&str, &str); 2] = [
    ("billing/src/acme/__init__.py", "__path__"),
    ("core/src/acme/__init__.py", "__path__"),
];

/// Each `__init__.py` that bears a namespace package's name gets the edge as possible, the importing file's own project's first, and a module of the package stays certain.
///
/// Scenario: two projects, `billing` and `core`, each state their `src` as their root and hold the package `acme` there, each with an `__init__.py` that binds `__path__`; `core` holds `acme/ledger.py` and `billing` holds `acme/invoice.py`, which holds `import acme.ledger`, `import acme` and `from acme import ledger`.
///
/// Expected behavior:
/// - `acme`, looked up for `invoice.py`, gives both `__init__.py` files, its own project's first;
/// - `invoice.py` has a possible edge by a parent package and a possible edge by an import statement to each of the two `__init__.py`, and one certain edge by an import statement to `core/src/acme/ledger.py`, and no other edge.
#[test]
fn each_init_of_a_namespace_package_gets_the_edge_as_possible_and_its_module_stays_certain() {
    let invoice = "billing/src/acme/invoice.py";
    let (own, other) = ("billing/src/acme/__init__.py", "core/src/acme/__init__.py");
    let imports = [
        module("acme.ledger"),
        module("acme"),
        name("acme", "ledger"),
    ]
    .map(|import| (invoice, import));
    let codebase = by_project(&ACME, &DISTRIBUTIONS, &imports, &EXTEND);

    let given = gives("acme", invoice, &codebase);
    let read = read(&codebase);

    assert_eq!(given, [Given::Several(owned(&[own, other]))]);
    assert_eq!(
        read.edges,
        sorted(&[
            possible(invoice, own, PARENT_PACKAGE),
            possible(invoice, other, PARENT_PACKAGE),
            possible(invoice, own, IMPORT_STATEMENT),
            possible(invoice, other, IMPORT_STATEMENT),
            certain(invoice, "core/src/acme/ledger.py", IMPORT_STATEMENT),
        ])
    );
}

/// A namespace package that one `__init__.py` alone bears gives that file as certain, whichever project holds it.
///
/// Scenario: the project `core` holds `acme/__init__.py`, which binds `__path__`, and `acme/ledger.py` under its `src`; the project `billing` holds `acme/invoice.py` under its `src`, in a folder with no `__init__.py`. `invoice.py` holds `import acme.ledger`, and `ledger.py` holds `import acme.invoice`.
///
/// Expected behavior:
/// - `invoice.py` has a certain edge by a parent package to the one `__init__.py` and a certain edge by an import statement to `ledger.py`;
/// - `ledger.py` has the same two to the `__init__.py` and to `invoice.py`, which stands in the other project's portion.
#[test]
fn a_namespace_package_with_one_init_gives_it_as_certain() {
    let (init, ledger, invoice) = (
        "core/src/acme/__init__.py",
        "core/src/acme/ledger.py",
        "billing/src/acme/invoice.py",
    );
    let imports = [
        (invoice, module("acme.ledger")),
        (ledger, module("acme.invoice")),
    ];
    let codebase = by_project(
        &[init, ledger, invoice],
        &DISTRIBUTIONS,
        &imports,
        &[(init, "__path__")],
    );

    let read = read(&codebase);

    assert_eq!(
        read.edges,
        sorted(&[
            certain(invoice, init, PARENT_PACKAGE),
            certain(invoice, ledger, IMPORT_STATEMENT),
            certain(ledger, init, PARENT_PACKAGE),
            certain(ledger, invoice, IMPORT_STATEMENT),
        ])
    );
}

/// A module that two portions of one namespace package hold is the importing file's own project's, and each is possible for a file whose own project holds none.
///
/// Scenario: three projects `a`, `b` and `c`, each rooted at its `src`, hold the folder `ns` with no `__init__.py`: `a` with `m.py` and `x.py`, `b` with `m.py` and `y.py`, and `c` with `z.py`. Each of `x.py`, `y.py` and `z.py` holds `import ns.m`.
///
/// Expected behavior:
/// - `x.py` has one certain edge, to its own project's `m.py`, and `y.py` one certain edge, to its own;
/// - `z.py` has a possible edge to each of the two.
#[test]
fn a_module_that_two_portions_hold_is_the_own_project_s_and_each_is_possible_for_a_third() {
    let files = [
        "a/src/ns/m.py",
        "a/src/ns/x.py",
        "b/src/ns/m.py",
        "b/src/ns/y.py",
        "c/src/ns/z.py",
    ];
    let projects: [(&str, &[&str]); 3] = [("a", &["a/src"]), ("b", &["b/src"]), ("c", &["c/src"])];
    let imports =
        ["a/src/ns/x.py", "b/src/ns/y.py", "c/src/ns/z.py"].map(|file| (file, module("ns.m")));

    let read = read(&by_project(&files, &projects, &imports, &[]));

    assert_eq!(
        read.edges,
        sorted(&[
            certain("a/src/ns/x.py", "a/src/ns/m.py", IMPORT_STATEMENT),
            certain("b/src/ns/y.py", "b/src/ns/m.py", IMPORT_STATEMENT),
            possible("c/src/ns/z.py", "a/src/ns/m.py", IMPORT_STATEMENT),
            possible("c/src/ns/z.py", "b/src/ns/m.py", IMPORT_STATEMENT),
        ])
    );
}

/// No edge goes from an `__init__.py` of a namespace package to another `__init__.py` of the same package.
///
/// Scenario: on the two distributions of `acme`, the `__init__.py` of `core` holds `import acme.invoice`, whose module stands in the portion of `billing`, and `import acme`.
///
/// Expected behavior:
/// - the one edge of the reading goes from that `__init__.py` to `billing/src/acme/invoice.py`, certain, by an import statement: none goes to the other `__init__.py`, by a parent package or by an import statement, and none to itself.
#[test]
fn no_edge_goes_from_an_init_of_a_namespace_package_to_another_init_of_its_package() {
    let init = "core/src/acme/__init__.py";
    let imports = [(init, module("acme.invoice")), (init, module("acme"))];

    let read = read(&by_project(&ACME, &DISTRIBUTIONS, &imports, &EXTEND));

    assert_eq!(
        read.edges,
        [certain(
            init,
            "billing/src/acme/invoice.py",
            IMPORT_STATEMENT
        )]
    );
}

/// The edge of `from pkg import c` to the module `pkg.c` is possible where any of the several `__init__.py` of `pkg` may make the name `c`, and certain where none may.
///
/// Scenario: the projects `p` and `q` each hold the package `pkg` under their `src`, each `__init__.py` binding `__path__`, and the one of `p` binding `c` too; `q` holds the modules `pkg/c.py` and `pkg/d.py`. In a third project, `app/main.py` holds `from pkg import c` and `from pkg import d`.
///
/// Expected behavior:
/// - the edge to `q/src/pkg/c.py` is possible, since the `__init__.py` of `p` may make `c`;
/// - the edge to `q/src/pkg/d.py` is certain, since neither `__init__.py` makes `d`;
/// - each `__init__.py` has its possible edge by a parent package, and there is no other edge.
#[test]
fn a_name_imported_from_a_namespace_package_is_possible_where_any_init_may_make_it() {
    let (first, second, main) = (
        "p/src/pkg/__init__.py",
        "q/src/pkg/__init__.py",
        "app/main.py",
    );
    let files = [first, second, "q/src/pkg/c.py", "q/src/pkg/d.py", main];
    let projects: [(&str, &[&str]); 3] = [("app", &["app"]), ("p", &["p/src"]), ("q", &["q/src"])];
    let binds = [(first, "__path__"), (first, "c"), (second, "__path__")];
    let imports = [(main, name("pkg", "c")), (main, name("pkg", "d"))];

    let read = read(&by_project(&files, &projects, &imports, &binds));

    assert_eq!(
        read.edges,
        sorted(&[
            possible(main, "q/src/pkg/c.py", IMPORT_STATEMENT),
            certain(main, "q/src/pkg/d.py", IMPORT_STATEMENT),
            possible(main, first, PARENT_PACKAGE),
            possible(main, second, PARENT_PACKAGE),
        ])
    );
}

/// A name that `from` imports from a namespace package and that no module bears names the package's `__init__.py` files where one of them may make it, and an external package where none may.
///
/// Scenario: the projects `p` and `q` each hold the package `pkg` under their `src`, each `__init__.py` binding `__path__`, and the one of `p` binding `made` too. In a third project, `app/main.py` holds `from pkg import made` and `from pkg import absent`.
///
/// Expected behavior:
/// - `from pkg import made` gives a possible edge by an import statement to each `__init__.py`;
/// - `from pkg import absent` names the external package `pkg.absent`, with a possible edge by a parent package to each `__init__.py`, loaded on the way;
/// - no missing import is written.
#[test]
fn a_name_that_no_init_of_a_namespace_package_makes_names_an_external_package() {
    let (first, second, main) = (
        "p/src/pkg/__init__.py",
        "q/src/pkg/__init__.py",
        "app/main.py",
    );
    let projects: [(&str, &[&str]); 3] = [("app", &["app"]), ("p", &["p/src"]), ("q", &["q/src"])];
    let binds = [(first, "__path__"), (first, "made"), (second, "__path__")];
    let imports = [(main, name("pkg", "made")), (main, name("pkg", "absent"))];

    let read = read(&by_project(
        &[first, second, main],
        &projects,
        &imports,
        &binds,
    ));

    assert_eq!(
        read.edges,
        sorted(&[
            possible(main, first, IMPORT_STATEMENT),
            possible(main, second, IMPORT_STATEMENT),
            possible(main, first, PARENT_PACKAGE),
            possible(main, second, PARENT_PACKAGE),
        ])
    );
    assert_eq!(
        read.external.into_iter().collect::<Vec<_>>(),
        [External {
            file: main.to_owned(),
            package: "pkg.absent".to_owned(),
            loads: Loads::AtImport,
        }]
    );
    assert_eq!(read.missing.len(), 0);
}

/// A part that a namespace package lacks names an external package by the dotted name down to that part, and a part that a regular package lacks is a missing import.
///
/// Scenario: under the top, `zope` is a folder with no `__init__.py` that holds the regular package `zope/interface`. `main.py` holds `import zope.event.tests`, `from zope import event`, `from zope.event import notify`, `from zope.event import *`, `import zope`, and `import zope.interface.gone`.
///
/// Expected behavior:
/// - the four statements that name `zope.event` or something under it give one edge into the one external package `zope.event`, named down to the first part that the codebase lacks, later parts dropped;
/// - `import zope`, a package with no file, gives nothing;
/// - `import zope.interface.gone` writes the one missing import, `zope.interface.gone`, and names the regular package's `__init__.py`, the one edge between files.
#[test]
fn a_part_that_a_namespace_package_lacks_names_an_external_package_by_its_dotted_name() {
    let init = "zope/interface/__init__.py";
    let star = Import {
        imported: Imported::Star {
            origin: Origin::Absolute {
                module: "zope.event".to_owned(),
            },
        },
        ..module("zope")
    };
    let imports = [
        module("zope.event.tests"),
        name("zope", "event"),
        name("zope.event", "notify"),
        star,
        module("zope"),
        module("zope.interface.gone"),
    ]
    .map(|import| ("main.py", import));

    let read = read(&given(&[init, "main.py"], &["."], &imports, &[]));

    assert_eq!(
        read.packages().into_iter().collect::<Vec<_>>(),
        ["zope.event"]
    );
    assert_eq!(read.external.len(), 1);
    let missing: Vec<&str> = read
        .missing
        .iter()
        .map(|missing| missing.name.as_str())
        .collect();
    assert_eq!(missing, ["zope.interface.gone"]);
    assert_eq!(read.edges, [certain("main.py", init, IMPORT_STATEMENT)]);
}

/// A statement with a level under a namespace package names a module of another portion, and names from the top the external package of a part that the package lacks.
///
/// Scenario: under the given roots `r1` and `r2`, the folder `ns` has no `__init__.py`: `r1/ns/a.py` and `r2/ns/b.py`. `a.py` holds `from . import b`, `from . import ext` and `from .sub import x`.
///
/// Expected behavior:
/// - `from . import b` gives a certain edge to `r2/ns/b.py`, in the other portion;
/// - the other two name the external packages `ns.ext` and `ns.sub`, by their names from the top and not by their dots;
/// - no missing import is written.
#[test]
fn a_relative_name_under_a_namespace_package_is_named_from_the_top() {
    let (a, b) = ("r1/ns/a.py", "r2/ns/b.py");
    let imports = [
        relative(1, "", "b"),
        relative(1, "", "ext"),
        relative(1, "sub", "x"),
    ]
    .map(|import| (a, import));

    let read = read(&given(&[a, b], &["r1", "r2"], &imports, &[]));

    assert_eq!(read.edges, [certain(a, b, IMPORT_STATEMENT)]);
    assert_eq!(
        read.packages().into_iter().collect::<Vec<_>>(),
        ["ns.ext", "ns.sub"]
    );
    assert_eq!(read.missing.len(), 0);
}
