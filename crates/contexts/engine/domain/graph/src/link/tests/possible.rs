// SPDX-License-Identifier: MIT OR Apache-2.0
//! The one edge that is possible: `from p import n` to the file of `p.n`, where the file of `p` may make the name `n` and never load that file (2.24 of `docs/spec/graph.md`).

use facts::{Body, Definition, Guard, Import, Imported, Within};

use super::{Placed, defines, from, imports, linked, loaded, module, says, standing, star};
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
