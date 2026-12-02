// SPDX-License-Identifier: MIT OR Apache-2.0
//! The one edge that is possible: `from p import n` to the file of `p.n`, where the file of `p` may make the name `n` and never load that file (2.24 of `docs/spec/graph.md`).

use facts::{Body, Definition, Guard, Import, Imported, Within};

use super::{
    Placed, defines, from, imports, linked, loaded, module, on_line, says, standing, star,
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
/// `imports` and `definitions`, in that order; `other.py` stands beside
/// them.
fn of_both(
    imports: Vec<Placed<Import>>,
    definitions: Vec<Placed<Definition>>,
) -> (Certainty, Certainty) {
    let files = [
        ("other.py", says(vec![], vec![])),
        ("pkg/__init__.py", says(imports, definitions)),
        ("pkg/core.py", says(vec![], vec![])),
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
/// - with the third and with the fourth, it is certain.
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
    assert_eq!(fails_closed, Certainty::Certain);
}
