// SPDX-License-Identifier: MIT OR Apache-2.0
//! `TEST-017` and `TEST-005` over the two samples of
//! `cases/source/samples.txt`, a Rust file and a Python file: what the real
//! ast-grep printed for them, with the stage's rules, is read here and held
//! to what each lint says.

use std::collections::BTreeMap;

use xtask::finding::Finding;
use xtask::stages::source::scenario::Language;
use xtask::stages::source::{oracle, scenario};
use xtask::syntax::found::read;

/// The findings of both lints for one sample, as `(lint, line, message)`,
/// in the order of the lines, with the fix of the first finding of
/// `TEST-005`.
fn found(sample: &str, language: Language) -> (Vec<(String, u32, String)>, String) {
    let case = include_str!("../cases/source/samples.txt");
    let (samples, scan) = case.split_once("=== $ ast-grep scan").unwrap_or_default();
    let sources: BTreeMap<&str, &str> = samples
        .split("=== ")
        .skip(1)
        .filter_map(|section| section.split_once('\n'))
        .collect();
    let (_, printed) = scan.split_once('\n').unwrap_or_default();
    let matches = read(printed).remove(sample).unwrap_or_default();
    let source = sources.get(sample).copied().unwrap_or_default();
    let mut findings: Vec<Finding> = oracle::findings(sample, &matches);
    findings.extend(scenario::findings(sample, &matches, source, language));
    findings.sort_by(|left, right| (left.line, &left.lint).cmp(&(right.line, &right.lint)));
    let fix = findings
        .iter()
        .find(|finding| finding.lint == "TEST-005")
        .map_or_else(String::new, |finding| finding.fix.clone());
    let shown = findings
        .into_iter()
        .map(|finding| (finding.lint, finding.line, finding.message))
        .collect();
    (shown, fix)
}

fn doc(line: u32, message: &str) -> (String, u32, String) {
    ("TEST-005".to_owned(), line, message.to_owned())
}

fn oracle_at(line: u32, name: &str) -> (String, u32, String) {
    (
        "TEST-017".to_owned(),
        line,
        format!("The test `{name}` asserts nothing: it holds no oracle."),
    )
}

/// Each Rust test that asserts nothing, and each whose doc lacks a part, is
/// one finding at its line, and no other function is.
///
/// Scenario: ast-grep's matches over `tests.rs`: a whole test; a test with
/// no doc; tests whose docs lack, in turn, the first line, the scenario,
/// what is expected, an item, and the order; a test whose doc is one line; a
/// test whose doc stands after its attribute; a test that asserts nothing,
/// at the top and in a `mod`; a test whose oracle is the panic it expects;
/// a function under `#[test]` in a function's body; a helper; and a string
/// that holds a line `#[test]` above the text of a function; then a test
/// under `#[cfg_attr(test, test)]` and one under `#[test ]`, with no doc; a
/// test that calls a helper whose name opens with `assert`; a test that
/// calls a helper of another name; a test whose lines above it open with
/// four slashes; a function under `#[cfg_attr(test, cfg_attr(unix, test))]`
/// with no doc; a function under `#[cfg_attr(test, cfg(test))]`; a test
/// whose one assertion is a macro of its own crate, `assert_it!`; a
/// function under `#[cfg_attr(all(unix, test), allow(dead_code))]` and one
/// under `#[cfg_attr(windows, test::thing)]`; a test that calls the macros
/// `my_assert!` and `reassert!` alone; a test each line of whose doc
/// stands four spaces past its slashes; a function under `#[r#test]` with
/// no doc; and one under `#[cfg_attr(true, test)]` with no doc.
///
/// Expected behavior:
/// - thirteen findings of `TEST-005`, each of which says what its doc lacks,
///   the doc of one line lacking two parts in one finding; two for a test
///   under `cfg_attr(test, test)` and one whose attribute holds a space
///   before its bracket, each read as a test; one for the test under four
///   slashes, which are no doc; one for the function under a `cfg_attr`
///   inside a `cfg_attr`, which is a test; one for the function under the
///   raw name, which is the same name; and the last for the function under
///   a `cfg_attr` whose condition is a literal, which gives what stands
///   after it;
/// - four findings of `TEST-017`, the second named with its `mod`, the
///   third for the test that calls a helper of another name, and the last
///   for the test whose macros only hold the word `assert` in their names;
/// - the whole test, the doc after the attribute, the expected panic, the
///   call of a helper named for asserting, the macro named for asserting,
///   the function in a body, the helper and the text in the string are no
///   finding: a reader of syntax takes no text for a test;
/// - the function under a `cfg_attr` that gives `cfg`, the one whose
///   `cfg_attr` holds `test` in its condition alone and the one whose
///   attribute's path only opens with `test` are no tests, so no finding;
/// - the doc whose every line is indented alike lacks nothing: the margin
///   is no part of it;
/// - the fix gives the three parts in their order and the skeleton as `///`
///   lines.
#[test]
fn each_rust_test_that_asserts_nothing_or_whose_doc_lacks_a_part_is_one_finding() {
    let (findings, fix) = found("tests.rs", Language::Rust);

    assert_eq!(
        findings,
        [
            doc(
                17,
                "The test `no_doc` has no doc, so nothing states its scenario or what it expects."
            ),
            doc(
                27,
                "The doc of the test `no_first_line` holds no first line that says what the test holds."
            ),
            doc(
                36,
                "The doc of the test `no_scenario` holds no paragraph that opens with `Scenario:`."
            ),
            doc(
                44,
                "The doc of the test `no_expected` holds no `Expected behavior:` list."
            ),
            doc(
                54,
                "The doc of the test `no_item` holds no item under `Expected behavior:`."
            ),
            doc(
                65,
                "The doc of the test `out_of_order` states `Expected behavior:` before `Scenario:`."
            ),
            doc(
                71,
                "The doc of the test `only_a_first_line` holds no paragraph that opens with `Scenario:` and no `Expected behavior:` list."
            ),
            oracle_at(93, "asserts_nothing"),
            oracle_at(117, "inner::asserts_nothing"),
            doc(
                135,
                "The test `under_cfg_attr` has no doc, so nothing states its scenario or what it expects."
            ),
            doc(
                141,
                "The test `under_a_spaced_bracket` has no doc, so nothing states its scenario or what it expects."
            ),
            oracle_at(164, "calls_a_helper_of_another_name"),
            doc(
                175,
                "The test `four_slashes_are_no_doc` has no doc, so nothing states its scenario or what it expects."
            ),
            doc(
                180,
                "The test `under_a_nested_cfg_attr` has no doc, so nothing states its scenario or what it expects."
            ),
            oracle_at(214, "calls_macros_whose_names_only_hold_the_word"),
            doc(
                231,
                "The test `under_a_raw_name` has no doc, so nothing states its scenario or what it expects."
            ),
            doc(
                236,
                "The test `under_a_condition_that_is_a_literal` has no doc, so nothing states its scenario or what it expects."
            ),
        ]
    );
    assert_eq!(
        fix,
        "Write the doc in three parts, in this order: a first line that says what the test holds, a paragraph that opens with `Scenario:`, and `Expected behavior:` followed by a list of what must come of it, each item on a line that opens with `- `. As `///` lines above the test: `/// <what the test holds>`, `///`, `/// Scenario: <what is set up>`, `///`, `/// Expected behavior:`, `/// - <an outcome>`."
    );
}

/// Each Python test that asserts nothing, and each whose docstring lacks a
/// part, is one finding at its line.
///
/// Scenario: ast-grep's matches over `test_sample.py`: a whole test; a test
/// with no docstring; tests whose docstrings lack the scenario, an item,
/// all but the first line, and the first line; a test that asserts nothing,
/// at the top and in a class under a comment; a test whose oracle is
/// `pytest.raises`; a test that asserts through a method whose name opens
/// with `assert`; a helper; a test that calls a function whose name opens
/// with `assert`; a test that calls a helper of another name; and a test
/// whose docstring opens on the line after its quotes.
///
/// Expected behavior:
/// - five findings of `TEST-005`, each of which says what its docstring
///   lacks;
/// - three findings of `TEST-017`, the second named with its class, the
///   third for the test that calls a helper of another name;
/// - the whole test, the three other oracles, the helper and the docstring
///   that opens on its second line are no finding;
/// - the fix gives the skeleton as a docstring.
#[test]
fn each_python_test_that_asserts_nothing_or_whose_docstring_lacks_a_part_is_one_finding() {
    let (findings, fix) = found("test_sample.py", Language::Python);

    assert_eq!(
        findings,
        [
            doc(
                18,
                "The test `test_no_doc` has no doc, so nothing states its scenario or what it expects."
            ),
            doc(
                22,
                "The doc of the test `test_no_scenario` holds no paragraph that opens with `Scenario:`."
            ),
            doc(
                31,
                "The doc of the test `test_no_item` holds no item under `Expected behavior:`."
            ),
            doc(
                41,
                "The doc of the test `test_only_a_first_line` holds no paragraph that opens with `Scenario:` and no `Expected behavior:` list."
            ),
            doc(
                46,
                "The doc of the test `test_no_first_line` holds no first line that says what the test holds."
            ),
            oracle_at(56, "test_asserts_nothing"),
            oracle_at(90, "TestInAClass::test_asserts_nothing"),
            oracle_at(117, "test_calls_a_helper_of_another_name"),
        ]
    );
    assert_eq!(
        fix,
        "Write the doc in three parts, in this order: a first line that says what the test holds, a paragraph that opens with `Scenario:`, and `Expected behavior:` followed by a list of what must come of it, each item on a line that opens with `- `. As the function's docstring: `<what the test holds>`, an empty line, `Scenario: <what is set up>`, an empty line, `Expected behavior:`, `- <an outcome>`."
    );
}

/// A file that does not parse is answered for, in Python as in Rust.
///
/// Scenario: ast-grep's matches over `test_open.py`, whose one line opens a
/// function and closes nothing.
///
/// Expected behavior:
/// - the file is answered for: the rule of a Python file matched its root,
///   so the reader does not take it for a file passed over.
#[test]
fn a_python_file_that_does_not_parse_is_answered_for() {
    let case = include_str!("../cases/source/samples.txt");
    let (_, scan) = case.split_once("=== $ ast-grep scan").unwrap_or_default();
    let (_, printed) = scan.split_once('\n').unwrap_or_default();

    assert!(read(printed).contains_key("test_open.py"));
}

/// The samples were read with the rules that the stage sends, to the byte.
///
/// Scenario: the command line that the samples' case records for ast-grep,
/// and the stage's own list of rules, joined as the reader joins them.
///
/// Expected behavior:
/// - the recorded command line holds the stage's rules whole: a rule that
///   changes, joins or leaves the list changes a recorded byte.
#[test]
fn the_samples_were_read_with_the_rules_that_the_stage_sends() {
    let case = include_str!("../cases/source/samples.txt");
    let rules = xtask::syntax::set(&xtask::stages::source::RULES).replace('\n', "\\n");

    assert!(case.contains(&format!(" --inline-rules {rules} --json=stream -- ")));
}
