// SPDX-License-Identifier: MIT OR Apache-2.0
//! The name that notes and findings give a generator.

use super::Generator;

const fn generator(package: &'static str, example: &'static str) -> Generator {
    Generator {
        package,
        example,
        mend: "Run `cargo xtask gen`",
        judges: None,
    }
}

/// A generator is named by its crate, and by its example too where its crate has two.
///
/// Scenario: each of three generators is named among the three: the example `schemas` of `formats`, and the examples `first` and `second` of `xtask`.
///
/// Expected behavior:
/// - the names are `formats`, `xtask first` and `xtask second`, in the list's order.
#[test]
fn a_generator_is_named_by_its_crate_and_by_its_example_where_its_crate_has_two() {
    let generators = [
        generator("formats", "schemas"),
        generator("xtask", "first"),
        generator("xtask", "second"),
    ];

    let names: Vec<String> = generators.iter().map(|one| one.name(&generators)).collect();

    assert_eq!(names, ["formats", "xtask first", "xtask second"]);
}
