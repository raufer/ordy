// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the one edge that a codebase as written is read into as possible, each against 2.24 of `docs/spec/graph.md`.

use std::num::NonZeroU32;

use crate::graph::{Certainty, Edge, IMPORT_STATEMENT, Loads};
use crate::written::{Import, Imported, Origin, PARENT_PACKAGE};

use super::reading::{bound, edge, module, name, relative, sorted};

/// The file of the package `p`.
const PACKAGE: &str = "p/__init__.py";

/// The file of the module `p.n`.
const MODULE: &str = "p/n.py";

/// The file of the module `p.other`.
const OTHER: &str = "p/other.py";

/// The files of the codebase: the package `p`, its modules `n` and `other`, and three files that import from the package.
const FILES: [&str; 6] = [PACKAGE, MODULE, OTHER, "q.py", "r.py", "s.py"];

/// Returns the import `from .other import *`, standing at import.
fn star() -> Import {
    Import {
        imported: Imported::Star {
            origin: Origin::Relative {
                level: NonZeroU32::MIN,
                module: Some("other".to_owned()),
            },
        },
        loads: Loads::AtImport,
        statement: None,
        line: NonZeroU32::MIN,
    }
}

/// Returns the edge by an import statement from `from` to the file of `p.n`, of `certainty`, whose target `loads` so.
fn to_n(from: &str, certainty: Certainty, loads: Loads) -> Edge {
    Edge::known(from, MODULE, certainty, loads, IMPORT_STATEMENT)
}

/// Returns the codebase read where `q.py` holds `from p import n`, and the file of `p` holds the imports `own` and binds the names `made` at its top level.
fn asked(own: &[Import], made: &[&str]) -> Vec<Edge> {
    let imports: Vec<(&str, Import)> = [("q.py", name("p", "n"))]
        .into_iter()
        .chain(own.iter().map(|import| (PACKAGE, import.clone())))
        .collect();
    let binds: Vec<(&str, &str)> = made.iter().map(|&made| (PACKAGE, made)).collect();
    bound(&FILES, &imports, &binds).edges
}

/// Returns the edges expected where `q.py` holds `from p import n`: its edge to the file of `p.n`, of `certainty`, its certain edge to the file of `p` by a parent package, and `own`, the edges of the file of `p`.
fn expected(certainty: Certainty, own: &[Edge]) -> Vec<Edge> {
    let at = Loads::AtImport;
    let of_q = [
        to_n("q.py", certainty, at),
        edge("q.py", PACKAGE, at, PARENT_PACKAGE),
    ];
    sorted(&[&of_q[..], own].concat())
}

/// The edge of `from p import n` to the file of `p.n` is possible where the file of `p` makes the name `n` at its top level without loading `p.n`, in each of the four ways, and certain where it makes none, an import that binds `n` from `p.n` itself making none.
///
/// Scenario: under the top, the package `p` and its modules `n` and `other`, and `q.py`, which holds `from p import n`. The codebase is read six times: with `p/__init__.py` making no name; binding `n`, as a definition or an assignment does; holding `from .other import n`, an import that binds `n` from elsewhere; holding `from .other import *` and binding no name; binding `__getattr__`; and holding `from . import n` standing later, as a `lazy` one stands, which binds `n` from `p.n` itself, so that the codebase gives no name as bound.
///
/// Expected behavior:
/// - with no name made, the edge from `q.py` to `p/n.py` is certain;
/// - in each of the four readings after it, the edge is possible;
/// - with the import that stands later, it is certain, and so is the edge from `p/__init__.py` to `p/n.py`, later;
/// - in every reading the edge from `q.py` to `p/__init__.py`, by a parent package, is certain, and so is the edge from `p/__init__.py` to `p/other.py`, where a statement gives one.
#[test]
fn the_edge_of_from_p_import_n_is_possible_where_the_file_of_p_makes_n_without_loading_p_n() {
    let none = asked(&[], &[]);
    let defined = asked(&[], &["n"]);
    let elsewhere = asked(&[relative(1, "other", "n")], &["n"]);
    let starred = asked(&[star()], &[]);
    let answered = asked(&[], &["__getattr__"]);
    let lazy = asked(
        &[Import::relative(NonZeroU32::MIN, "", "n", Loads::Later)],
        &[],
    );

    let other = [edge(PACKAGE, OTHER, Loads::AtImport, IMPORT_STATEMENT)];
    assert_eq!(none, expected(Certainty::Certain, &[]));
    assert_eq!(defined, expected(Certainty::Possible, &[]));
    assert_eq!(elsewhere, expected(Certainty::Possible, &other));
    assert_eq!(starred, expected(Certainty::Possible, &other));
    assert_eq!(answered, expected(Certainty::Possible, &[]));
    assert_eq!(
        lazy,
        expected(
            Certainty::Certain,
            &[to_n(PACKAGE, Certainty::Certain, Loads::Later)]
        )
    );
}

/// A statement of the file of `p` that itself loads `p.n` at import leaves the edge of `from p import n` certain, whatever the file makes, and its own edge to the file of `p.n` is certain; one that stands later leaves the edge possible.
///
/// Scenario: on the same codebase, `p/__init__.py` binds `n` and `__getattr__` and holds `from .other import *`, so that it makes `n` in three ways, and `q.py` holds `from p import n`. The codebase is read with one statement more in `p/__init__.py`, in turn: `from . import n`; `import p.n`; `from .n import thing`; `import p.n.nothing`, a missing import, which loads `p.n` on the way; and `from . import n` standing later.
///
/// Expected behavior:
/// - with each of the four statements that stand at import, the edge from `q.py` to `p/n.py` is certain, and so is the edge from `p/__init__.py` to `p/n.py`;
/// - with the statement that stands later, the edge from `q.py` to `p/n.py` is possible, and so is the edge from `p/__init__.py` to `p/n.py`, later: the file's own statement is read as any `from p import n` is.
#[test]
fn a_statement_of_the_file_of_p_that_loads_p_n_at_import_leaves_the_edge_certain() {
    let made = ["n", "__getattr__"];
    let with = |own: Import| asked(&[star(), own], &made);
    let later = Import::relative(NonZeroU32::MIN, "", "n", Loads::Later);

    let read = [
        relative(1, "", "n"),
        module("p.n"),
        relative(1, "n", "thing"),
        module("p.n.nothing"),
    ]
    .map(with);
    let read_later = with(later);

    let own = |certainty, loads| {
        [
            edge(PACKAGE, OTHER, Loads::AtImport, IMPORT_STATEMENT),
            to_n(PACKAGE, certainty, loads),
        ]
    };
    let certain = expected(
        Certainty::Certain,
        &own(Certainty::Certain, Loads::AtImport),
    );
    assert_eq!(read, [(); 4].map(|()| certain.clone()));
    assert_eq!(
        read_later,
        expected(Certainty::Possible, &own(Certainty::Possible, Loads::Later))
    );
}

/// An edge read once as certain and once as possible is certain, whichever of the two statements stands first.
///
/// Scenario: on the same codebase, `p/__init__.py` binds `n`. `q.py` holds `from p import n`; `r.py` holds `from p import n` and then `import p.n`; and `s.py` holds `import p.n` and then `from p import n`.
///
/// Expected behavior:
/// - the edge from `q.py` to `p/n.py` is possible;
/// - the edges from `r.py` and from `s.py` to `p/n.py` are certain, each once: `import p.n` gives each as certain;
/// - each file's edge to `p/__init__.py`, by a parent package, is certain.
#[test]
fn an_edge_read_certain_and_possible_is_certain_whichever_statement_stands_first() {
    let imports = [
        ("q.py", name("p", "n")),
        ("r.py", name("p", "n")),
        ("r.py", module("p.n")),
        ("s.py", module("p.n")),
        ("s.py", name("p", "n")),
    ];
    let at = Loads::AtImport;

    let read = bound(&FILES, &imports, &[(PACKAGE, "n")]).edges;

    let of = |from: &str, certainty| {
        [
            to_n(from, certainty, at),
            edge(from, PACKAGE, at, PARENT_PACKAGE),
        ]
    };
    assert_eq!(
        read,
        sorted(
            &[
                of("q.py", Certainty::Possible),
                of("r.py", Certainty::Certain),
                of("s.py", Certainty::Certain),
            ]
            .concat()
        )
    );
}
