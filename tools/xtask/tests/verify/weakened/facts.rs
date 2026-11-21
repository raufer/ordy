// SPDX-License-Identifier: MIT OR Apache-2.0
//! The facts of tests that ast-grep gives, over the sample files of
//! `cases/known/facts.txt`: what the real program printed for them, with the
//! rules of the facts, is read here and held to what the definitions say.

use std::collections::BTreeMap;

use xtask::known::facts::{Declared, Facts, Test, read};

/// What ast-grep printed with the rules of the facts over the sample files
/// of `cases/known/facts.txt`, read with the text of each sample, as the
/// case holds it.
fn scanned() -> BTreeMap<String, Facts> {
    let case = include_str!("../cases/known/facts.txt");
    let (samples, scan) = case.split_once("=== $ ast-grep scan").unwrap_or_default();
    let sources: BTreeMap<String, &str> = samples
        .split("=== ")
        .skip(1)
        .filter_map(|sample| sample.split_once('\n'))
        .map(|(name, text)| (name.to_owned(), text))
        .collect();
    let (_, printed) = scan.split_once('\n').unwrap_or_default();
    read(printed, &sources)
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
///   one space, and an `ignore` without its reason.
#[test]
fn a_skip_is_known_by_its_text_on_one_line_or_several() {
    let scanned = scanned();
    let skips = |sample: &str, name: &str| -> Vec<String> {
        scanned
            .get(sample)
            .and_then(|facts| facts.tests.iter().find(|test| test.name == name))
            .map_or_else(Vec::new, |test| test.skips.clone())
    };

    assert_eq!(skips("facts.rs", "tests::ignored"), ["#[ignore]"]);
    assert_eq!(
        skips("facts.rs", "off::compiled_on_unix_alone"),
        ["#[cfg(all(test, unix))]"]
    );
    assert_eq!(
        skips("forms.rs", "tests::ignored_with_a_reason_wrapped"),
        ["#[ignore]"]
    );
    assert_eq!(
        skips("forms.rs", "tests::ignored_on_two_machines"),
        ["#[cfg_attr( any(target_os = \"windows\", target_os = \"macos\"), ignore )]"]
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
        guards: Vec::new(),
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
            guards: Vec::new(),
        }])
    );
}

/// The forms that a test, an oracle and a skip take beside the plain ones
/// are read.
///
/// Scenario: ast-grep's matches over `more.rs`: a test in a `mod` whose
/// inner attribute is `#![cfg_attr(all(), ignore)]`; a test under
/// `#[cfg_attr(all(), cfg(any()))]`; a test that asserts with
/// `::std::assert_eq!` and `::core::assert!`; a test under
/// `#[::core::prelude::v1::test]`; a test under `#[ignore]` with a reason; a
/// test under a `cfg_attr` whose `ignore` has a reason; and a test under a
/// `cfg_attr` that holds neither `ignore` nor `cfg`.
///
/// Expected behavior:
/// - seven tests, each with its oracles: a macro named from the root is one;
/// - the first two are skipped by the `cfg_attr`, inner or outer, and the
///   fifth and sixth by their `ignore`, compared without its reason;
/// - the last is under no skip.
#[test]
fn the_forms_beside_the_plain_ones_are_read() {
    let scanned = scanned();
    let read: Vec<(&str, usize, Vec<&str>)> = scanned
        .get("more.rs")
        .map_or(&[][..], |facts| &facts.tests)
        .iter()
        .map(|test| {
            let skips = test.skips.iter().map(String::as_str).collect();
            (test.name.as_str(), test.oracles, skips)
        })
        .collect();

    assert_eq!(
        read,
        [
            (
                "under::an_inner_cfg_attr",
                1,
                vec!["#![cfg_attr(all(), ignore)]"]
            ),
            (
                "a_cfg_in_a_cfg_attr",
                1,
                vec!["#[cfg_attr(all(), cfg(any()))]"]
            ),
            ("rooted_oracles", 2, vec![]),
            ("a_rooted_test", 1, vec![]),
            ("an_ignore_with_a_reason", 1, vec!["#[ignore]"]),
            (
                "a_reason_in_a_cfg_attr",
                1,
                vec!["#[cfg_attr(unix, ignore)]"]
            ),
            ("a_cfg_attr_that_is_no_skip", 1, vec![]),
        ]
    );
}

/// A file that does not parse is answered for, and its tests are read as
/// far as ast-grep reads them.
///
/// Scenario: ast-grep's matches over `broken.rs`, which holds a test, a
/// function whose brackets do not close, and a second test.
///
/// Expected behavior:
/// - the file has its facts: ast-grep answered for it;
/// - both tests are read, each with its oracles.
#[test]
fn a_file_that_does_not_parse_is_answered_for_and_read_as_far_as_it_is() {
    assert_eq!(
        tests_of("broken.rs"),
        [test("kept_before", 5, 1), test("kept_after", 12, 2)]
    );
}

/// A test stands in the file or in a `mod` with a body, an oracle is counted
/// with its guards, and a `mod` line is nested wherever it stands but in the
/// file.
///
/// Scenario: ast-grep's matches over `places.rs`: a test at the top, one in
/// a `mod` with a body, one inside a `const` block under `#[cfg(any())]`
/// and one inside a function's body; a test of six assertions, of which one
/// stands under a `cfg` of its own, one under a `cfg` with comments between,
/// one in a block under a `cfg`, one in a function under a `cfg`, one under
/// `#[cfg(test)]` and one under nothing; a test under a skip whose one
/// assertion is in a `let` under a `cfg`; and three `mod` lines, in a `mod`
/// with a body, in a function's body, and in the file.
///
/// Expected behavior:
/// - four tests: the two that stand in a block are none, as the compiler
///   has it;
/// - the test of six holds its six oracles and four guards, each by its
///   text: `#[cfg(test)]` is none;
/// - the skip of the last test is no guard of its oracle, and the `cfg` on
///   its `let` is;
/// - the `mod` line of the file alone is not nested.
#[test]
fn a_test_stands_in_the_file_or_a_mod_and_an_oracle_is_counted_with_its_guards() {
    let scanned = scanned();
    let facts = scanned.get("places.rs").cloned().unwrap_or_default();
    let texts =
        |texts: &[&str]| -> Vec<String> { texts.iter().map(|text| (*text).to_owned()).collect() };
    let test = |name: &str, line: u32, oracles: usize, skips: &[&str], guards: &[&str]| Test {
        name: name.to_owned(),
        line,
        oracles,
        skips: texts(skips),
        guards: texts(guards),
    };
    let guards = [
        "#[cfg(any())]",
        "#[cfg(target_os = \"linux\")]",
        "#[cfg(unix)]",
        "#[cfg(windows)]",
    ];

    assert_eq!(
        facts.tests,
        [
            test("at_the_top", 5, 1, &[], &[]),
            test("in_a_mod::in_a_mod_with_a_body", 11, 1, &[], &[]),
            test("guarded", 39, 6, &[], &guards),
            test(
                "skipped_and_guarded",
                61,
                1,
                &["#[cfg(unix)]"],
                &["#[cfg(any())]"]
            ),
        ]
    );
    let lines: Vec<(&str, bool, Option<&str>)> = facts
        .declared
        .iter()
        .map(|line| (line.name.as_str(), line.nested, line.path.as_deref()))
        .collect();
    assert_eq!(
        lines,
        [
            ("below", true, None),
            ("in_a_body", true, Some("elsewhere.rs")),
            ("beside", false, None),
        ]
    );
}

/// A test under `cfg_attr(test, test)`, one whose attribute holds a space
/// and one under a `cfg_attr` inside a `cfg_attr` is a test, and each call
/// of a function or a macro named for asserting is an oracle.
///
/// Scenario: ast-grep's matches over `named.rs`: a function under
/// `#[cfg_attr(test, test)]`; one under `#[test ]`; one under a `cfg_attr`
/// that gives `allow` and no test; a test that calls a function whose name
/// opens with `assert` alone, by its path, as a method and with its types,
/// two functions of other names, and the macro `assert_it!`; a function
/// under `#[cfg_attr(test, cfg_attr(unix, test))]`; one under
/// `#[cfg_attr(unix, cfg_attr(test, ignore))]`; and one under `#[r#test]`.
///
/// Expected behavior:
/// - five tests, in the order of their lines: the function under the
///   `cfg_attr` that gives no test is none, and neither is the one whose
///   inner `cfg_attr` holds `test` as its condition alone;
/// - the first two hold their one assertion each, and stand under no skip:
///   a `cfg_attr` that gives `test` skips nothing;
/// - the third holds five oracles: the four calls whose name opens with
///   `assert`, and the macro;
/// - the fourth, under the `cfg_attr` inside a `cfg_attr`, holds its one;
/// - the last, under the raw name, which is the same name, holds its one.
#[test]
fn a_test_under_cfg_attr_is_a_test_and_a_call_named_for_asserting_is_an_oracle() {
    assert_eq!(
        tests_of("named.rs"),
        [
            test("under_cfg_attr", 6, 1),
            test("under_a_spaced_bracket", 12, 1),
            test("asserts_through_helpers", 22, 5),
            test("under_a_nested_cfg_attr", 33, 1),
            test("under_a_raw_name", 43, 1),
        ]
    );
}
