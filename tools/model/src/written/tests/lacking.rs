// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of a part that a package lacks: an external package's where every package above the part is a namespace package, and a missing import's under a regular package, whatever folder with no `__init__.py` it is looked up in, each against a statement of `docs/spec/graph.md` (2.21, 2.26, 2.27, 2.49 and 2.51). Beside each stands what `CPython` 3.15.2 answered, isolated, on a tree of the same files.

use crate::graph::{IMPORT_STATEMENT, Loads};
use crate::written::{External, Missing, PARENT_PACKAGE, read};

use super::namespace::{by_project, certain, possible};
use super::reading::{module, name, relative, sorted};

/// The one project of a codebase whose top is its only root.
const TOP_ALONE: [(&str, &[&str]); 1] = [(".", &["."])];

/// Returns the missing import `name` of `file`, standing at import.
fn missing(file: &str, name: &str) -> Missing {
    Missing {
        file: file.to_owned(),
        name: name.to_owned(),
        loads: Loads::AtImport,
    }
}

/// Returns the edge from `file` into the external package `package`, at
/// import.
fn external(file: &str, package: &str) -> External {
    External {
        file: file.to_owned(),
        package: package.to_owned(),
        loads: Loads::AtImport,
    }
}

/// A module that a folder with no `__init__.py` lacks inside a regular package is a missing import, by a name from the top and by a name with a level, and never an external package.
///
/// Scenario: the regular package `shop` holds the folder `parts`, with no `__init__.py`, and in it `bolt.py` and `rel.py`. `app.py` holds `import shop.parts.nut` and `from shop.parts import nut`, and `rel.py` holds `from . import nut` and `from .nut import SIZE`; no file `nut.py` stands there. Python fails on each of the four, with `shop` loaded and `shop.parts` as a package with no file, also where a second root holds `shop/parts/nut.py`: the path of `shop.parts` is made from that of `shop`, one folder.
///
/// Expected behavior:
/// - the reading keeps no edge into an external package;
/// - `app.py` writes the missing import `shop.parts.nut`, once for its two statements, and `rel.py` writes `shop.parts.nut` and `shop.parts.nut.SIZE`;
/// - each of the two files names `shop/__init__.py`, the last file on the way, for certain, and no other edge is read.
#[test]
fn a_module_that_a_folder_inside_a_regular_package_lacks_is_a_missing_import() {
    let (init, rel) = ("shop/__init__.py", "shop/parts/rel.py");
    let files = ["app.py", init, "shop/parts/bolt.py", rel];
    let imports = [
        ("app.py", module("shop.parts.nut")),
        ("app.py", name("shop.parts", "nut")),
        (rel, relative(1, "", "nut")),
        (rel, relative(1, "nut", "SIZE")),
    ];

    let read = read(&by_project(&files, &TOP_ALONE, &imports, &[]));

    assert_eq!(read.external.into_iter().collect::<Vec<_>>(), []);
    assert_eq!(
        read.missing.into_iter().collect::<Vec<_>>(),
        [
            missing("app.py", "shop.parts.nut"),
            missing(rel, "shop.parts.nut"),
            missing(rel, "shop.parts.nut.SIZE"),
        ]
    );
    assert_eq!(
        read.edges,
        sorted(&[
            certain("app.py", init, IMPORT_STATEMENT),
            certain(rel, init, IMPORT_STATEMENT),
        ])
    );
}

/// A package that extends its path inside a regular package has its portions in that package's one folder, so a module that it lacks is a missing import, and a name imported from it names its file.
///
/// Scenario: the regular package `shop` holds the package `kits`, whose `__init__.py` binds `__path__`, with `small.py`. `app.py` holds `import shop.kits.large` and `from shop.kits import large`. Python raises on both, with `shop/kits/__init__.py` loaded, also where a second root holds `shop/kits/large.py`.
///
/// Expected behavior:
/// - the reading keeps no edge into an external package, and the one missing import `shop.kits.large`;
/// - `app.py` names `shop/kits/__init__.py` for certain, by both statements, with `shop/__init__.py` on the way.
#[test]
fn a_module_that_an_extending_package_inside_a_regular_package_lacks_is_a_missing_import() {
    let (shop, kits) = ("shop/__init__.py", "shop/kits/__init__.py");
    let files = ["app.py", shop, kits, "shop/kits/small.py"];
    let imports = [
        ("app.py", module("shop.kits.large")),
        ("app.py", name("shop.kits", "large")),
    ];

    let read = read(&by_project(
        &files,
        &TOP_ALONE,
        &imports,
        &[(kits, "__path__")],
    ));

    assert_eq!(read.external.into_iter().collect::<Vec<_>>(), []);
    assert_eq!(
        read.missing.into_iter().collect::<Vec<_>>(),
        [missing("app.py", "shop.kits.large")]
    );
    assert_eq!(
        read.edges,
        sorted(&[
            certain("app.py", shop, PARENT_PACKAGE),
            certain("app.py", kits, IMPORT_STATEMENT),
        ])
    );
}

/// A part that is lacking where every package above it is a namespace package is an external package's, and one that a regular package lacks inside such packages is a missing import.
///
/// Scenario: the folders `depot` and `depot/parts` hold no `__init__.py`, `depot/parts` holds `bolt.py`, and `depot/shop` is a regular package with `bolt.py`. `app.py` holds `import depot.parts.washer`, `from depot.parts import nut` and `import depot.shop.nut`. On a path whose second root holds `depot/parts/nut.py` and `depot/shop/nut.py`, Python loads the first from that root and fails on the second: a portion outside the codebase holds a part of `depot.parts`, and none can hold a part of `depot.shop`.
///
/// Expected behavior:
/// - `app.py` has an edge into the external packages `depot.parts.washer` and `depot.parts.nut`, each named down to the part that the codebase lacks;
/// - `import depot.shop.nut` writes the one missing import, `depot.shop.nut`, and names `depot/shop/__init__.py`, the one edge of the reading.
#[test]
fn a_part_is_an_external_package_s_only_where_each_package_above_it_is_a_namespace_package() {
    let shop = "depot/shop/__init__.py";
    let files = ["app.py", "depot/parts/bolt.py", shop, "depot/shop/bolt.py"];
    let imports = [
        ("app.py", module("depot.parts.washer")),
        ("app.py", name("depot.parts", "nut")),
        ("app.py", module("depot.shop.nut")),
    ];

    let read = read(&by_project(&files, &TOP_ALONE, &imports, &[]));

    assert_eq!(
        read.external.into_iter().collect::<Vec<_>>(),
        [
            external("app.py", "depot.parts.nut"),
            external("app.py", "depot.parts.washer"),
        ]
    );
    assert_eq!(
        read.missing.into_iter().collect::<Vec<_>>(),
        [missing("app.py", "depot.shop.nut")]
    );
    assert_eq!(read.edges, [certain("app.py", shop, IMPORT_STATEMENT)]);
}

/// A statement that is read once in each of several projects names no external package: each reading takes a regular package, so a part that one of them lacks further on is that reading's missing import.
///
/// Scenario: the projects `ra` and `rb`, each rooted at its own folder, each hold a regular package `kit` with a folder `extra` that has no `__init__.py`: `ra` holds `kit/extra/item.py` and `rb` holds `kit/extra/other.py`. `rc/main.py`, of a third project, holds `import kit.extra.item` and `import kit.extra.none`. Python loads `ra/kit/extra/item.py` on a path that puts `ra` first and fails on one that puts `rb` first, though a later root holds `kit/extra/item.py`.
///
/// Expected behavior:
/// - the reading keeps no edge into an external package;
/// - `import kit.extra.item` writes no missing import, since the reading in `ra` gives the module, and `import kit.extra.none` writes one, since each reading does;
/// - every edge is possible: to `item.py` and, on the way, to the `__init__.py` of `ra`, and to the `__init__.py` of `rb`, which the reading in `rb` names.
#[test]
fn no_reading_of_a_statement_read_in_several_projects_names_an_external_package() {
    let (main, first, second) = ("rc/main.py", "ra/kit/__init__.py", "rb/kit/__init__.py");
    let files = [
        first,
        "ra/kit/extra/item.py",
        second,
        "rb/kit/extra/other.py",
        main,
    ];
    let projects: [(&str, &[&str]); 3] = [("ra", &["ra"]), ("rb", &["rb"]), ("rc", &["rc"])];
    let imports = [
        (main, module("kit.extra.item")),
        (main, module("kit.extra.none")),
    ];

    let read = read(&by_project(&files, &projects, &imports, &[]));

    assert_eq!(read.external.into_iter().collect::<Vec<_>>(), []);
    assert_eq!(
        read.missing.into_iter().collect::<Vec<_>>(),
        [missing(main, "kit.extra.none")]
    );
    assert_eq!(
        read.edges,
        sorted(&[
            possible(main, first, PARENT_PACKAGE),
            possible(main, first, IMPORT_STATEMENT),
            possible(main, "ra/kit/extra/item.py", IMPORT_STATEMENT),
            possible(main, second, IMPORT_STATEMENT),
        ])
    );
}
