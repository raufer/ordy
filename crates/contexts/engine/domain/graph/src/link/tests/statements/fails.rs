// SPDX-License-Identifier: MIT OR Apache-2.0
//! How each missing import fails, by hand: the class that its failure raises for each form of statement, an order that looks its missing part up in a module, a file on its way that reaches one that installs names, the line that one written several times keeps, and the path that the repository's ignore rules ignore at which its file would stand (2.35, 2.60 to 2.62 and 2.68 of `docs/spec/graph.md`). Beside each stands what `CPython` 3.15.2 answered, isolated, on a tree of the same files.

use std::collections::BTreeMap;
use std::num::NonZeroU32;

use facts::{Body, Catches, Catching, Clause, Facts, Guard, Raised, Within};

use super::super::{built, defines, from, given, linked, module, says, standing, star, stated};
use super::at_line;
use crate::link::{Codebase, LazyMode, Written};
use crate::{Certainty, Fails, Graph, Head, Ignored, Kind, Loads, Snapshot, link_ignoring};

/// Returns how each missing import of the file at `path` in `graph` fails,
/// by its name.
fn fails_of<'bytes>(graph: &Graph<'bytes, Head>, path: &str) -> BTreeMap<&'bytes str, Fails> {
    let file = graph.file(path).unwrap();
    graph
        .missing_from(file)
        .map(|import| (import.name, graph.missing_fails(import).unwrap()))
        .collect()
}

/// Returns the names by which the file at `path` in `graph` writes a
/// missing name, in the graph's order.
fn writing<'bytes>(graph: &Graph<'bytes, Head>, path: &str) -> Vec<&'bytes str> {
    let file = graph.file(path).unwrap();
    graph
        .writing_from(file)
        .filter_map(|written| graph.written(written))
        .collect()
}

/// Returns the facts of a file that says nothing.
fn blank() -> Facts {
    says(Vec::new(), Vec::new())
}

/// Returns the facts of a file that says nothing and installs names.
fn installer() -> Facts {
    Facts {
        installs: true,
        main_guards: Vec::new(),
        ..blank()
    }
}

/// Returns the facts of an `__init__.py` that binds `__path__` at its top
/// level.
fn extending() -> Facts {
    says(Vec::new(), vec![defines("__path__", &[])])
}

/// Each form of statement that writes a missing import raises the class that Python raises for it: `ModuleNotFoundError` where a module that it asks for is found nowhere, and a plain `ImportError` where a namespace package is found and lacks the name imported, or where a level goes beyond the top.
///
/// Scenario: the regular package `pkg` holds the module `pkg.mod` and the folder `pkg/ns` with no `__init__.py`. `pkg/app.py` holds `import pkg.one`, `from pkg.two import x`, `from pkg import three`, `from pkg.ns import four`, `from . import five`, `from .six import x`, `from ... import seven`, `from pkg.eight import *`, `import pkg.ns.nine` and `import pkg.mod.ten`. Run as `pkg.app`, `CPython` 3.15.2 raised `ModuleNotFoundError` for `pkg.one`, `pkg.two`, `pkg.six`, `pkg.eight`, `pkg.ns.nine` and `pkg.mod.ten`, and a plain `ImportError` for `three`, `four`, `five` ("cannot import name") and `seven` ("attempted relative import beyond top-level package").
///
/// Expected behavior:
/// - the missing imports of `one`, `two`, `six`, `eight`, `nine` and `ten` raise `ModuleNotFoundError`;
/// - those of `four` and `seven` raise a plain `ImportError`;
/// - `three` and `five` write no missing import: each names `pkg/__init__.py`, which may bind the name (2.21);
/// - `pkg.mod.ten` alone is looked up in a module, and none is caught or installed.
#[test]
fn each_form_of_statement_that_writes_a_missing_import_raises_the_class_that_python_raises() {
    let imports = vec![
        module("pkg.one"),
        from("pkg.two", "x"),
        from("pkg", "three"),
        from("pkg.ns", "four"),
        from(".", "five"),
        from(".six", "x"),
        from("...", "seven"),
        star("pkg.eight"),
        module("pkg.ns.nine"),
        module("pkg.mod.ten"),
    ];
    let files = [
        ("pkg/__init__.py", blank()),
        ("pkg/mod.py", blank()),
        ("pkg/ns/x.py", blank()),
        ("pkg/app.py", says(imports, Vec::new())),
    ];

    let snapshot = linked(&files, &["."]);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let fails = fails_of(&graph, "pkg/app.py");
    let raised: BTreeMap<&str, Raised> = fails
        .iter()
        .map(|(name, fails)| (*name, fails.raised))
        .collect();
    let (found_nowhere, plain) = (Raised::ModuleNotFoundError, Raised::ImportError);
    let expected = BTreeMap::from([
        ("...seven", plain),
        ("pkg.eight", found_nowhere),
        ("pkg.mod.ten", found_nowhere),
        ("pkg.ns.four", plain),
        ("pkg.ns.nine", found_nowhere),
        ("pkg.one", found_nowhere),
        ("pkg.six.x", found_nowhere),
        ("pkg.two.x", found_nowhere),
    ]);
    assert_eq!(raised, expected);
    let in_a_module: Vec<&str> = fails
        .iter()
        .filter(|(_, fails)| fails.in_a_module)
        .map(|(name, _)| *name)
        .collect();
    assert_eq!(in_a_module, ["pkg.mod.ten"]);
    assert!(
        fails
            .values()
            .all(|fails| !fails.caught && !fails.installed),
        "{fails:?}"
    );
}

/// A missing import is looked up in a module where some order that counts looks its missing part up in one, whichever order is read first, and the file writes no missing name by it.
///
/// Scenario: the projects `a`, `b` and `c` each state their own folder as their root. `b/p/__init__.py` and `c/p/__init__.py` each bind `__path__`, so that a statement whose name passes through `p` is read with the projects in any order. `b` holds the regular package `p.q` and the module `p/r.py`; `c` holds the module `p/q.py` and the regular package `p.r`; both hold the regular package `p.s`. `a/u.py` holds `import p.q.x`, `import p.r.x` and `import p.s.x`. With `b` before `c`, `p.q.x` is asked of the package of `b` and `p.r.x` of the module of `b`; with `c` first, the other way round. Under the roots `a`, `b`, `c` and `a`, `c`, `b`, `CPython` 3.15.2 raised `ModuleNotFoundError` for each of the three on each order, with "'p.q' is not a package" where the part was asked of a module.
///
/// Expected behavior:
/// - `p.q.x` and `p.r.x` are looked up in a module, each by one of the two orders, and are not written as missing names;
/// - `p.s.x`, asked of a regular package on each order, is not looked up in a module, and is the one missing name that `a/u.py` writes.
#[test]
fn a_missing_import_is_looked_up_in_a_module_where_some_order_that_counts_looks_it_up_in_one() {
    let imports = vec![module("p.q.x"), module("p.r.x"), module("p.s.x")];
    let files = [
        ("b/p/__init__.py", extending()),
        ("b/p/q/__init__.py", blank()),
        ("b/p/r.py", blank()),
        ("b/p/s/__init__.py", blank()),
        ("c/p/__init__.py", extending()),
        ("c/p/q.py", blank()),
        ("c/p/r/__init__.py", blank()),
        ("c/p/s/__init__.py", blank()),
        ("a/u.py", says(imports, Vec::new())),
    ];
    let found = stated(&[("a", &["a"]), ("b", &["b"]), ("c", &["c"])]);

    let snapshot: Snapshot = built(&files, &found).freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let in_a_module: BTreeMap<&str, bool> = fails_of(&graph, "a/u.py")
        .into_iter()
        .map(|(name, fails)| (name, fails.in_a_module))
        .collect();
    let expected = BTreeMap::from([("p.q.x", true), ("p.r.x", true), ("p.s.x", false)]);
    assert_eq!(in_a_module, expected);
    assert_eq!(writing(&graph, "a/u.py"), ["p.s.x"]);
}

/// A missing import is installed where a file loaded on the way to its missing part reaches at import a file that installs names, that file itself among them, and the file writes no missing name by it.
///
/// Scenario: `vpkg/__init__.py` installs names by `sys.modules[__name__ + ".virt"] = types.ModuleType(...)`, and `vpkg/s_user.py` holds `from vpkg.virt import X` and `import vpkg.virt`. `reg/__init__.py` imports `reg.tools` at import, and `reg/tools.py` installs names; `deep/__init__.py` imports `deep.a`, `deep/a.py` imports `deep.b`, each at import, and `deep/b.py` installs names; `late/__init__.py` imports `late.tools` in a function, and `late/tools.py` installs names; `plain/__init__.py` installs nothing. `app.py` holds `import reg.virt`, `import deep.virt`, `import late.virt` and `import plain.lost`. `CPython` 3.15.2 (`-I -S -B`) loads `vpkg.s_user`, `vpkg.virt` and its `X` existing once `vpkg/__init__.py` has run, `import reg.virt` and `import deep.virt`, and raises `ModuleNotFoundError` for `import late.virt` and `import plain.lost`, `reg/tools.py` and `late/tools.py` each writing its package's `virt` into `sys.modules`.
///
/// Expected behavior:
/// - the two missing imports of `vpkg/s_user.py` are installed, and it writes no missing name, as `CPython` loads it;
/// - `reg.virt` is installed, `reg/__init__.py` reaching `reg/tools.py` at import, and so is `deep.virt`, `deep/__init__.py` reaching `deep/b.py` through `deep/a.py`;
/// - `late.virt` and `plain.lost` are not, and are the missing names that `app.py` writes: `late/tools.py` loads later, and nothing on the way to `plain.lost` installs;
/// - none is caught or looked up in a module.
#[test]
fn a_missing_import_is_installed_where_a_file_on_its_way_reaches_one_that_installs_names() {
    let function = Within::Body(Body::Function {
        name: "load".into(),
    });
    let user = vec![
        at_line(from("vpkg.virt", "X"), 1),
        at_line(module("vpkg.virt"), 2),
    ];
    let app = vec![
        module("reg.virt"),
        module("deep.virt"),
        module("late.virt"),
        module("plain.lost"),
    ];
    let files = [
        ("vpkg/__init__.py", installer()),
        ("vpkg/s_user.py", says(user, Vec::new())),
        (
            "reg/__init__.py",
            says(vec![module("reg.tools")], Vec::new()),
        ),
        ("reg/tools.py", installer()),
        ("deep/__init__.py", says(vec![module("deep.a")], Vec::new())),
        ("deep/a.py", says(vec![module("deep.b")], Vec::new())),
        ("deep/b.py", installer()),
        (
            "late/__init__.py",
            says(
                vec![standing(module("late.tools"), &[function])],
                Vec::new(),
            ),
        ),
        ("late/tools.py", installer()),
        ("plain/__init__.py", blank()),
        ("app.py", says(app, Vec::new())),
    ];

    let snapshot = linked(&files, &["."]);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let installed = |path: &str| -> BTreeMap<&str, bool> {
        fails_of(&graph, path)
            .into_iter()
            .map(|(name, fails)| {
                assert!(!fails.caught && !fails.in_a_module, "{name}: {fails:?}");
                (name, fails.installed)
            })
            .collect()
    };
    assert_eq!(
        installed("vpkg/s_user.py"),
        BTreeMap::from([("vpkg.virt", true), ("vpkg.virt.X", true)])
    );
    assert_eq!(writing(&graph, "vpkg/s_user.py"), Vec::<&str>::new());
    assert_eq!(
        installed("app.py"),
        BTreeMap::from([
            ("deep.virt", true),
            ("late.virt", false),
            ("plain.lost", false),
            ("reg.virt", true)
        ])
    );
    assert_eq!(writing(&graph, "app.py"), ["late.virt", "plain.lost"]);
}

/// A missing import written several times at one hop word keeps the least line of the statements that write it and are not caught, and the least of them all where each is caught.
///
/// Scenario: beside the regular package `pkg`, `app.py` writes `import pkg.mixed` on line 2 in a `try` clause whose handler names `ImportError`, and again on line 5 at the top; `import pkg.bare` on lines 4 and 3, at the top; and `import pkg.held` on lines 7 and 6, each in that `try` clause. On such a file, `CPython` 3.15.2 failed at line 5.
///
/// Expected behavior:
/// - `pkg.mixed` keeps line 5, where Python fails, and not line 2, whose failure is caught, and is not caught;
/// - `pkg.bare` keeps line 3, and `pkg.held`, caught, line 6.
#[test]
fn a_missing_import_keeps_the_least_line_of_the_statements_that_are_not_caught() {
    let attempt = [Within::Guard(Guard::Try(Clause::Try { finally: false }))];
    let tried = |name: &str, line: u32| standing(at_line(module(name), line), &attempt);
    let imports = vec![
        tried("pkg.mixed", 2),
        at_line(module("pkg.bare"), 4),
        at_line(module("pkg.bare"), 3),
        at_line(module("pkg.mixed"), 5),
        tried("pkg.held", 7),
        tried("pkg.held", 6),
    ];
    let mut app = says(imports, Vec::new());
    app.catching.push(Catching {
        clause: 0,
        catches: Catches::ImportError,
    });
    let files = [("pkg/__init__.py", blank()), ("app.py", app)];

    let snapshot = linked(&files, &["."]);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let file = graph.file("app.py").unwrap();
    let kept: BTreeMap<&str, (u32, bool)> = graph
        .missing_from(file)
        .map(|import| {
            let line = graph.missing_line(import).map_or(0, NonZeroU32::get);
            let caught = graph.missing_fails(import).unwrap().caught;
            (import.name, (line, caught))
        })
        .collect();
    let expected = BTreeMap::from([
        ("pkg.bare", (3, false)),
        ("pkg.held", (6, true)),
        ("pkg.mixed", (5, false)),
    ]);
    assert_eq!(kept, expected);
}

/// A missing import is kept as ignored where its missing part's file would stand, as `<part>.py` or `<part>/__init__.py` in the folder of the nearest package that the codebase holds, at a path that the repository's own ignore rules ignore; with the least such path, and the question asked of no other path.
///
/// Scenario: under the root `.`, the regular packages `pkg` and `pkg/sub`; `pkg/app.py` holds `import pkg.version`, `import pkg.sub.deep.x`, `from .six import x` and `import pkg.plain`. The rules ignore `pkg/version.py`, `pkg/sub/deep/__init__.py`, and both `pkg/six.py` and `pkg/six/__init__.py`; no path of `pkg.plain`'s.
///
/// Expected behavior:
/// - `pkg.version` is kept at `pkg/version.py`, `pkg.sub.deep.x` at `pkg/sub/deep/__init__.py`, and `pkg.six.x` at `pkg/six.py`, the least of its two; each at import, and its failure says it is ignored;
/// - `pkg.plain` is kept as no ignored one, and its failure says not;
/// - the rules are asked of the two paths of each of the four missing parts, and of no other path.
#[test]
fn a_missing_import_whose_file_would_stand_at_an_ignored_path_is_kept_with_the_least_such_path() {
    let imports = vec![
        module("pkg.version"),
        module("pkg.sub.deep.x"),
        from(".six", "x"),
        module("pkg.plain"),
    ];
    let facts = [blank(), blank(), says(imports, Vec::new())];
    let paths = ["pkg/__init__.py", "pkg/sub/__init__.py", "pkg/app.py"];
    let found = given(&["."]);
    let codebase = Codebase {
        files: paths
            .iter()
            .zip(&facts)
            .map(|(path, facts)| Written {
                path,
                kind: Kind::Source,
                facts,
            })
            .collect(),
        found: &found,
        lazy: LazyMode::Normal,
    };
    let ignoring = [
        "pkg/version.py",
        "pkg/sub/deep/__init__.py",
        "pkg/six.py",
        "pkg/six/__init__.py",
    ];
    let asked = std::cell::RefCell::new(Vec::new());
    let ignores = |path: &str| {
        asked.borrow_mut().push(path.to_owned());
        ignoring.contains(&path)
    };

    let builder = link_ignoring(&codebase, &ignores).unwrap();
    let kept = builder.ignored();
    let snapshot = builder.freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let kept_at = |name: &str, at: &str| Ignored {
        file: "pkg/app.py".to_owned(),
        name: name.to_owned(),
        loads: Loads::AtImport,
        at: at.to_owned(),
    };
    let expected = [
        kept_at("pkg.six.x", "pkg/six.py"),
        kept_at("pkg.sub.deep.x", "pkg/sub/deep/__init__.py"),
        kept_at("pkg.version", "pkg/version.py"),
    ];
    assert_eq!(kept, expected);
    let fails = fails_of(&graph, "pkg/app.py");
    let said: BTreeMap<&str, Certainty> = fails
        .iter()
        .map(|(name, fails)| (*name, fails.certainty))
        .collect();
    let expected = BTreeMap::from([
        ("pkg.plain", Certainty::Certain),
        ("pkg.six.x", Certainty::Possible),
        ("pkg.sub.deep.x", Certainty::Possible),
        ("pkg.version", Certainty::Possible),
    ]);
    assert_eq!(said, expected);
    let mut asked = asked.into_inner();
    asked.sort();
    let expected = [
        "pkg/plain.py",
        "pkg/plain/__init__.py",
        "pkg/six.py",
        "pkg/six/__init__.py",
        "pkg/sub/deep.py",
        "pkg/sub/deep/__init__.py",
        "pkg/version.py",
        "pkg/version/__init__.py",
    ];
    assert_eq!(asked, expected);
}
