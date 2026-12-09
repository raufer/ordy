// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of how each missing import fails: whether it is caught, and whether the part that gives nothing is looked up in a module, each against 2.60 or 2.61 of `docs/spec/graph.md`.

use std::collections::BTreeMap;
use std::num::NonZeroU32;

use crate::graph::Loads;
use crate::written::{Caught, Fails, Import, Raised};

use super::super::reading::{module, name, reading, relative};

/// Returns how each missing import of `app.py` fails, by its name, where
/// `files` and `app.py` are read with `imports`, each of `app.py`.
fn fails(files: &[&str], imports: &[Import]) -> BTreeMap<String, Fails> {
    let imports: Vec<(&str, Import)> = imports
        .iter()
        .map(|import| ("app.py", import.clone()))
        .collect();
    let files = [files, &["app.py"]].concat();
    let read = reading(&files, &imports);
    assert_eq!(read.missing_fails.len(), read.missing.len());
    read.missing_fails
        .into_iter()
        .map(|(missing, fails)| (missing.name, fails))
        .collect()
}

/// A missing import that is neither caught nor looked up in a module.
const DECIDED: Fails = Fails {
    caught: false,
    in_a_module: false,
    raised: Raised::ModuleNotFoundError,
};

/// A missing import that is caught, and looked up in no module.
const CAUGHT: Fails = Fails {
    caught: true,
    in_a_module: false,
    raised: Raised::ModuleNotFoundError,
};

/// A missing import that is neither caught nor looked up in a module, whose
/// failure raises a plain `ImportError`.
const PLAIN: Fails = Fails {
    raised: Raised::ImportError,
    ..DECIDED
};

/// A missing import that is looked up in a module, and not caught.
const IN_A_MODULE: Fails = Fails {
    caught: false,
    in_a_module: true,
    raised: Raised::ModuleNotFoundError,
};

/// A missing import is caught where each statement of its file that writes it at its hop word stands in a `try` clause that catches an import's failure.
///
/// Scenario: beside the regular package `pkg`, `app.py` imports `pkg.gone` caught; `pkg.lost` not caught; `pkg.twice` caught on its first line and not on its second; and `pkg.both` caught on its first line and on its second.
///
/// Expected behavior:
/// - `pkg.gone` and `pkg.both` are caught, and `pkg.lost` and `pkg.twice` are not;
/// - none is looked up in a module.
#[test]
fn a_missing_import_is_caught_where_each_statement_that_writes_it_is() {
    let second = NonZeroU32::MIN.saturating_add(1);
    let imports = [
        module("pkg.gone").caught(),
        module("pkg.lost"),
        module("pkg.twice").caught(),
        module("pkg.twice").on_line(second),
        module("pkg.both").caught(),
        module("pkg.both").caught().on_line(second),
    ];

    let fails = fails(&["pkg/__init__.py"], &imports);

    let expected = [
        ("pkg.both", CAUGHT),
        ("pkg.gone", CAUGHT),
        ("pkg.lost", DECIDED),
        ("pkg.twice", DECIDED),
    ];
    let expected: BTreeMap<String, Fails> = expected
        .map(|(name, fails)| (name.to_owned(), fails))
        .into();
    assert_eq!(fails, expected);
}

/// A missing import is looked up in a module where the part that gives nothing is asked of a module, and not where it is asked of a regular package, of a namespace package inside one, or where a level names nothing.
///
/// Scenario: under the regular package `pkg`, the module `pkg/mod.py` and the folder `pkg/ns` with no `__init__.py`; `app.py` imports `pkg.mod.gone`, standing later, `pkg.gone`, `pkg.ns.gone` and `from .. import x`, which names nothing from a module of one part.
///
/// Expected behavior:
/// - `pkg.mod.gone` is looked up in a module;
/// - `pkg.gone`, `pkg.ns.gone` and `..x` are not;
/// - none is caught, and `..x`, a level beyond the top, raises a plain `ImportError`.
#[test]
fn a_missing_import_is_looked_up_in_a_module_where_its_lacking_part_is_asked_of_one() {
    let imports = [
        Import::module("pkg.mod.gone", Loads::Later),
        module("pkg.gone"),
        module("pkg.ns.gone"),
        relative(2, "", "x"),
    ];

    let fails = fails(&["pkg/__init__.py", "pkg/mod.py", "pkg/ns/x.py"], &imports);

    let expected = [
        ("..x", PLAIN),
        ("pkg.gone", DECIDED),
        ("pkg.mod.gone", IN_A_MODULE),
        ("pkg.ns.gone", DECIDED),
    ];
    let expected: BTreeMap<String, Fails> = expected
        .map(|(name, fails)| (name.to_owned(), fails))
        .into();
    assert_eq!(fails, expected);
}

/// A clause of `ModuleNotFoundError` alone catches a missing import only where its failure raises that class, and a wider one catches every one.
///
/// Scenario: under the regular package `pkg`, with the folder `pkg/ns` that has no `__init__.py`, `app.py` writes, each under a handler of `ModuleNotFoundError` alone, `import pkg.gone`, `from pkg.ns import gone`, `from pkg.lost import x` and `from .. import y`; and under a handler of `ImportError`, `from pkg.ns import other`.
///
/// Expected behavior:
/// - `pkg.gone` and `pkg.lost.x` raise `ModuleNotFoundError`, a module asked for being found nowhere, and are caught;
/// - `pkg.ns.gone`, a name that the namespace package lacks, and `..y`, a level beyond the top, raise a plain `ImportError` and are not caught;
/// - `pkg.ns.other` raises a plain `ImportError`, and its wider handler catches it.
#[test]
fn a_clause_of_module_not_found_error_alone_catches_only_the_failures_that_raise_it() {
    let not_found = |import: Import| import.caught_as(Caught::ModuleNotFoundError);
    let imports = [
        not_found(module("pkg.gone")),
        not_found(name("pkg.ns", "gone")),
        not_found(name("pkg.lost", "x")),
        not_found(relative(2, "", "y")),
        name("pkg.ns", "other").caught(),
    ];

    let fails = fails(&["pkg/__init__.py", "pkg/ns/x.py"], &imports);

    let caught = |raised| Fails {
        caught: true,
        raised,
        ..DECIDED
    };
    let expected = [
        ("..y", PLAIN),
        ("pkg.gone", caught(Raised::ModuleNotFoundError)),
        ("pkg.lost.x", caught(Raised::ModuleNotFoundError)),
        ("pkg.ns.gone", PLAIN),
        ("pkg.ns.other", caught(Raised::ImportError)),
    ];
    let expected: BTreeMap<String, Fails> = expected
        .map(|(name, fails)| (name.to_owned(), fails))
        .into();
    assert_eq!(fails, expected);
}
