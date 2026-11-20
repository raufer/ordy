// SPDX-License-Identifier: MIT OR Apache-2.0
//! The facts of tests that ast-grep gives, over the sample files of
//! `cases/known/facts.txt`: what the real program printed for them, with the
//! rules of the facts, is read here and held to what the definitions say.

use std::collections::BTreeMap;

use xtask::known::facts::{Declared, Facts, Test, read};

/// What ast-grep printed with the rules of the facts over the five sample
/// files of `cases/known/facts.txt`.
fn scanned() -> BTreeMap<String, Facts> {
    let case = include_str!("../cases/known/facts.txt");
    let (_, scan) = case.split_once("--json=stream").unwrap_or_default();
    read(scan)
}

/// The tests of one sample: each one's name, line and count of oracles, and
/// whether it stands under a skip.
fn tests_of(sample: &str) -> Vec<(String, u32, usize, bool)> {
    scanned()
        .get(sample)
        .map_or_else(Vec::new, |facts| facts.tests.clone())
        .into_iter()
        .map(|test| (test.name, test.line, test.oracles, !test.skips.is_empty()))
        .collect()
}

fn test(name: &str, line: u32, oracles: usize) -> (String, u32, usize, bool) {
    (name.to_owned(), line, oracles, false)
}

fn skipped(name: &str, line: u32, oracles: usize) -> (String, u32, usize, bool) {
    (name.to_owned(), line, oracles, true)
}

/// Each test has its `mod`s, its oracles and its skip.
///
/// Scenario: ast-grep's matches over `facts.rs`, which holds a test of each
/// kind and a helper that is none.
///
/// Expected behavior:
/// - seven tests, in the order of their lines, each named with the `mod`s
///   around it;
/// - each with the count of its assertions, its `should_panic` and its
///   `expected`;
/// - skipped where `ignore`, `cfg_attr(…, ignore)` or a `cfg` other than
///   `cfg(test)` stands on it or around it;
/// - the helper is not a test.
#[test]
fn each_test_has_its_mods_its_oracles_and_its_skip() {
    assert_eq!(
        tests_of("facts.rs"),
        [
            skipped("tests::ignored", 8, 2),
            test("tests::inner::in_a_module", 15, 1),
            test("tests::panics_with_its_message", 22, 2),
            test("tests::asserts_nothing", 25, 0),
            skipped("tests::skipped_on_windows", 30, 1),
            test("tests::with_arguments", 33, 1),
            skipped("off::compiled_on_unix_alone", 45, 1),
        ]
    );
}

/// Each form of a skip and of an expected panic is read, and an attribute
/// that only looks like one is not.
///
/// Scenario: ast-grep's matches over `forms.rs`: five forms of `ignore`, six
/// of `should_panic`, and three tests that only hold the words.
///
/// Expected behavior:
/// - the five ignored tests are skipped, on one line or several;
/// - a `should_panic` is one oracle, and its `expected` one more;
/// - an attribute of a longer name, a doc comment and a string mark nothing.
#[test]
fn each_form_of_a_skip_and_of_an_expected_panic_is_read_and_a_look_alike_is_not() {
    assert_eq!(
        tests_of("forms.rs"),
        [
            skipped("tests::ignored_bare", 9, 1),
            skipped("tests::ignored_with_a_reason", 15, 1),
            skipped("tests::ignored_with_a_reason_wrapped", 22, 1),
            skipped("tests::ignored_on_windows", 28, 1),
            skipped("tests::ignored_on_two_machines", 37, 1),
            test("tests::panics_bare", 43, 1),
            test("tests::panics_with_its_message", 49, 2),
            test("tests::panics_with_a_long_message", 57, 2),
            test("tests::panics_off_miri", 63, 1),
            test("tests::panics_with_its_message_off_miri", 69, 2),
            test("tests::panics_with_a_long_message_off_miri", 78, 2),
            test("tests::looks_ignored", 84, 1),
            test("tests::quotes_the_attributes_in_its_doc", 90, 1),
            test("tests::holds_the_words_in_a_string", 96, 1),
        ]
    );
}

/// A test under an attribute wrapped over lines is read, and a `cfg` on the
/// test itself is a skip.
///
/// Scenario: ast-grep's matches over `wrapped.rs`: one test whose attribute
/// spans four lines, and one under `#[cfg(unix)]`.
///
/// Expected behavior:
/// - both are tests, at the lines of their `fn`, each with its one oracle;
/// - the second is skipped, and the first is not.
#[test]
fn a_test_under_a_wrapped_attribute_is_read_and_a_cfg_on_the_test_is_a_skip() {
    assert_eq!(
        tests_of("wrapped.rs"),
        [
            test("tests::under_a_wrapped_attribute", 11, 1),
            skipped("tests::compiled_on_unix_alone", 17, 1),
        ]
    );
}

/// A skip is known by its text, on one line or several, on the test or on a
/// `mod` around it.
///
/// Scenario: five skipped tests of the samples: one under `#[ignore]` with a
/// reason, one under a `cfg` of the `mod` around it, one whose `ignore` is
/// wrapped over two lines, one under a `cfg_attr` wrapped over four, and one
/// under a `cfg` of its own.
///
/// Expected behavior:
/// - each holds the one text of its skip, with each run of white space as
///   one space.
#[test]
fn a_skip_is_known_by_its_text_on_one_line_or_several() {
    let scanned = scanned();
    let skips = |sample: &str, name: &str| -> Vec<String> {
        scanned
            .get(sample)
            .and_then(|facts| facts.tests.iter().find(|test| test.name == name))
            .map_or_else(Vec::new, |test| test.skips.clone())
    };

    assert_eq!(
        skips("facts.rs", "tests::ignored"),
        ["#[ignore = \"slow\"]"]
    );
    assert_eq!(
        skips("facts.rs", "off::compiled_on_unix_alone"),
        ["#[cfg(all(test, unix))]"]
    );
    assert_eq!(
        skips("forms.rs", "tests::ignored_with_a_reason_wrapped"),
        ["#[ignore = \"a reason on a line of its own\"]"]
    );
    assert_eq!(
        skips("forms.rs", "tests::ignored_on_two_machines"),
        [
            "#[cfg_attr( any(target_os = \"windows\", target_os = \"macos\"), ignore = \"the clock of these machines is coarse\" )]"
        ]
    );
    assert_eq!(
        skips("wrapped.rs", "tests::compiled_on_unix_alone"),
        ["#[cfg(unix)]"]
    );
}

/// An inner attribute is a skip of what it sits in, an item under a `cfg`
/// inside a test's body is no skip of the test, and an oracle is counted as
/// the definitions say.
///
/// Scenario: ast-grep's matches over `declared.rs`: a `mod` with a body and
/// the inner attribute `#![cfg(unix)]`, which holds four tests: one that
/// asserts with `std::assert_eq!` and `core::assert!`; one whose body holds
/// a function under `#[cfg(windows)]`; one under `#[should_panic(expected =
/// "")]`; and one with an inner attribute of its own, whose assertion holds
/// another among its arguments.
///
/// Expected behavior:
/// - each test stands under the `mod`'s inner attribute, and the fourth
///   under its own too;
/// - the second does not stand under the `cfg` inside its body;
/// - a macro named by its path is an oracle; an empty `expected` is none;
///   an assertion among another's arguments is not counted.
#[test]
fn an_inner_attribute_is_a_skip_of_what_it_sits_in_and_the_oracles_are_counted_as_defined() {
    let under = |name: &str, line: u32, oracles: usize, skips: &[&str]| Test {
        name: format!("inline::{name}"),
        line,
        oracles,
        skips: skips.iter().map(|skip| (*skip).to_owned()).collect(),
    };

    assert_eq!(
        scanned()
            .get("declared.rs")
            .map(|facts| facts.tests.clone()),
        Some(vec![
            under(
                "under_the_inner_attribute_of_its_mod",
                20,
                2,
                &["#![cfg(unix)]"]
            ),
            under(
                "with_an_item_under_a_cfg_in_its_body",
                26,
                1,
                &["#![cfg(unix)]"]
            ),
            under("with_an_empty_expected", 34, 1, &["#![cfg(unix)]"]),
            under(
                "with_an_inner_attribute_of_its_own",
                39,
                1,
                &["#![cfg(any())]", "#![cfg(unix)]"]
            ),
        ])
    );
}

/// Each `mod` that a file declares in another file is read, with its skip
/// and its path.
///
/// Scenario: ast-grep's matches over `declared.rs`: `mod tests;` under
/// `#[cfg(test)]`, `mod off;` under `#[cfg(any())]`, `mod named;` under a
/// `#[path]`, and `mod deep;` inside a `mod` with a body and an inner
/// attribute.
///
/// Expected behavior:
/// - four declared `mod`s, in the order of their lines;
/// - `cfg(test)` is no skip, `cfg(any())` is one, and the `mod` inside the
///   other stands under that one's inner attribute;
/// - the path is read without its quotes;
/// - the `mod` with a body is not a declared one.
#[test]
fn each_mod_that_a_file_declares_elsewhere_is_read_with_its_skip_and_its_path() {
    let declared = |name: &str, line: u32| Declared {
        name: name.to_owned(),
        line,
        ..Declared::default()
    };

    assert_eq!(
        scanned()
            .get("declared.rs")
            .map(|facts| facts.declared.clone()),
        Some(vec![
            declared("tests", 6),
            Declared {
                skips: vec!["#[cfg(any())]".to_owned()],
                ..declared("off", 8)
            },
            Declared {
                path: Some("elsewhere/named.rs".to_owned()),
                ..declared("named", 11)
            },
            Declared {
                nested: true,
                skips: vec!["#![cfg(unix)]".to_owned()],
                ..declared("deep", 17)
            },
        ])
    );
}

/// The inner attribute of a file is a skip of every test in it.
///
/// Scenario: ast-grep's matches over `inner.rs`, which opens with
/// `#![cfg(unix)]` and holds one test.
///
/// Expected behavior:
/// - the test stands under the file's inner attribute.
#[test]
fn the_inner_attribute_of_a_file_is_a_skip_of_every_test_in_it() {
    assert_eq!(
        scanned().get("inner.rs").map(|facts| facts.tests.clone()),
        Some(vec![Test {
            name: "under_the_inner_attribute_of_its_file".to_owned(),
            line: 6,
            oracles: 1,
            skips: vec!["#![cfg(unix)]".to_owned()],
        }])
    );
}
