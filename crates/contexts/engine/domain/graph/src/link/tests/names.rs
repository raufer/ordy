// SPDX-License-Identifier: MIT OR Apache-2.0
//! Module names and what the dotted names give, under two roots, and the parts that a statement can write (1.8 to 1.11, 2.19 and 2.20 of `docs/spec/graph.md`).

use super::{linked, says};
use crate::{Given, Graph, Head};

/// A file's module name is its name under the deepest root by which the lookup gives it, and each dotted name gives what the roots hold in their order.
///
/// Scenario: a codebase has the roots `src` and then the top, and nine files: the package `src/app/__init__.py` with `core.py`, `__main__.py`, `class.py` and the stub `core.pyi` beside it; `app.py` at the top, a module that the package of `src` hides; `src/ns/tool.py` and `ns/other.py`, in folders with no `__init__.py` of the two roots; and `src/__init__.py`, an `__init__.py` that stands in its root. It is linked, frozen and opened.
///
/// Expected behavior:
/// - the files of the package are `app`, `app.core` and `app.__main__`, their names under `src`, the deeper root; `src/ns/tool.py` is `ns.tool` and `ns/other.py` is `ns.other`; and `src/__init__.py`, which has no name under its root, is `src`, its name under the top;
/// - `app.py`, whose name gives the package's file, has no module name, and nor has `class.py`, whose name holds a keyword, or the stub;
/// - the dotted names that give something are twelve, in their order: `app`, `ns` and `src` with what stands under each, `ns` and `src.ns` each a package with no file, and each file of `src` under its name from the top too, as `src.app.core`;
/// - `app.class`, which no statement can write, gives nothing, and nor does `app.gone`.
#[test]
fn a_file_s_module_name_is_its_name_under_the_deepest_root_by_which_the_lookup_gives_it() {
    let files = [
        "app.py",
        "ns/other.py",
        "src/__init__.py",
        "src/app/__init__.py",
        "src/app/__main__.py",
        "src/app/class.py",
        "src/app/core.py",
        "src/app/core.pyi",
        "src/ns/tool.py",
    ]
    .map(|path| (path, says(vec![], vec![])));

    let snapshot = linked(&files, &["src", "."]);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let named: Vec<Option<&str>> = graph.files().map(|file| graph.module(file)).collect();
    let expected = [
        None,
        Some("ns.other"),
        Some("src"),
        Some("app"),
        Some("app.__main__"),
        None,
        Some("app.core"),
        None,
        Some("ns.tool"),
    ];
    assert_eq!(named, expected);
    let given: Vec<(&str, Option<&str>)> = graph
        .given()
        .map(|(name, given)| match given {
            Given::File(file) => (name, graph.path(file)),
            Given::Several(_) | Given::Package | Given::Nothing => (name, None),
        })
        .collect();
    let expected = [
        ("app", Some("src/app/__init__.py")),
        ("app.__main__", Some("src/app/__main__.py")),
        ("app.core", Some("src/app/core.py")),
        ("ns", None),
        ("ns.other", Some("ns/other.py")),
        ("ns.tool", Some("src/ns/tool.py")),
        ("src", Some("src/__init__.py")),
        ("src.app", Some("src/app/__init__.py")),
        ("src.app.__main__", Some("src/app/__main__.py")),
        ("src.app.core", Some("src/app/core.py")),
        ("src.ns", None),
        ("src.ns.tool", Some("src/ns/tool.py")),
    ];
    assert_eq!(given, expected);
    assert_eq!(graph.gives("ns"), Given::Package);
    assert_eq!(graph.gives("app.class"), Given::Nothing);
    assert_eq!(graph.gives("app.gone"), Given::Nothing);
}

/// A part of a dotted name is one that an import statement can write by Unicode's rule of identifiers, taken as it is written.
///
/// Scenario: a codebase under the top has seven files, each of which says nothing: `café.py` and `名.py`, whose names are letters outside ASCII; `_x.py`, which opens with `_`; `a\u{203f}b.py`, which holds the undertie, a character that may continue an identifier and is no letter or digit; `a\u{b2}.py`, which holds the superscript two, a digit of Unicode that may not continue an identifier; `1a.py`, which opens with a digit; and `a-b.py`. It is linked, frozen and opened.
///
/// Expected behavior:
/// - `café.py`, `名.py`, `_x.py` and the file whose name holds the undertie each have their name as their module name;
/// - the file whose name holds the superscript two, `1a.py` and `a-b.py` have no module name;
/// - the dotted names that give something are those four, and no other.
#[test]
fn a_part_is_one_that_a_statement_can_write_by_unicode_s_rule_of_identifiers() {
    let files = [
        "1a.py",
        "_x.py",
        "a-b.py",
        "a\u{b2}.py",
        "a\u{203f}b.py",
        "café.py",
        "名.py",
    ]
    .map(|path| (path, says(vec![], vec![])));

    let snapshot = linked(&files, &["."]);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let named: Vec<Option<&str>> = graph.files().map(|file| graph.module(file)).collect();
    let expected = [
        None,
        Some("_x"),
        None,
        None,
        Some("a\u{203f}b"),
        Some("café"),
        Some("名"),
    ];
    assert_eq!(named, expected);
    let given: Vec<&str> = graph.given().map(|(name, _)| name).collect();
    assert_eq!(given, ["_x", "a\u{203f}b", "café", "名"]);
}
