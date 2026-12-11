// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a file's calls that name modules load, by hand: a call that lists the modules of a package, one that imports a module whose name is of one part, the module of `patch`'s target and of `resolve_name`'s name, an open value; and the calls whose names a file does not work out (2.83 to 2.86 of `docs/spec/graph.md`).

use std::num::NonZeroU32;

use facts::{Anchor, Call, Callee, Import, Imported, Values};

use super::{Owned, at, edge, edges_of, known, nothing, open, pragma};
use crate::{Certainty, Loads, Unresolved, unresolved};

/// Returns a possible edge at import by `label` to `to`, on `line`.
fn possible(to: &str, label: &str, line: u32) -> Owned {
    edge(to, label, Certainty::Possible, Loads::AtImport, line)
}

/// Returns a call of `callee`, written `written`, at the top level from
/// the first of `lines` to the last, of `value` after `start`.
fn call(
    callee: Callee,
    written: &str,
    start: Option<Anchor>,
    value: Values,
    lines: (u32, u32),
) -> Call {
    Call {
        callee,
        called: Some(written.to_owned()),
        start,
        value,
        place: at(lines.0),
        last: NonZeroU32::new(lines.1).unwrap(),
        within: None,
    }
}

/// A call that lists the modules of a package gives a possible edge, by `discovery`, to the package and to every file under it, from its prefix or from the anchor that its path gives.
///
/// Scenario: `app.py` imports `pkg.plugins` as `plugins` and calls on line 3 `walk_packages(plugins.__path__)`, read as the import's anchor followed by `.`, and on line 4 `iter_modules(path, "pkg.models.")`, beside the files of `FILES`; the edges from `app.py` are read.
///
/// Expected behavior:
/// - from line 3: an edge by `discovery` to `pkg/plugins/__init__.py` and to each of the three files under it, and to `pkg/__init__.py` on the way;
/// - from line 4: an edge by `discovery` to `pkg/models.py`, the module that the prefix names, under which no file stands;
/// - beside the edges of the import statement on line 1.
#[test]
fn a_listing_call_gives_edges_to_every_file_under_the_package_that_its_names_start_with() {
    let mut app = nothing();
    app.imports = vec![Import {
        imported: Imported::Module {
            module: "pkg.plugins".to_owned(),
            alias: Some("plugins".to_owned()),
        },
        place: at(1),
        within: None,
        lazy: false,
        used_while_loading: None,
    }];
    app.calls = vec![
        call(
            Callee::WalkPackages,
            "pkgutil.walk_packages",
            Some(Anchor::Imported(0)),
            known(&["."]),
            (3, 3),
        ),
        call(
            Callee::IterModules,
            "pkgutil.iter_modules",
            None,
            known(&["pkg.models."]),
            (4, 4),
        ),
    ];

    let edges = edges_of(&app, &[], "app.py");

    let discovered: Vec<&Owned> = edges.iter().filter(|edge| edge.1 == "discovery").collect();
    assert_eq!(
        discovered,
        [
            &possible("pkg/__init__.py", "discovery", 3),
            &possible("pkg/models.py", "discovery", 4),
            &possible("pkg/plugins/__init__.py", "discovery", 3),
            &possible("pkg/plugins/a.py", "discovery", 3),
            &possible("pkg/plugins/deep/__init__.py", "discovery", 3),
            &possible("pkg/plugins/deep/b.py", "discovery", 3),
        ]
    );
}

/// A call that imports a module gives a possible edge by `string` to the file of each name that its value may be, a name of one part among them; `patch` to the module of its target, and `resolve_name` to the module before its `:`; an open value to every file under the package that its start names.
///
/// Scenario: `app.py` calls on line 2 `import_module("other")`, on line 3 `patch("pkg.models.Thing")`, on line 4 `resolve_name("pkg.plugins.a:run")` and on line 5 `import_module` of an open value starting with `pkg.plugins.deep.`; the edges from `app.py` are read.
///
/// Expected behavior:
/// - by `string`, possible and at import: to `other.py` from line 2; to `pkg/models.py` and `pkg/__init__.py` from line 3; to `pkg/plugins/a.py` and `pkg/plugins/__init__.py` from line 4; to `pkg/plugins/deep/__init__.py` and `pkg/plugins/deep/b.py` from line 5;
/// - no other edge.
#[test]
fn an_importing_call_gives_edges_to_the_files_that_its_names_give() {
    let mut app = nothing();
    app.calls = vec![
        call(
            Callee::ImportModule,
            "import_module",
            None,
            known(&["other"]),
            (2, 2),
        ),
        call(
            Callee::Patch,
            "patch",
            None,
            known(&["pkg.models.Thing"]),
            (3, 3),
        ),
        call(
            Callee::ResolveName,
            "resolve_name",
            None,
            known(&["pkg.plugins.a:run"]),
            (4, 4),
        ),
        call(
            Callee::ImportModule,
            "import_module",
            None,
            open("pkg.plugins.deep."),
            (5, 5),
        ),
    ];

    let edges = edges_of(&app, &[], "app.py");

    let mut expected = vec![
        possible("other.py", "string", 2),
        possible("pkg/__init__.py", "string", 3),
        possible("pkg/models.py", "string", 3),
        possible("pkg/plugins/__init__.py", "string", 4),
        possible("pkg/plugins/a.py", "string", 4),
        possible("pkg/plugins/deep/__init__.py", "string", 5),
        possible("pkg/plugins/deep/b.py", "string", 5),
    ];
    expected.sort_unstable();
    assert_eq!(edges, expected);
}

/// A call that loads a module whose name the file does not work out is unresolved, unless a declaration of loads stands on a line that it is written on; `iter_modules` imports nothing, and a value after an anchor or with a dotted start is worked out.
///
/// Scenario: a file calls `importlib.import_module` of any string on line 2; `walk_packages` of any string on line 3; `iter_modules` of any string on line 4; `find_spec` of an open value starting with `plug` on line 5; `import_module` of `.sub`, relative, on line 6; `import_module` of any string from line 7 to line 9, with `# ordy: loads(pkg.a)` on line 8; `import_module` of any string after `__name__` on line 10; and `import_module` of an open value starting with `pkg.` on line 11.
///
/// Expected behavior:
/// - the calls of lines 2, 3, 5 and 6 are unresolved, each by what is called and its line, in order;
/// - the others are not.
#[test]
fn a_call_whose_name_is_not_worked_out_is_unresolved_unless_a_declaration_says_what_it_loads() {
    let any = || open("");
    let mut facts = nothing();
    facts.calls = vec![
        call(
            Callee::ImportModule,
            "importlib.import_module",
            None,
            any(),
            (2, 2),
        ),
        call(
            Callee::WalkPackages,
            "pkgutil.walk_packages",
            None,
            any(),
            (3, 3),
        ),
        call(
            Callee::IterModules,
            "pkgutil.iter_modules",
            None,
            any(),
            (4, 4),
        ),
        call(Callee::FindSpec, "find_spec", None, open("plug"), (5, 5)),
        call(
            Callee::ImportModule,
            "import_module",
            None,
            known(&[".sub"]),
            (6, 6),
        ),
        call(Callee::ImportModule, "import_module", None, any(), (7, 9)),
        call(
            Callee::ImportModule,
            "import_module",
            Some(Anchor::Module),
            any(),
            (10, 10),
        ),
        call(
            Callee::ImportModule,
            "import_module",
            None,
            open("pkg."),
            (11, 11),
        ),
    ];
    facts.pragmas = vec![pragma("ordy", "loads", &["pkg.a"], 8)];

    let found = unresolved(&facts);

    let at = |called: &str, line: u32| Unresolved {
        called: called.to_owned(),
        line: NonZeroU32::new(line).unwrap(),
    };
    assert_eq!(
        found,
        [
            at("importlib.import_module", 2),
            at("pkgutil.walk_packages", 3),
            at("find_spec", 5),
            at("import_module", 6),
        ]
    );
}
