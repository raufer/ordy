// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where a part that a package lacks is an external package's and where it is a missing import's: by whether each package above the part is a namespace package, on each order that counts (2.21, 2.26, 2.27, 2.51, 2.55 and 2.58 of `docs/spec/graph.md`). Beside each stands what `CPython` 3.15.2 answered, isolated, on a tree of the same files.

use super::super::{IMPORT_STATEMENT, PARENT_PACKAGE};
use super::{
    built, defines, from, lacks, linked, loaded, may, module, outside, says, stated, sure,
};
use crate::{Graph, Head};

/// A module that is lacking under a regular package is a missing import, also where the package that lacks it is a folder with no `__init__.py` or extends its path.
///
/// Scenario: under the top, the regular package `shop` holds the folder `parts`, with no `__init__.py`, with `bolt.py` and `rel.py`, and the package `kits`, whose `__init__.py` binds `__path__`. `app.py` holds `import shop.parts.nut`, `from shop.parts import nut`, `from shop.parts.nut import SIZE`, `import shop.kits.large` and `from shop.kits import large`; `shop/parts/rel.py` holds `from . import nut` and `from .nut import SIZE`. Python raises on each of the seven, having imported `shop` and, for the last two of `app.py`, `shop/kits/__init__.py`, each as the parent of the part after it, and `shop.parts`, a package with no file, as the parent of `nut`, also where a second root holds the modules under the same folders: the path of a package inside `shop` is made from the one folder of `shop`.
///
/// Expected behavior:
/// - the graph holds no external package;
/// - `app.py` has the missing imports `shop.kits.large`, `shop.parts.nut` and `shop.parts.nut.SIZE`, and `rel.py` has `shop.parts.nut` and `shop.parts.nut.SIZE`;
/// - `app.py` names `shop/kits/__init__.py` by `from shop.kits import large` alone and loads it on the way of `shop.kits.large`, with `shop/__init__.py` on the way of each statement, and `rel.py` loads `shop/__init__.py` on the way, each for certain: a statement that writes a missing import names no file.
#[test]
fn a_part_lacking_under_a_regular_package_is_a_missing_import() {
    let app = vec![
        module("shop.parts.nut"),
        from("shop.parts", "nut"),
        from("shop.parts.nut", "SIZE"),
        module("shop.kits.large"),
        from("shop.kits", "large"),
    ];
    let rel = vec![from(".", "nut"), from(".nut", "SIZE")];
    let empty = || says(vec![], vec![]);
    let files = [
        ("app.py", says(app, vec![])),
        ("shop/__init__.py", empty()),
        (
            "shop/kits/__init__.py",
            says(vec![], vec![defines("__path__", &[])]),
        ),
        ("shop/parts/bolt.py", empty()),
        ("shop/parts/rel.py", says(rel, vec![])),
    ];

    let snapshot = linked(&files, &["."]);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    assert_eq!(outside(&graph), [""; 0]);
    assert_eq!(
        lacks(&graph, "app.py"),
        ["shop.kits.large", "shop.parts.nut", "shop.parts.nut.SIZE"]
    );
    assert_eq!(
        lacks(&graph, "shop/parts/rel.py"),
        ["shop.parts.nut", "shop.parts.nut.SIZE"]
    );
    let expected = [
        sure("shop/__init__.py", PARENT_PACKAGE),
        sure("shop/kits/__init__.py", IMPORT_STATEMENT),
        sure("shop/kits/__init__.py", PARENT_PACKAGE),
    ];
    assert_eq!(loaded(&graph, "app.py"), expected);
    let expected = [sure("shop/__init__.py", PARENT_PACKAGE)];
    assert_eq!(loaded(&graph, "shop/parts/rel.py"), expected);
}

/// A part that is lacking where each package above it is a namespace package is an external package's, by its dotted name, and one that a regular package lacks inside such packages is a missing import.
///
/// Scenario: under the top, the folders `depot` and `depot/parts` hold no `__init__.py`, `depot/parts` holds `bolt.py`, and `depot/shop` is a regular package. `app.py` holds `import depot.parts.washer`, `from depot.parts import nut` and `import depot.shop.nut`. On a path whose second root holds `depot/parts/nut.py` and `depot/shop/nut.py`, Python loads the first from that root and fails on the second.
///
/// Expected behavior:
/// - the external packages are `depot.parts.nut` and `depot.parts.washer`;
/// - the one missing import of `app.py` is `depot.shop.nut`, and its one edge loads `depot/shop/__init__.py` on the way, by a parent package.
#[test]
fn a_part_is_an_external_package_s_only_where_each_package_above_is_a_namespace_package() {
    let app = vec![
        module("depot.parts.washer"),
        from("depot.parts", "nut"),
        module("depot.shop.nut"),
    ];
    let empty = || says(vec![], vec![]);
    let files = [
        ("app.py", says(app, vec![])),
        ("depot/parts/bolt.py", empty()),
        ("depot/shop/__init__.py", empty()),
    ];

    let snapshot = linked(&files, &["."]);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    assert_eq!(outside(&graph), ["depot.parts.nut", "depot.parts.washer"]);
    assert_eq!(lacks(&graph, "app.py"), ["depot.shop.nut"]);
    let expected = [sure("depot/shop/__init__.py", PARENT_PACKAGE)];
    assert_eq!(loaded(&graph, "app.py"), expected);
}

/// A statement that fails closed on every order that counts writes its missing import and names no external package: each order takes a regular package of one of several projects, and a part lacking under it is a missing import.
///
/// Scenario: the projects `ra`, `rb` and `rc` each state their own folder as their root. `ra` and `rb` each hold a regular package `kit` with a folder `extra` that has no `__init__.py`: `ra/kit/extra/item.py` and `rb/kit/extra/other.py`. `rc/main.py` holds `import kit.extra.item` and `import kit.extra.none`. Python loads `ra/kit/extra/item.py` on a path that puts `ra` first, and fails on one that puts `rb` first.
///
/// Expected behavior:
/// - the graph holds no external package;
/// - the one missing import of `rc/main.py` is `kit.extra.none`, which every order writes;
/// - every edge of `rc/main.py` is possible: to each `__init__.py` by a parent package, and to `item.py` by an import statement.
#[test]
fn a_statement_that_fails_closed_in_each_of_several_projects_writes_its_missing_import() {
    let main = vec![module("kit.extra.item"), module("kit.extra.none")];
    let empty = || says(vec![], vec![]);
    let files = [
        ("ra/kit/__init__.py", empty()),
        ("ra/kit/extra/item.py", empty()),
        ("rb/kit/__init__.py", empty()),
        ("rb/kit/extra/other.py", empty()),
        ("rc/main.py", says(main, vec![])),
    ];
    let found = stated(&[("ra", &["ra"]), ("rb", &["rb"]), ("rc", &["rc"])]);

    let snapshot = built(&files, &found).freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    assert_eq!(outside(&graph), [""; 0]);
    assert_eq!(lacks(&graph, "rc/main.py"), ["kit.extra.none"]);
    let expected = [
        may("ra/kit/__init__.py", PARENT_PACKAGE),
        may("ra/kit/extra/item.py", IMPORT_STATEMENT),
        may("rb/kit/__init__.py", PARENT_PACKAGE),
    ];
    assert_eq!(loaded(&graph, "rc/main.py"), expected);
}
