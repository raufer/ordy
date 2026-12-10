// SPDX-License-Identifier: MIT OR Apache-2.0
//! The names that `__package__` in a module and `from p import n` give a folded string, and the files beneath one package of two whose names share a start (2.68 and 2.70 of `docs/spec/graph.md`).

use facts::{Anchor, Import, Imported, Origin};

use super::{Owned, at, edge, edges_in, edges_of, folded, known, nothing, open};
use crate::{Certainty, Loads};

/// Returns a possible edge by `string` at import to `to`, on `line`.
fn string(to: &str, line: u32) -> Owned {
    edge(to, "string", Certainty::Possible, Loads::AtImport, line)
}

/// A folded string after `__package__` in a module that is no package's file is read after the module's package, and not after its own name.
///
/// Scenario: `pkg/plugins/a.py`, a module of the package `pkg.plugins`, holds on line 2 a folded string after `__package__` whose value is `.deep.b`; the edges from it are read.
///
/// Expected behavior:
/// - the edges are exactly two, each by `string`, possible, at import and on line 2: to `pkg/plugins/deep/b.py`, the file that `pkg.plugins.deep.b` gives, and to `pkg/plugins/deep/__init__.py` on the way;
/// - none goes to `pkg/plugins/__init__.py` or `pkg/__init__.py`, the packages on the way to the module's own name.
#[test]
fn a_string_after_package_in_a_module_is_read_after_the_module_s_package() {
    let mut module = nothing();
    module.folded = vec![folded(Some(Anchor::Package), known(&[".deep.b"]), 2)];

    let edges = edges_of(
        &nothing(),
        &[("pkg/plugins/a.py", &module)],
        "pkg/plugins/a.py",
    );

    let expected = [
        string("pkg/plugins/deep/__init__.py", 2),
        string("pkg/plugins/deep/b.py", 2),
    ];
    assert_eq!(edges, expected);
}

/// A folded string after the name that `from p import n` binds is read after `p.n`.
///
/// Scenario: `app.py` writes `from pkg import plugins` on line 1 and holds on line 3 a folded string after the name that it binds, whose value is `.deep.b`; the edges from `app.py` are read.
///
/// Expected behavior:
/// - the statement's own edges, certain at import on line 1: by `import statement` to `pkg/plugins/__init__.py` and by `parent package` to `pkg/__init__.py`;
/// - edges by `string`, possible, at import and on line 3, to `pkg/plugins/deep/b.py` and to each package on the way, `pkg/__init__.py`, `pkg/plugins/__init__.py` and `pkg/plugins/deep/__init__.py`.
#[test]
fn a_string_after_a_name_from_a_package_is_read_after_that_name() {
    let mut app = nothing();
    app.imports = vec![Import {
        imported: Imported::Name {
            origin: Origin::Absolute {
                module: "pkg".to_owned(),
            },
            name: "plugins".to_owned(),
            alias: None,
        },
        place: at(1),
        within: None,
        lazy: false,
        used_while_loading: None,
    }];
    app.folded = vec![folded(Some(Anchor::Imported(0)), known(&[".deep.b"]), 3)];

    let edges = edges_of(&app, &[], "app.py");

    let certain = |to, label| edge(to, label, Certainty::Certain, Loads::AtImport, 1);
    let expected = [
        certain("pkg/__init__.py", "parent package"),
        string("pkg/__init__.py", 3),
        certain("pkg/plugins/__init__.py", "import statement"),
        string("pkg/plugins/__init__.py", 3),
        string("pkg/plugins/deep/__init__.py", 3),
        string("pkg/plugins/deep/b.py", 3),
    ];
    assert_eq!(edges, expected);
}

/// An open start that names a package reaches the files beneath that package's folder alone, and none beneath a sibling whose name opens with the same text.
///
/// Scenario: the codebase holds a package `pkg` with two packages, `pkg.a` and `pkg.ab`, each with a module; `app.py` holds on line 3 a folded string whose value is open and starts with `pkg.a.`; the edges from `app.py` are read.
///
/// Expected behavior:
/// - the edges go to `pkg/__init__.py`, `pkg/a/__init__.py` and `pkg/a/x.py`, each by `string`, possible, at import and on line 3;
/// - none goes to `pkg/ab/__init__.py` or `pkg/ab/y.py`.
#[test]
fn an_open_start_reaches_no_file_of_a_sibling_whose_name_shares_its_start() {
    let paths = [
        "pkg/__init__.py",
        "pkg/a/__init__.py",
        "pkg/a/x.py",
        "pkg/ab/__init__.py",
        "pkg/ab/y.py",
    ];
    let mut app = nothing();
    app.folded = vec![folded(None, open("pkg.a."), 3)];

    let edges = edges_in(&paths, &app, &[], "app.py");

    let expected = [
        string("pkg/__init__.py", 3),
        string("pkg/a/__init__.py", 3),
        string("pkg/a/x.py", 3),
    ];
    assert_eq!(edges, expected);
}
