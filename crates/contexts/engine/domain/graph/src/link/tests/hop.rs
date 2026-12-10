// SPDX-License-Identifier: MIT OR Apache-2.0
//! The hop word of each place where a statement stands, as it is written, in a main guard's body and where something outside it makes it lazy (2.6 of `docs/spec/graph.md`).

use facts::{Body, Clause, Enclosure, Guard, Import, Within};

use super::super::hop::{Made, MainGuard, hop_word};
use super::super::{IMPORT_STATEMENT, PARENT_PACKAGE};
use super::{PLACE, Placed, module, standing, star};
use crate::{Certainty, Loads};

/// Returns the hop word of `import` where it stands, with `made` saying
/// whether something outside its statement makes it lazy.
fn read_as(import: &Placed<Import>, made: Made) -> Loads {
    let within: Vec<&Within> = import.within.iter().collect();
    hop_word(&import.item, &within, MainGuard::Outside, made)
}

/// An import in a main guard's body loads later, at any depth, lazy or made lazy or neither and its name used or not, save under an `if TYPE_CHECKING:`, which comes first.
///
/// Scenario: the members are 7 imports of one module in a main guard's body: directly, in an `if` block and a `try` clause inside it, in a class body inside it, in a function inside it, written `lazy` with its bound name used while its module loads, and made lazy by the run; and one in an `if TYPE_CHECKING:` inside it.
///
/// Expected behavior:
/// - each of the first seven is later;
/// - the one under `TYPE_CHECKING` is for types only.
#[test]
fn an_import_in_a_main_guard_s_body_loads_later_save_for_types_only() {
    let guard = Within::Guard;
    let class = Within::Body(Body::Class { name: "C".into() });
    let function = Within::Body(Body::Function { name: "f".into() });
    let guarded = |within: &[Within], lazy, made| {
        let mut import = standing(module("a"), within);
        import.item.lazy = lazy;
        import.item.used_while_loading = lazy.then_some(PLACE);
        let within: Vec<&Within> = import.within.iter().collect();
        hop_word(&import.item, &within, MainGuard::Within, made)
    };
    let main = guard(Guard::If);
    let members = [
        (vec![main.clone()], false, Made::AsWritten),
        (vec![main.clone(), guard(Guard::If)], false, Made::AsWritten),
        (
            vec![
                main.clone(),
                guard(Guard::Try(Clause::Try { finally: false })),
            ],
            false,
            Made::AsWritten,
        ),
        (vec![main.clone(), class], false, Made::AsWritten),
        (vec![main.clone(), function], false, Made::AsWritten),
        (vec![main.clone()], true, Made::AsWritten),
        (vec![main.clone()], false, Made::Lazy),
    ];

    for (within, lazy, made) in &members {
        assert_eq!(guarded(within, *lazy, *made), Loads::Later, "{within:?}");
    }
    assert_eq!(
        guarded(&[main, guard(Guard::TypeChecking)], false, Made::AsWritten),
        Loads::ForTypes
    );
}

/// The hop word of an import is read from where its statement stands: for types only, else later, else at import.
///
/// Scenario: the members are 18 imports of one module. Nine stand where a statement runs as its file loads: at the top level, in a class body, in a class body inside a class body, and in a top-level `if`, `with`, `for`, `while` and `match` block and the `try` clause of a `try` statement. Three have a function's or a method's body among their bodies: in a function, in a method, and in a class body inside a function. Six stand in the body of an `if TYPE_CHECKING:`: at the top level, inside a function, with a function inside it, inside a class body, and with an `if` block or the `try` clause of a `try` statement inside it, which holds the import.
///
/// Expected behavior:
/// - each of the nine is at import;
/// - each of the three is later;
/// - each of the six is for types only.
#[test]
fn the_hop_word_of_an_import_is_read_from_where_its_statement_stands() {
    let class = || Within::Body(Body::Class { name: "C".into() });
    let function = || Within::Body(Body::Function { name: "f".into() });
    let method = || Within::Body(Body::Method { name: "m".into() });
    let guard = Within::Guard;
    let checking = guard(Guard::TypeChecking);
    let at_import = [
        vec![],
        vec![class()],
        vec![class(), class()],
        vec![guard(Guard::If)],
        vec![guard(Guard::With)],
        vec![guard(Guard::For)],
        vec![guard(Guard::While)],
        vec![guard(Guard::Match)],
        vec![guard(Guard::Try(Clause::Try { finally: false }))],
    ];
    let later = [
        vec![function()],
        vec![class(), method()],
        vec![function(), class()],
    ];
    let for_types = [
        vec![checking.clone()],
        vec![function(), guard(Guard::If), checking.clone()],
        vec![checking.clone(), function()],
        vec![class(), checking.clone()],
        vec![checking.clone(), guard(Guard::If)],
        vec![checking, guard(Guard::Try(Clause::Try { finally: false }))],
    ];

    let read = |within: &[Within]| read_as(&standing(module("a"), within), Made::AsWritten);

    for within in &at_import {
        assert_eq!(read(within), Loads::AtImport, "{within:?}");
    }
    for within in &later {
        assert_eq!(read(within), Loads::Later, "{within:?}");
    }
    for within in &for_types {
        assert_eq!(read(within), Loads::ForTypes, "{within:?}");
    }
}

/// A lazy import loads later, unless its bound name is used while its module loads.
///
/// Scenario: the members are 6 imports of one module: written `lazy` at the top level, with no use of its bound name while the module loads and with one; written `lazy` in a class body with no use; written `lazy` in the body of an `if TYPE_CHECKING:` with a use; and not written `lazy`, at the top level with a use, and in a function with a use.
///
/// Expected behavior:
/// - the lazy import with no use is later, at the top level and in a class body;
/// - the lazy import with a use is at import;
/// - the lazy import in the body of an `if TYPE_CHECKING:` is for types only, use or none;
/// - the import that is not lazy is at import at the top level, and later in a function, whatever uses its name.
#[test]
fn a_lazy_import_loads_later_unless_its_bound_name_is_used_while_its_module_loads() {
    let class = Within::Body(Body::Class { name: "C".into() });
    let function = Within::Body(Body::Function { name: "f".into() });
    let checking = Within::Guard(Guard::TypeChecking);
    let read = |within: &[Within], lazy, used: Option<()>| {
        let mut import = standing(module("a"), within);
        import.item.lazy = lazy;
        import.item.used_while_loading = used.map(|()| PLACE);
        read_as(&import, Made::AsWritten)
    };

    assert_eq!(read(&[], true, None), Loads::Later);
    assert_eq!(read(&[class], true, None), Loads::Later);
    assert_eq!(read(&[], true, Some(())), Loads::AtImport);
    assert_eq!(read(&[checking], true, Some(())), Loads::ForTypes);
    assert_eq!(read(&[], false, Some(())), Loads::AtImport);
    assert_eq!(read(&[function], false, Some(())), Loads::Later);
}

/// An import that the lazy mode or its module's list makes lazy loads later, save where Python keeps it eager.
///
/// Scenario: the members are 14 imports that something outside their statement makes lazy, none written `lazy`. Five stand where Python leaves such an import lazy: at the top level; in a top-level `if` and a `with`; in the `finally` clause of a `try` statement; and in the `else` clause of one that has no `finally`. Seven stand where Python keeps it eager: in the `try` clause, in an `except` clause, and in the `else` clause of a statement that has a `finally`; in a `with` inside a `try` clause; in the `else` clause of a statement with no `finally` that stands in an outer `except` clause; in a class body; and a star import at the top level. One stands at the top level with its bound name used while its module loads, and one in a function. The first five are read again with nothing that makes them lazy.
///
/// Expected behavior:
/// - each of the five is later, and at import where nothing makes it lazy;
/// - each of the seven is at import;
/// - the import whose name is used is at import, and the one in a function is later.
#[test]
fn an_import_made_lazy_loads_later_save_where_python_keeps_it_eager() {
    let guard = Within::Guard;
    let clause = |clause| guard(Guard::Try(clause));
    let function = Within::Body(Body::Function { name: "f".into() });
    let lazy = [
        vec![],
        vec![guard(Guard::If)],
        vec![guard(Guard::With)],
        vec![clause(Clause::Finally)],
        vec![clause(Clause::Else { finally: false })],
    ];
    let eager = [
        vec![clause(Clause::Try { finally: false })],
        vec![clause(Clause::Except { finally: false })],
        vec![clause(Clause::Else { finally: true })],
        vec![clause(Clause::Try { finally: true }), guard(Guard::With)],
        vec![
            clause(Clause::Except { finally: false }),
            clause(Clause::Else { finally: false }),
        ],
        vec![Within::Body(Body::Class { name: "C".into() })],
    ];
    let read = |within: &[Within], made| read_as(&standing(module("a"), within), made);

    for within in &lazy {
        assert_eq!(read(within, Made::Lazy), Loads::Later, "{within:?}");
        assert_eq!(read(within, Made::AsWritten), Loads::AtImport, "{within:?}");
    }
    for within in &eager {
        assert_eq!(read(within, Made::Lazy), Loads::AtImport, "{within:?}");
    }
    assert_eq!(read_as(&star("a"), Made::Lazy), Loads::AtImport);
    let mut used = module("a");
    used.item.used_while_loading = Some(PLACE);
    assert_eq!(read_as(&used, Made::Lazy), Loads::AtImport);
    assert_eq!(read(&[function], Made::Lazy), Loads::Later);
}

/// Linking reads an import in a main guard's body, as the facts keep one, as later: its edges, by the import statement and by a parent package alike, load later, and an `if` that the facts keep as no main guard loads at import.
///
/// Scenario: a codebase of the package `app`, whose `app/cli.py` imports `app.core` at its top level, and whose `app/core.py` imports `app.cli` in the body of an `if` that its facts keep as a main guard and `app.util` in another top-level `if` that they do not. The edges of `app/core.py` are read from the frozen graph.
///
/// Expected behavior:
/// - the edge to `app/cli.py` is certain and later, by the import statement, and so are the parent package's edge to `app/__init__.py` from that statement;
/// - the edge to `app/util.py` loads at import, as does the parent package's edge from that statement, so that `app/__init__.py` keeps one edge of each hop word.
#[test]
fn linking_reads_an_import_in_a_main_guard_as_later() {
    let empty = || super::says(Vec::new(), Vec::new());
    let cli = super::says(vec![module("app.core")], Vec::new());
    let mut core = super::says(vec![module("app.cli"), module("app.util")], Vec::new());
    core.enclosures = vec![
        Enclosure {
            within: Within::Guard(Guard::If),
            inside: None,
        },
        Enclosure {
            within: Within::Guard(Guard::If),
            inside: None,
        },
    ];
    core.imports[0].within = Some(0);
    core.imports[1].within = Some(1);
    core.main_guards = vec![0];
    let snapshot = super::linked(
        &[
            ("app/__init__.py", empty()),
            ("app/cli.py", cli),
            ("app/core.py", core),
            ("app/util.py", empty()),
        ],
        &["."],
    );

    let graph = crate::Graph::of(&snapshot);

    assert_eq!(
        super::loaded(&graph, "app/core.py"),
        [
            (
                "app/__init__.py",
                Certainty::Certain,
                Loads::AtImport,
                PARENT_PACKAGE
            ),
            (
                "app/__init__.py",
                Certainty::Certain,
                Loads::Later,
                PARENT_PACKAGE
            ),
            (
                "app/cli.py",
                Certainty::Certain,
                Loads::Later,
                IMPORT_STATEMENT
            ),
            (
                "app/util.py",
                Certainty::Certain,
                Loads::AtImport,
                IMPORT_STATEMENT
            ),
        ]
    );
}
