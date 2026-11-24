// SPDX-License-Identifier: MIT OR Apache-2.0
//! A file's list of lazy modules, read where its text decides it, and a run's lazy mode (2.6 of `docs/spec/graph.md`).

use std::num::NonZeroU32;

use facts::{Body, Change, Clause, Extent, Facts, Guard, Import, Names, Place, Within};

use super::super::IMPORT_STATEMENT;
use super::{Placed, from, linked, linked_under, loaded, module, says, standing, star};
use crate::{Certainty, Followed, Graph, Head, LazyMode, Loads, Point};

/// Returns the place at the start of the line `line`.
fn line(line: u32) -> Place {
    Place {
        line: NonZeroU32::new(line).unwrap(),
        column: NonZeroU32::MIN,
    }
}

/// Returns `import` with its statement on the line `at`.
fn on(at: u32, mut import: Placed<Import>) -> Placed<Import> {
    import.item.place = line(at);
    import
}

/// Returns a statement on the line `at` that changes the list of lazy
/// modules by `change`, with `names` as its string literals, every name
/// that it gives, in no guard.
fn lists(at: u32, change: Change, names: &[&str]) -> Names {
    Names {
        place: line(at),
        guards: Vec::new(),
        change,
        names: names.iter().map(|name| (*name).to_owned()).collect(),
        extent: Extent::Whole,
    }
}

/// Returns the hop words of the edges by an import statement that go
/// from `app.py` to `a.py`, where `app.py` holds `lists` and then, on its
/// line 9, `import a`.
fn hop_words(lists: Vec<Names>) -> Vec<Loads> {
    let mut app = says(vec![on(9, module("a"))], vec![]);
    app.lazy_modules = lists;
    let files = [("a.py", says(vec![], vec![])), ("app.py", app)];
    let snapshot = linked(&files, &["."]);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    loaded(&graph, "app.py")
        .into_iter()
        .map(|edge| edge.2)
        .collect()
}

/// An import of a module that its file's list of lazy modules holds, where the statement runs, loads later.
///
/// Scenario: under the top, `a.py`, `b.py`, `pkg/__init__.py` and `pkg/c.py` say nothing. `app.py` holds, line by line: `import a`; the list set to `a`, `pkg.c` and `b`; `import a`; `from pkg.c import x`; `from pkg import c`; `import b`, in a class body; the list extended by `pkg`; and `from pkg import c`. `pkg/d.py` holds the list set to `pkg.c`, then `from .c import x` and `from . import c`. The codebase is linked, frozen and opened.
///
/// Expected behavior:
/// - `app.py` loads `a.py` at import, by the statement before the list, and later, by the one after it;
/// - it loads `b.py` at import, since Python keeps an import in a class body eager;
/// - it loads `pkg/c.py` and, on the way, `pkg/__init__.py`, later by `from pkg.c import x`, whose module the list holds; at import by the first `from pkg import c`, whose module is `pkg`; and later by the second, once the list holds `pkg`;
/// - `pkg/d.py` loads `pkg/c.py` later by `from .c import x`, whose module is `pkg.c` from the top, and at import by `from . import c`, whose module is `pkg`.
#[test]
fn an_import_of_a_module_that_its_file_lists_as_lazy_loads_later() {
    let class = Within::Body(Body::Class { name: "C".into() });
    let mut app = says(
        vec![
            on(1, module("a")),
            on(3, module("a")),
            on(4, from("pkg.c", "x")),
            on(5, from("pkg", "c")),
            on(6, standing(module("b"), &[class])),
            on(8, from("pkg", "c")),
        ],
        vec![],
    );
    app.lazy_modules = vec![
        lists(2, Change::Sets, &["a", "pkg.c", "b"]),
        lists(7, Change::Extends, &["pkg"]),
    ];
    let mut d = says(vec![on(2, from(".c", "x")), on(3, from(".", "c"))], vec![]);
    d.lazy_modules = vec![lists(1, Change::Sets, &["pkg.c"])];
    let empty = || says(vec![], vec![]);
    let files = [
        ("a.py", empty()),
        ("app.py", app),
        ("b.py", empty()),
        ("pkg/__init__.py", empty()),
        ("pkg/c.py", empty()),
        ("pkg/d.py", d),
    ];

    let snapshot = linked(&files, &["."]);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let named = |path: &str, to: &str| -> Vec<Loads> {
        loaded(&graph, path)
            .into_iter()
            .filter(|edge| edge.0 == to && edge.3 == IMPORT_STATEMENT)
            .map(|edge| edge.2)
            .collect()
    };
    let both = [Loads::AtImport, Loads::Later];
    assert_eq!(named("app.py", "a.py"), both);
    assert_eq!(named("app.py", "b.py"), [Loads::AtImport]);
    assert_eq!(named("app.py", "pkg/c.py"), both);
    let on_the_way: Vec<Loads> = loaded(&graph, "app.py")
        .into_iter()
        .filter(|edge| edge.0 == "pkg/__init__.py")
        .map(|edge| edge.2)
        .collect();
    assert_eq!(on_the_way, both);
    assert_eq!(named("pkg/d.py", "pkg/c.py"), both);
}

/// A list of lazy modules is read only where the file's text decides it: where it only grows, in no guard.
///
/// Scenario: the members are 10 files `app.py`, each of which changes its list of lazy modules and then holds `import a`, with `a.py` beside it. Four decide that the list holds `a`: it is set to `a`; it is extended by `a`, with nothing before; it is set to `b` and then extended by `a`; and it is set to `a` joined to what is no literal, so that `a` is the one name that its facts hold, and they are not the whole of it. Six do not: the list is set to what is no literal at all, as a conditional is, whose facts hold no name; the list is set to `a` in a top-level `if`; set to `a` and then set to `a` again; set to `a`, and then `b` removed from it; set to `a` and then deleted; and set to `a` with another list's names joined to it, then a name popped from it.
///
/// Expected behavior:
/// - with each of the four, `app.py` loads `a.py` later;
/// - with each of the six, it loads `a.py` at import.
#[test]
fn a_list_of_lazy_modules_is_read_only_where_it_only_grows_in_no_guard() {
    let a = |at, change| lists(at, change, &["a"]);
    let mut guarded = a(1, Change::Sets);
    guarded.guards = vec![Guard::If];
    let mut popped = lists(2, Change::Removes, &[]);
    popped.extent = Extent::Partial;
    let mut joined = a(1, Change::Sets);
    joined.extent = Extent::Partial;
    let mut conditional = lists(1, Change::Sets, &[]);
    conditional.extent = Extent::Partial;
    let decided = [
        vec![a(1, Change::Sets)],
        vec![a(1, Change::Extends)],
        vec![lists(1, Change::Sets, &["b"]), a(2, Change::Extends)],
        vec![joined],
    ];
    let undecided = [
        vec![conditional],
        vec![guarded],
        vec![a(1, Change::Sets), a(2, Change::Sets)],
        vec![a(1, Change::Sets), lists(2, Change::Removes, &["b"])],
        vec![a(1, Change::Sets), lists(2, Change::Deletes, &[])],
        vec![a(1, Change::Sets), popped],
    ];

    for (member, lists) in decided.into_iter().enumerate() {
        assert_eq!(hop_words(lists), [Loads::Later], "member {member}");
    }
    for (member, lists) in undecided.into_iter().enumerate() {
        assert_eq!(hop_words(lists), [Loads::AtImport], "member {member}");
    }
}

/// Returns the files of a codebase whose `app.py` holds `import a`;
/// `import b`, in the `try` clause of a `try` statement; `from c import
/// *`; and `lazy import d`, its bound name used while the module loads.
fn eager_and_lazy() -> [(&'static str, Facts); 5] {
    let tried = Within::Guard(Guard::Try(Clause::Try { finally: false }));
    let mut used = module("d");
    used.item.lazy = true;
    used.item.used_while_loading = Some(line(9));
    let imports = vec![
        module("a"),
        standing(module("b"), &[tried]),
        star("c"),
        used,
    ];
    let empty = || says(vec![], vec![]);
    [
        ("a.py", empty()),
        ("app.py", says(imports, vec![])),
        ("b.py", empty()),
        ("c.py", empty()),
        ("d.py", empty()),
    ]
}

/// Under the lazy mode `all`, every import that stands at import loads later, save where Python keeps it eager.
///
/// Scenario: under the top, `a.py`, `b.py`, `c.py` and `d.py` say nothing, and `app.py` holds `import a`; `import b`, in the `try` clause of a `try` statement; `from c import *`; and `lazy import d`, its bound name used while the module loads. The codebase is linked twice: under the lazy mode `all`, and under the normal one.
///
/// Expected behavior:
/// - under `all`, `app.py` loads `a.py` later, and `b.py`, `c.py` and `d.py` at import;
/// - under the normal mode, it loads each of the four at import.
#[test]
fn under_the_lazy_mode_all_an_import_loads_later_save_where_python_keeps_it_eager() {
    let read = |mode| {
        let snapshot = linked_under(&eager_and_lazy(), &["."], mode);
        let graph: Graph<'_, Head> = Graph::of(&snapshot);
        let edges = loaded(&graph, "app.py");
        assert!(edges.iter().all(|edge| edge.1 == Certainty::Certain));
        edges
            .into_iter()
            .map(|edge| (edge.0.to_owned(), edge.2))
            .collect::<Vec<_>>()
    };

    let at_import = |path: &str| (path.to_owned(), Loads::AtImport);
    let all = [
        ("a.py".to_owned(), Loads::Later),
        at_import("b.py"),
        at_import("c.py"),
        at_import("d.py"),
    ];
    assert_eq!(read(LazyMode::All), all);
    let normal = ["a.py", "b.py", "c.py", "d.py"].map(at_import);
    assert_eq!(read(LazyMode::Normal), normal);
}

/// An import whose bound name is used while its module loads is read at import wherever its facts place the use: after the statement, or before it in a loop that holds the statement.
///
/// Scenario: the members are 3 codebases of `main.py` and `t.py`, where `t.py` holds `import main` on its line 1 and uses the name on line 2 while it loads. In the first, `main.py` holds `lazy import t` on its line 1, and its facts place a use of `t` while the module loads on line 2, as for a use in the body of a generator expression. In the second, read under the lazy mode `all`, `main.py` holds `import t` on line 3, in the body of a `for`, and its facts place the use on line 2, before the statement in that loop. In the third, `main.py` holds `lazy import t` on line 2, in the body of a `while`, and its facts place the use on line 1, in the loop's condition.
///
/// Expected behavior:
/// - in each, `main.py` loads `t.py` at import;
/// - in each, the two files are one component of the certain graph followed up to `at-import`, so the cycle that a run meets at import is kept.
#[test]
fn an_import_whose_name_is_used_while_its_module_loads_is_at_import_wherever_the_use_stands() {
    let written = |at: u32, used: u32, lazy: Option<()>, within: &[Within]| {
        let mut import = on(at, standing(module("t"), within));
        import.item.lazy = lazy.is_some();
        import.item.used_while_loading = Some(line(used));
        import
    };
    let members = [
        (written(1, 2, Some(()), &[]), LazyMode::Normal),
        (
            written(3, 2, None, &[Within::Guard(Guard::For)]),
            LazyMode::All,
        ),
        (
            written(2, 1, Some(()), &[Within::Guard(Guard::While)]),
            LazyMode::Normal,
        ),
    ];

    for (member, (import, mode)) in members.into_iter().enumerate() {
        let mut back = on(1, module("main"));
        back.item.used_while_loading = Some(line(2));
        let files = [
            ("main.py", says(vec![import], vec![])),
            ("t.py", says(vec![back], vec![])),
        ];
        let snapshot = linked_under(&files, &["."], mode);
        let graph: Graph<'_, Head> = Graph::of(&snapshot);

        let hop_words: Vec<Loads> = loaded(&graph, "main.py")
            .into_iter()
            .map(|edge| edge.2)
            .collect();
        assert_eq!(hop_words, [Loads::AtImport], "member {member}");
        let at_import = graph.view(Certainty::Certain, &Followed::up_to(Point::AtImport));
        let sizes: Vec<usize> = at_import.components().iter().map(<[_]>::len).collect();
        assert_eq!(sizes, [2], "member {member}");
    }
}
