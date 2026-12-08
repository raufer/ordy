// SPDX-License-Identifier: MIT OR Apache-2.0
//! The one edge that is possible: `from p import n` to the file of `p.n`, where the file of `p` may make the name `n` and never load that file (2.24 of `docs/spec/graph.md`).

use facts::{Body, Definition, Guard, Import, Imported, Within};

use super::super::IMPORT_STATEMENT;
use super::{
    Placed, defines, from, imports, lacks, linked, loaded, module, on_line, origin, outside, says,
    standing, star, sure,
};
use crate::{Certainty, Graph, Head};

/// Returns the certainty of the edge by which `from pkg import core`,
/// written in `user.py`, names `pkg/core.py`, where `pkg/__init__.py`
/// holds `imports` and `definitions`.
fn certainty(imports: Vec<Placed<Import>>, definitions: Vec<Placed<Definition>>) -> Certainty {
    let files = [
        ("other.py", says(vec![], vec![])),
        ("pkg/__init__.py", says(imports, definitions)),
        ("pkg/core.py", says(vec![], vec![])),
        ("user.py", says(vec![from("pkg", "core")], vec![])),
    ];
    let snapshot = linked(&files, &["."]);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let edges = loaded(&graph, "user.py");
    let named = edges.iter().find(|edge| edge.0 == "pkg/core.py").unwrap();
    named.1
}

/// Returns `import other as core`.
fn aliased() -> Placed<Import> {
    imports(Imported::Module {
        module: "other".to_owned(),
        alias: Some("core".to_owned()),
    })
}

/// The edge of `from pkg import core` to the module is possible where the package's file makes the name without loading the module.
///
/// Scenario: `user.py` holds `from pkg import core`, and the codebase holds `pkg/core.py`. The members are 9 files `pkg/__init__.py`, each of which makes the name `core` at its top level and loads `pkg/core.py` by no statement that stands at import: an assignment of `core` at the top level, and one in a top-level `if`; `from other import core`, at the top level and in a top-level `if`; `import other as core`; `from other import *`; an assignment of `__getattr__`; an assignment of `core` beside a `from . import core` that stands in a function; and an assignment of `core` beside a `lazy from . import core` whose name is not used.
///
/// Expected behavior:
/// - with each, the edge from `user.py` to `pkg/core.py` is possible.
#[test]
fn the_edge_to_the_module_is_possible_where_the_package_s_file_makes_the_name() {
    let function = Within::Body(Body::Function { name: "f".into() });
    let guarded = Within::Guard(Guard::If);
    let mut lazy = from(".", "core");
    lazy.item.lazy = true;
    let members = [
        (vec![], vec![defines("core", &[])]),
        (
            vec![],
            vec![defines("core", std::slice::from_ref(&guarded))],
        ),
        (vec![from("other", "core")], vec![]),
        (vec![standing(from("other", "core"), &[guarded])], vec![]),
        (vec![aliased()], vec![]),
        (vec![star("other")], vec![]),
        (vec![], vec![defines("__getattr__", &[])]),
        (
            vec![standing(from(".", "core"), &[function])],
            vec![defines("core", &[])],
        ),
        (vec![lazy], vec![defines("core", &[])]),
    ];

    for (member, (imports, definitions)) in members.into_iter().enumerate() {
        let found = certainty(imports, definitions);
        assert_eq!(found, Certainty::Possible, "member {member}");
    }
}

/// The edge of `from pkg import core` to the module is certain where the package's file makes no such name, or loads the module at import.
///
/// Scenario: `user.py` holds `from pkg import core`, and the codebase holds `pkg/core.py`. The members are 12 files `pkg/__init__.py`. Six make no name `core` at their top level: one that says nothing; an assignment of another name; an assignment of `core` in a function, in a class body, and in the body of an `if TYPE_CHECKING:`; and `from other import core` and `from other import *` in the body of an `if TYPE_CHECKING:`. One binds `core` by an import that names the module, and loads it later: a `lazy from . import core` whose name is not used. Four load the module by a statement at import: `from . import core`; `from .core import thing`; `import pkg.core`; and an assignment of `core` beside `from . import core`.
///
/// Expected behavior:
/// - with each, the edge from `user.py` to `pkg/core.py` is certain.
#[test]
fn the_edge_to_the_module_is_certain_where_the_package_s_file_makes_no_name_or_loads_it() {
    let function = Within::Body(Body::Function { name: "f".into() });
    let class = Within::Body(Body::Class { name: "C".into() });
    let checking = Within::Guard(Guard::TypeChecking);
    let checked = std::slice::from_ref(&checking);
    let mut lazy = from(".", "core");
    lazy.item.lazy = true;
    let members = [
        (vec![], vec![]),
        (vec![], vec![defines("other", &[])]),
        (vec![], vec![defines("core", &[function])]),
        (vec![], vec![defines("core", &[class])]),
        (vec![], vec![defines("core", checked)]),
        (vec![standing(from("other", "core"), checked)], vec![]),
        (vec![standing(star("other"), checked)], vec![]),
        (vec![lazy], vec![]),
        (vec![from(".", "core")], vec![]),
        (vec![from(".core", "thing")], vec![]),
        (vec![module("pkg.core")], vec![]),
        (vec![from(".", "core")], vec![defines("core", &[])]),
    ];

    for (member, (imports, definitions)) in members.into_iter().enumerate() {
        let found = certainty(imports, definitions);
        assert_eq!(found, Certainty::Certain, "member {member}");
    }
}

/// Returns how sure the edges to `pkg/core.py` are, of `user.py`, which
/// holds `from pkg import core`, and of `pkg/__init__.py`, which holds
/// `imports` and `definitions`, in that order; `other.py` and `pkg/d.py`
/// stand beside them.
fn of_both(
    imports: Vec<Placed<Import>>,
    definitions: Vec<Placed<Definition>>,
) -> (Certainty, Certainty) {
    let files = [
        ("other.py", says(vec![], vec![])),
        ("pkg/__init__.py", says(imports, definitions)),
        ("pkg/core.py", says(vec![], vec![])),
        ("pkg/d.py", says(vec![], vec![])),
        ("user.py", says(vec![from("pkg", "core")], vec![])),
    ];
    let snapshot = linked(&files, &["."]);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let to_core = |path: &str| {
        let edges = loaded(&graph, path);
        edges.iter().find(|edge| edge.0 == "pkg/core.py").unwrap().1
    };
    (to_core("user.py"), to_core("pkg/__init__.py"))
}

/// A `from` statement of the package's own file that names the module loads it only where the file has not made the name by that statement's line.
///
/// Scenario: `user.py` holds `from pkg import core`, beside `pkg/core.py` and `other.py`, which binds `core`. The members are 13 files `pkg/__init__.py` of two lines. In eight the name is made first: `core = 1`, then `from . import core`; `from other import core`, then `from . import core`; `core = 1`, then `from pkg import core`; a function `__getattr__`, then `from . import core`; `from other import *`, then `from . import core`; `core = 1; from . import core` on one line; `lazy from other import core`, then `from . import core`; and `core = 1`, then `from . import core as z`. In five the module is loaded first, or whatever is bound: `from . import core`, then `core = 1`; `from . import core`, then `from other import core`; `from . import core`, then a function `__getattr__`; `from . import core`, then `from other import *`; and `core = 1`, then `import pkg.core`. `CPython` 3.15, asked with `user.py` on the one order, holds `pkg/core.py` among its modules after none of the first eight, where `__getattr__` answers for every name, and after each of the five.
///
/// Expected behavior:
/// - with each of the first eight, the edge from `user.py` to `pkg/core.py` is possible, and so is the edge from `pkg/__init__.py` to it: the statement of the package's file finds the name on the module and loads nothing;
/// - with each of the five, both edges are certain.
#[test]
fn a_from_statement_of_the_package_s_file_loads_the_module_only_where_the_name_is_not_made_first() {
    let above = |name: &str| vec![on_line(defines(name, &[]), 1)];
    let own = || from(".", "core");
    let under = |import: Placed<Import>| on_line(import, 2);
    let mut lazy = from("other", "core");
    lazy.item.lazy = true;
    let renamed = imports(Imported::Name {
        origin: facts::Origin::Relative {
            level: std::num::NonZeroU32::MIN,
            module: None,
        },
        name: "core".to_owned(),
        alias: Some("z".to_owned()),
    });
    let made_first = [
        (vec![under(own())], above("core")),
        (vec![from("other", "core"), under(own())], vec![]),
        (vec![under(from("pkg", "core"))], above("core")),
        (vec![under(own())], above("__getattr__")),
        (vec![star("other"), under(own())], vec![]),
        (vec![own()], above("core")),
        (vec![lazy, under(own())], vec![]),
        (vec![under(renamed)], above("core")),
    ];
    let loaded_first = [
        (vec![own()], vec![defines("core", &[])]),
        (vec![own(), under(from("other", "core"))], vec![]),
        (vec![own()], vec![defines("__getattr__", &[])]),
        (vec![own(), under(star("other"))], vec![]),
        (vec![under(module("pkg.core"))], above("core")),
    ];

    for (member, (imports, definitions)) in made_first.into_iter().enumerate() {
        let found = of_both(imports, definitions);
        let possible = (Certainty::Possible, Certainty::Possible);
        assert_eq!(found, possible, "made first, member {member}");
    }
    for (member, (imports, definitions)) in loaded_first.into_iter().enumerate() {
        let found = of_both(imports, definitions);
        let certain = (Certainty::Certain, Certainty::Certain);
        assert_eq!(found, certain, "loaded first, member {member}");
    }
}

/// An import of the package's file that binds the name is read by what it names: one that names nothing, or another file, makes the name, and one that names the module, or a statement under it that loads the module, leaves the edge certain.
///
/// Scenario: `user.py` holds `from pkg import core`, beside `pkg/core.py` and `other.py`, which binds `core`. The members are 4 files `pkg/__init__.py`: one that holds `from ... import core`, whose level leaves no part of its package; one that holds `lazy from . import core` and under it `from other import core`; one that holds `from other import core` and under it `import pkg.core`; and one that holds `lazy from pkg.core.zz import core`, a missing import that loads `pkg/core.py` on the way. Asked with `user.py`, `CPython` 3.15.2 held `pkg/core.py` among its modules after the first, where the statement stands in a `try`, after the third, and after the fourth, where the statement of `user.py` raised for `pkg.core.zz`; and not after the second.
///
/// Expected behavior:
/// - with the first, the edge from `user.py` to `pkg/core.py` is possible: 2.24 reads an import that names no file as one that names another file than the module, wider than the run in which a `try` holds it;
/// - with the second, it is possible: the lazy import names the module and loads nothing, and the import under it binds the name from elsewhere;
/// - with the third, it is certain;
/// - with the fourth, it is possible: the lazy import writes a missing import and names no file (2.27), so it makes the name, as the first does, and loads `pkg/core.py` only where its name is first used: wider than the run, in which the statement of `user.py` used it.
#[test]
fn an_import_of_the_package_s_file_that_binds_the_name_is_read_by_what_it_names() {
    let lazy = |module: &str| {
        let mut lazy = from(module, "core");
        lazy.item.lazy = true;
        lazy
    };
    let under = |import: Placed<Import>| on_line(import, 2);

    let names_nothing = certainty(vec![from("...", "core")], vec![]);
    let elsewhere = vec![lazy("."), under(from("other", "core"))];
    let lazy_then_elsewhere = certainty(elsewhere, vec![]);
    let loaded = vec![from("other", "core"), under(module("pkg.core"))];
    let elsewhere_then_loaded = certainty(loaded, vec![]);
    let fails_closed = certainty(vec![lazy("pkg.core.zz")], vec![]);

    assert_eq!(names_nothing, Certainty::Possible);
    assert_eq!(lazy_then_elsewhere, Certainty::Possible);
    assert_eq!(elsewhere_then_loaded, Certainty::Certain);
    assert_eq!(fails_closed, Certainty::Possible);
}

/// Returns `from <module> import <name> as <alias>`.
fn renamed(module: &str, name: &str, alias: &str) -> Placed<Import> {
    imports(Imported::Name {
        origin: origin(module),
        name: name.to_owned(),
        alias: Some(alias.to_owned()),
    })
}

/// An import that binds `__getattr__` makes every name, as a definition of that function does: lazy or not, under another name or its own, and by its line.
///
/// Scenario: `user.py` holds `from pkg import core`, beside `pkg/core.py` and `other.py`, which binds `core` and defines a `__getattr__` that answers for every name, bound as `h` too. The members are 5 files `pkg/__init__.py`: one that holds `from other import __getattr__` alone; three that hold `from . import core` under an import that binds `__getattr__`, which is `from other import __getattr__`, `from other import h as __getattr__` and `lazy from other import __getattr__`; and one that holds `from . import core` above `from other import __getattr__`. Asked with `user.py` on each, `CPython` 3.15.2 held `pkg/core.py` among its modules with the fifth alone.
///
/// Expected behavior:
/// - with the first, the edge from `user.py` to `pkg/core.py` is possible;
/// - with each of the three, that edge is possible, and so is the edge from `pkg/__init__.py` to `pkg/core.py`;
/// - with the fifth, both edges are certain.
#[test]
fn an_import_that_binds_getattr_makes_every_name_as_a_definition_of_it_does() {
    let own = || from(".", "core");
    let answers = || from("other", "__getattr__");
    let under = |import: Placed<Import>| on_line(import, 2);
    let mut lazy = answers();
    lazy.item.lazy = true;
    let possible = (Certainty::Possible, Certainty::Possible);

    let alone = certainty(vec![answers()], vec![]);
    let above = of_both(vec![answers(), under(own())], vec![]);
    let as_h = renamed("other", "h", "__getattr__");
    let renamed_above = of_both(vec![as_h, under(own())], vec![]);
    let lazy_above = of_both(vec![lazy, under(own())], vec![]);
    let below = of_both(vec![own(), under(answers())], vec![]);

    assert_eq!(alone, Certainty::Possible);
    assert_eq!(above, possible);
    assert_eq!(renamed_above, possible);
    assert_eq!(lazy_above, possible);
    assert_eq!(below, (Certainty::Certain, Certainty::Certain));
}

/// A name is made from the first line that binds it, and what binds it on the line of the `from` statement itself is read as standing before that statement.
///
/// Scenario: `user.py` holds `from pkg import core`, beside `pkg/core.py`, `pkg/d.py` and `other.py`, which binds `core` and a `__getattr__`. The members are 7 files `pkg/__init__.py`. Three bind the name above the statement and again under it: `core = 1`, `from . import core`, `core = 2` on three lines, its two assignments given to linking in that order and in the other; and `from other import *`, `from . import core`, `from other import *`. Three hold the statement and a binder on one line: `core = 1; from . import core`, `from other import core; from . import core` and `from other import __getattr__; from . import core`. The seventh binds the name in the statement's own list: `from . import d as core, core`. Asked with `user.py` on each, `CPython` 3.15.2 held `pkg/core.py` among its modules with the seventh alone: a `from` statement imports every name of its list before it binds one of them.
///
/// Expected behavior:
/// - with each of the first six, the edge from `user.py` to `pkg/core.py` is possible, and so is the edge from `pkg/__init__.py` to it;
/// - with the seventh, both edges are possible where Python loads the module: 2.24 reads a name that another import binds on the statement's line as made by that line, and section 5 of the page says so of a statement's own list.
#[test]
fn a_name_is_made_from_its_first_line_and_a_binder_on_the_statement_s_line_stands_before_it() {
    let own = || from(".", "core");
    let assigned = |line: u32| on_line(defines("core", &[]), line);
    let starred = |line: u32| on_line(star("other"), line);
    let members = [
        (vec![on_line(own(), 2)], vec![assigned(1), assigned(3)]),
        (vec![on_line(own(), 2)], vec![assigned(3), assigned(1)]),
        (vec![starred(3), on_line(own(), 2), starred(1)], vec![]),
        (vec![own()], vec![assigned(1)]),
        (vec![from("other", "core"), own()], vec![]),
        (vec![from("other", "__getattr__"), own()], vec![]),
        (vec![renamed(".", "d", "core"), own()], vec![]),
    ];

    for (member, (imports, definitions)) in members.into_iter().enumerate() {
        let found = of_both(imports, definitions);
        let possible = (Certainty::Possible, Certainty::Possible);
        assert_eq!(found, possible, "member {member}");
    }
}

/// An import that binds `__getattr__` in the `__init__.py` of a package that extends its path makes the name that the package lacks: `from ns import c` names that file, and no external package.
///
/// Scenario: under the top, `ns/__init__.py` binds `__path__` and holds `from ._g import __getattr__`; `ns/_g.py` defines a `__getattr__` that answers for every name; and `u.py` holds `from ns import c`. The name `ns.c` gives nothing, and a folder outside the codebase may hold it. Asked with `u.py`, `CPython` 3.15.2 ran `ns/__init__.py` and raised nothing; with the import taken out of that file it raised an `ImportError` for the name `c`.
///
/// Expected behavior:
/// - the one edge of `u.py` goes to `ns/__init__.py`, certain, by its import statement;
/// - the graph holds no external package and `u.py` writes no missing import.
#[test]
fn a_getattr_that_an_extending_package_s_file_imports_names_that_file() {
    let init = says(
        vec![on_line(from("._g", "__getattr__"), 2)],
        vec![defines("__path__", &[])],
    );
    let files = [
        ("ns/__init__.py", init),
        ("ns/_g.py", says(vec![], vec![defines("__getattr__", &[])])),
        ("u.py", says(vec![from("ns", "c")], vec![])),
    ];

    let snapshot = linked(&files, &["."]);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let edges = loaded(&graph, "u.py");
    assert_eq!(edges, [sure("ns/__init__.py", IMPORT_STATEMENT)]);
    assert_eq!(outside(&graph), Vec::<&str>::new());
    assert_eq!(lacks(&graph, "u.py"), Vec::<&str>::new());
}
