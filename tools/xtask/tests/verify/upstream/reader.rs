// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader of the upstream copies, held to what ast-grep printed for two
//! samples, `cases/upstream/scan.txt`.

use xtask::upstream::reader::{self, Test};

/// The tests that the reader gives for the recorded scan of a file; none
/// when the scan did not answer for it.
fn scanned(file: &str) -> Vec<(String, u32)> {
    let case = include_str!("../cases/upstream/scan.txt");
    let (_, stream) = case.split_once("=== $ ast-grep scan").unwrap_or_default();
    reader::read(stream)
        .remove(file)
        .unwrap_or_default()
        .into_iter()
        .map(|Test { name, line }| (name, line))
        .collect()
}

/// The reader counts each kind of Python test function rightly, from what
/// ast-grep printed for a sample.
///
/// Scenario: the recorded scan of `test_sample.py`, which holds: a test at
/// the top, defined at line 4 and again at line 48, with a function inside
/// the first; a parametrised test; a test that is awaited; a class with a
/// test that holds a function, a parametrised test, a class within it with a
/// test, and a method that is no test; a class that only others would
/// inherit, with a test; a test under an `if`; and a function whose name
/// only opens with `test`.
///
/// Expected behavior:
/// - nine tests, in the order of their lines, each named after its classes;
/// - the test defined twice is one, at its last line;
/// - neither function inside a function is a test, nor is the method
///   `helper`.
#[test]
fn the_reader_counts_each_kind_of_python_test_function_rightly() {
    let named = |name: &str, line: u32| (name.to_owned(), line);

    assert_eq!(
        scanned("test_sample.py"),
        [
            named("test_parametrised", 12),
            named("test_awaited", 16),
            named("TestLayers::test_kept", 21),
            named("TestLayers::test_broken", 26),
            named("TestLayers::TestDeep::test_deeper", 30),
            named("_Base::test_inherited", 38),
            named("test_conditional", 44),
            named("test_plain", 48),
            named("tested_elsewhere", 52),
        ]
    );
}

/// The reader counts a Rust test under its attribute, after its `mod`s.
///
/// Scenario: the recorded scan of `sample.rs`, which holds: a test at the
/// top and a function that is none; in a `mod`, a test under a comment and
/// two attributes, a test under `#[tokio::test]`, a function under
/// `#[cfg(test)]` alone, and a `mod` with one test.
///
/// Expected behavior:
/// - four tests, in the order of their lines, each named after its `mod`s;
/// - the function with no attribute and the one under `#[cfg(test)]` alone
///   are none.
#[test]
fn the_reader_counts_a_rust_test_under_its_attribute_after_its_mods() {
    let named = |name: &str, line: u32| (name.to_owned(), line);

    assert_eq!(
        scanned("sample.rs"),
        [
            named("at_the_top", 4),
            named("tests::holds", 12),
            named("tests::waits", 15),
            named("tests::deep::deeper", 22),
        ]
    );
}
