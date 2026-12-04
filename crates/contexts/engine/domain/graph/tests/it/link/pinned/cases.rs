// SPDX-License-Identifier: MIT OR Apache-2.0
//! The cases of the pin written by hand, each for a reading of linking that no drawn codebase meets.

use std::num::NonZeroU32;

use facts::{
    Defined, Definition, Enclosure, Facts, Guard, Import, Imported, Origin, Place, Within,
};
use model::recorded::Text;
use ordy_graph::{LazyMode, StatedRoot, States};

use super::Input;
use crate::recorded::facts_of;

/// Returns the facts of a file that holds `imports`, each at the top level
/// on a line of its own from the first, and `defined`, each a name with
/// what defines it and whether it stands under `if TYPE_CHECKING:`.
fn holding(imports: &[Imported], defined: &[(Defined, &str, bool)]) -> Facts {
    let mut facts = facts_of(&Text::Nothing);
    for (line, imported) in (0..).zip(imports) {
        facts.imports.push(Import {
            imported: imported.clone(),
            place: Place {
                line: NonZeroU32::MIN.saturating_add(line),
                column: NonZeroU32::MIN,
            },
            within: None,
            lazy: false,
            used_while_loading: None,
        });
    }
    for (defined, name, checking) in defined {
        let within = u32::try_from(facts.enclosures.len())
            .ok()
            .filter(|_| *checking);
        if *checking {
            facts.enclosures.push(Enclosure {
                within: Within::Guard(Guard::TypeChecking),
                inside: None,
            });
        }
        facts.definitions.push(Definition {
            defined: *defined,
            name: (*name).to_owned(),
            place: Place {
                line: NonZeroU32::MIN,
                column: NonZeroU32::MIN,
            },
            within,
        });
    }
    facts
}

/// Returns `import <module>`.
fn module(module: &str) -> Imported {
    Imported::Module {
        module: module.to_owned(),
        alias: None,
    }
}

/// Returns `from <module> import <name>`.
fn from(module: &str, name: &str) -> Imported {
    Imported::Name {
        origin: Origin::Absolute {
            module: module.to_owned(),
        },
        name: name.to_owned(),
        alias: None,
    }
}

/// Returns the input of the files `files`, by their paths with their facts, under the roots `given`, or of the projects `projects` where none is given.
fn case(files: Vec<(&str, Facts)>, given: &[&str], projects: Vec<(&str, States)>) -> Input {
    Input {
        paths: files.iter().map(|(path, _)| (*path).to_owned()).collect(),
        facts: files.into_iter().map(|(_, facts)| facts).collect(),
        given: given.iter().map(|root| (*root).to_owned()).collect(),
        projects: projects
            .into_iter()
            .map(|(folder, states)| (folder.to_owned(), states))
            .collect(),
        lazy: LazyMode::Normal,
    }
}

/// Returns the cases written by hand of names, each for a reading that no
/// drawn codebase meets: a package's file that defines `__path__` by a
/// function, beside a portion of its package under another root; names that
/// a package's file defines under `if TYPE_CHECKING:` alone, imported from
/// it; and `pkg.__init__` imported as a module and as a name, beside a
/// folder `__init__`.
fn of_names() -> Vec<Input> {
    let none = || holding(&[], &[]);
    vec![
        case(
            vec![
                (
                    "a/pkg/__init__.py",
                    holding(&[], &[(Defined::Function, "__path__", false)]),
                ),
                ("b/pkg/sub.py", none()),
                ("a/main.py", holding(&[module("pkg.sub")], &[])),
            ],
            &["a", "b"],
            Vec::new(),
        ),
        case(
            vec![
                (
                    "a/pkg/__init__.py",
                    holding(
                        &[],
                        &[
                            (Defined::Assignment, "thing", true),
                            (Defined::Function, "other", true),
                        ],
                    ),
                ),
                ("a/pkg/thing.py", none()),
                ("b/pkg/other.py", none()),
                (
                    "a/main.py",
                    holding(&[from("pkg", "thing"), from("pkg", "other")], &[]),
                ),
            ],
            &["a", "b"],
            Vec::new(),
        ),
        case(
            vec![
                ("pkg/__init__.py", none()),
                ("pkg/__init__/x.py", none()),
                (
                    "main.py",
                    holding(
                        &[
                            module("pkg.__init__"),
                            from("pkg", "__init__"),
                            module("pkg.__init__.x"),
                        ],
                        &[],
                    ),
                ),
            ],
            &["."],
            Vec::new(),
        ),
    ]
}

/// Returns the cases written by hand of roots, each for a reading that no
/// drawn codebase meets: projects inside projects, a `src` folder in the
/// innermost; a root judged by a file; and a root that two projects give.
fn of_roots() -> Vec<Input> {
    let none = || holding(&[], &[]);
    vec![
        case(
            vec![
                ("lib/inner/src/pkg/__init__.py", none()),
                ("lib/inner/src/pkg/m.py", holding(&[module("pkg")], &[])),
                ("lib/x.py", holding(&[module("pkg.m")], &[])),
                ("main.py", holding(&[module("x"), module("pkg.m")], &[])),
            ],
            &[],
            vec![
                (".", States::Nothing),
                ("lib", States::Nothing),
                ("lib/inner", States::Nothing),
            ],
        ),
        case(
            vec![
                ("src/app.py", holding(&[module("x")], &[])),
                ("x.py", none()),
            ],
            &[],
            vec![(
                ".",
                States::Roots(
                    StatedRoot::judged_by("src", "src/app.py")
                        .into_iter()
                        .collect(),
                ),
            )],
        ),
        case(
            vec![
                ("lib/a.py", holding(&[module("b")], &[])),
                ("lib/b.py", none()),
            ],
            &[],
            vec![
                (".", States::Roots(vec![StatedRoot::itself("lib")])),
                ("lib", States::Nothing),
            ],
        ),
    ]
}

/// Returns the cases written by hand, of names and then of roots.
pub(super) fn cases() -> Vec<Input> {
    let mut cases = of_names();
    cases.extend(of_roots());
    cases
}
