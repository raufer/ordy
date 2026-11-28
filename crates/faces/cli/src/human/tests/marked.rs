// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rendering's list of the external packages, where the profile marks one as of the standard library.

use formats::{Bounded, External, Imports, Missing, Outcome, Output, Package, StandardLibrary};
use serde_json::Map;

use super::made::{package, profile, unread};
use crate::render;

/// A package that the profile marks as of the standard library is rendered with those words after its count, and a package that it does not mark without them.
///
/// Scenario: the result of `ordy profile` for a graph of 2 source files, with nothing else but 6 statements into three external packages: `os`, named by 3 statements and marked as of the standard library; `requests`, named by 2 and not marked; and `typing`, named by 1 and marked. It is rendered with no next action.
///
/// Expected behavior:
/// - the imports' line counts 6 statements into 3 external packages;
/// - the list holds exactly the three lines below, in the profile's order: `os` and `typing` each close with `, standard library`, and `requests` with its count.
#[test]
fn a_package_of_the_standard_library_is_rendered_with_those_words_after_its_count() {
    let of_the_library = |name: &str, statements: u64| Package {
        standard_library: true,
        ..package(name, statements)
    };
    let mut held = profile((2, 0), 0, &[], unread(&[], &[]));
    held.imports = Imports {
        external: External {
            statements: 6,
            standard_library: StandardLibrary {
                packages: 2,
                statements: 4,
            },
            packages: Bounded::of(vec![
                of_the_library("os", 3),
                package("requests", 2),
                of_the_library("typing", 1),
            ]),
        },
        missing: Missing {
            statements: 0,
            names: 0,
        },
    };
    let output = Output::new(
        "ordy profile",
        Outcome::Result {
            args: Map::new(),
            result: held.value(),
        },
        Vec::new(),
    );

    let rendering = render(&output);

    assert!(
        rendering.contains(
            "  imports: 6 statements into 3 external packages, 2 of the standard library named by 4 statements, 0 statements writing 0 missing imports\n"
        ),
        "{rendering}"
    );
    assert!(
        rendering.contains(
            "  external packages:\n    os, 3 statements, standard library\n    requests, 2 statements\n    typing, 1 statement, standard library\n  not read whole"
        ),
        "{rendering}"
    );
}
