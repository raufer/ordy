// SPDX-License-Identifier: MIT OR Apache-2.0
use std::collections::BTreeMap;

use super::{Held, accounted, covered, covering};
use crate::upstream::ledger::{Row, State};
use crate::upstream::reader::Test;

/// What every finding of a covered row gives as its fix.
const NAME_A_TEST: &str = "Name the test of this repository that covers the upstream test: its file from the root as `path`, and as `test` a Rust test by the `mod`s around it and its own name, joined with `::`, or a Python test as pytest names it.";

fn row(copy: &str, file: &str, test: &str, state: State, line: u32) -> Row {
    Row {
        copy: copy.to_owned(),
        file: file.to_owned(),
        test: test.to_owned(),
        state,
        line,
    }
}

fn waiting(copy: &str, file: &str, test: &str, line: u32) -> Row {
    row(copy, file, test, State::NotYetCovered, line)
}

fn covered_by(path: &str, test: &str, line: u32) -> Row {
    let state = State::Covered {
        path: path.to_owned(),
        test: test.to_owned(),
    };
    row("grimp", "tests/test_graph.py", "test_a", state, line)
}

fn tests(named: &[(&str, u32)]) -> Vec<Test> {
    named
        .iter()
        .map(|(name, line)| Test {
            name: (*name).to_owned(),
            line: *line,
        })
        .collect()
}

/// The copies `grimp` and `import-linter`, the first with two test functions
/// in one file and the second with one.
fn held() -> Held {
    let mut held = Held::new();
    held.insert(
        ("grimp".to_owned(), "tests/test_graph.py".to_owned()),
        tests(&[("test_a", 4), ("TestLayers::test_kept", 9)]),
    );
    held.insert(
        (
            "import-linter".to_owned(),
            "tests/test_contracts.py".to_owned(),
        ),
        tests(&[("test_a", 2)]),
    );
    held
}

fn copies() -> Vec<String> {
    vec!["grimp".to_owned(), "import-linter".to_owned()]
}

fn printed(findings: &[crate::finding::Finding]) -> Vec<String> {
    findings.iter().map(ToString::to_string).collect()
}

/// A ledger with one row for each test function of the copies is clean.
///
/// Scenario: two copies hold three test functions, two of them of one name
/// in different copies, and the ledger holds a row for each.
///
/// Expected behavior:
/// - no finding.
#[test]
fn a_ledger_with_one_row_for_each_test_function_is_clean() {
    let rows = [
        waiting("grimp", "tests/test_graph.py", "test_a", 3),
        waiting("grimp", "tests/test_graph.py", "TestLayers::test_kept", 4),
        waiting("import-linter", "tests/test_contracts.py", "test_a", 7),
    ];

    assert_eq!(accounted(&rows, &copies(), &held(), &[]), Vec::new());
}

/// A test function of a copy with no row is a finding at the test.
///
/// Scenario: the copies hold three test functions, and the ledger holds a
/// row for the first of `grimp` alone. At the base it also held the row of
/// the test of `import-linter`.
///
/// Expected behavior:
/// - one finding at the file and the line of the test of `grimp` in a class,
///   which says that it has no row and gives the row to add;
/// - one at the test of `import-linter`, which says that the change removes
///   its row, since the base held it.
#[test]
fn a_test_function_with_no_row_is_a_finding_at_the_test() {
    let rows = [waiting("grimp", "tests/test_graph.py", "test_a", 3)];
    let was = [waiting(
        "import-linter",
        "tests/test_contracts.py",
        "test_a",
        7,
    )];

    let found = accounted(&rows, &copies(), &held(), &was);

    assert_eq!(
        printed(&found),
        [
            "[UPSTREAM-001] upstream/grimp/tests/test_graph.py:9: The upstream test function `TestLayers::test_kept` has no row in `upstream/ledger.toml`. — fix: Add `\"TestLayers::test_kept\" = { state = \"not yet covered\" }` under `[grimp.\"tests/test_graph.py\"]`.",
            "[UPSTREAM-001] upstream/import-linter/tests/test_contracts.py:2: The change removes the row of the upstream test function `test_a` from `upstream/ledger.toml`, and the copy still holds the test. — fix: Restore the row under `[import-linter.\"tests/test_contracts.py\"]`, in the state it had; a row is removed only once its copy no longer holds its test.",
        ]
    );
}

/// A row that the base held for another test does not make a missing row a
/// removed one.
///
/// Scenario: `grimp` holds `TestLayers::test_kept` with no row; the base
/// held a row of that name in `import-linter`, and one in another file of
/// `grimp`.
///
/// Expected behavior:
/// - the finding says that the test has no row, and not that its row was
///   removed.
#[test]
fn a_row_of_another_test_at_the_base_does_not_make_a_missing_row_a_removed_one() {
    let rows = [
        waiting("grimp", "tests/test_graph.py", "test_a", 3),
        waiting("import-linter", "tests/test_contracts.py", "test_a", 7),
    ];
    let was = [
        waiting(
            "import-linter",
            "tests/test_graph.py",
            "TestLayers::test_kept",
            7,
        ),
        waiting("grimp", "tests/test_layers.py", "TestLayers::test_kept", 8),
    ];

    let found = accounted(&rows, &copies(), &held(), &was);

    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0]
            .message
            .starts_with("The upstream test function `TestLayers::test_kept` has no row in"),
        "{found:?}"
    );
}

/// A row that names a test function its copy does not hold is a finding at
/// the row.
///
/// Scenario: beside the three rows that the copies ask for, the ledger holds
/// a row of `grimp` for a test that its file does not hold, at line 5; one
/// for a file that the copy does not hold, at line 6; and one for a test
/// that only the other copy's file of that name would hold, at line 9.
///
/// Expected behavior:
/// - one finding at each of the three rows, which names the test, the file
///   and the copy, and gives the file to look in.
#[test]
fn a_row_that_names_a_test_its_copy_does_not_hold_is_a_finding_at_the_row() {
    let rows = [
        waiting("grimp", "tests/test_graph.py", "test_a", 3),
        waiting("grimp", "tests/test_graph.py", "TestLayers::test_kept", 4),
        waiting("grimp", "tests/test_graph.py", "test_gone", 5),
        waiting("grimp", "tests/test_other.py", "test_a", 6),
        waiting("import-linter", "tests/test_contracts.py", "test_a", 8),
        waiting(
            "import-linter",
            "tests/test_contracts.py",
            "TestLayers::test_kept",
            9,
        ),
    ];

    let found = accounted(&rows, &copies(), &held(), &[]);

    assert_eq!(
        printed(&found),
        [
            "[UPSTREAM-001] upstream/ledger.toml:5: The row names the test function `test_gone` of `tests/test_graph.py`, and the copy `grimp` holds no such test function. — fix: Remove the row, or correct it to a test function that `upstream/grimp/tests/test_graph.py` holds.",
            "[UPSTREAM-001] upstream/ledger.toml:6: The row names the test function `test_a` of `tests/test_other.py`, and the copy `grimp` holds no such test function. — fix: Remove the row, or correct it to a test function that `upstream/grimp/tests/test_other.py` holds.",
            "[UPSTREAM-001] upstream/ledger.toml:9: The row names the test function `TestLayers::test_kept` of `tests/test_contracts.py`, and the copy `import-linter` holds no such test function. — fix: Remove the row, or correct it to a test function that `upstream/import-linter/tests/test_contracts.py` holds.",
        ]
    );
}

/// Rows for a copy that `upstream/` does not hold are one finding, at the
/// first of them.
///
/// Scenario: beside the rows that the copies ask for, the ledger holds two
/// rows for `grimpy`, at lines 11 and 12.
///
/// Expected behavior:
/// - one finding, at line 11, which names `grimpy` and the copies there are;
/// - no finding for the second row.
#[test]
fn rows_for_a_copy_that_upstream_does_not_hold_are_one_finding_at_the_first() {
    let rows = [
        waiting("grimp", "tests/test_graph.py", "test_a", 3),
        waiting("grimp", "tests/test_graph.py", "TestLayers::test_kept", 4),
        waiting("import-linter", "tests/test_contracts.py", "test_a", 7),
        waiting("grimpy", "tests/test_graph.py", "test_a", 11),
        waiting("grimpy", "tests/test_graph.py", "test_b", 12),
    ];

    let found = accounted(&rows, &copies(), &held(), &[]);

    assert_eq!(
        printed(&found),
        [
            "[UPSTREAM-001] upstream/ledger.toml:11: The ledger holds rows for `grimpy`, and `upstream/` holds no copy of that name; its copies are `grimp` and `import-linter`. — fix: Remove the rows, or correct the name to that of the copy's folder."
        ]
    );
}

/// A covered row names a Rust or a Python file outside `upstream/`.
///
/// Scenario: covered rows that name, in turn: a Rust file, the same file
/// again, a Python file, a file of a copy, and a Markdown file; and a row
/// not yet covered.
///
/// Expected behavior:
/// - the files to read are the Python and the Rust file, each once, in
///   order;
/// - the row that names a file of a copy is a finding at its line, and so is
///   the row that names a Markdown file, each with the fix that says how a
///   test is named.
#[test]
fn a_covered_row_names_a_rust_or_a_python_file_outside_upstream() {
    let rows = [
        covered_by("tools/xtask/src/finding.rs", "tests::a", 3),
        covered_by("tools/xtask/src/finding.rs", "tests::b", 4),
        covered_by("python/tests/test_reach.py", "test_reach", 5),
        covered_by("upstream/grimp/tests/test_graph.py", "test_a", 6),
        covered_by("docs/spec/output.md", "the first case", 7),
        waiting("grimp", "tests/test_graph.py", "test_b", 8),
    ];

    let (files, found) = covering(&rows);

    assert_eq!(
        files,
        ["python/tests/test_reach.py", "tools/xtask/src/finding.rs"]
    );
    assert_eq!(
        printed(&found),
        [
            format!(
                "[UPSTREAM-001] upstream/ledger.toml:6: The row `test_a` is covered by `upstream/grimp/tests/test_graph.py`, which is a file under `upstream/` and no test of this repository. — fix: {NAME_A_TEST}"
            ),
            format!(
                "[UPSTREAM-001] upstream/ledger.toml:7: The row `test_a` is covered by `docs/spec/output.md`, a file in which the tool reads no test: it reads them in Rust and in Python files. — fix: {NAME_A_TEST}"
            ),
        ]
    );
}

/// A covered row names a test that its file holds.
///
/// Scenario: of the files that covered rows name, one was read and holds the
/// test `tests::a`, and one could not be read. The rows name: the test that
/// the first holds, at line 3; a test that it does not hold, at line 4; a
/// test of the file that could not be read, at line 5; and a file of a copy
/// and a Markdown file, which `covering` reports.
///
/// Expected behavior:
/// - no finding for the first row;
/// - one at line 4, which names the test and the file that does not hold it;
/// - one at line 5, which says that the repository holds no such file;
/// - none here for the last two.
#[test]
fn a_covered_row_names_a_test_that_its_file_holds() {
    let rows = [
        covered_by("tools/xtask/src/finding.rs", "tests::a", 3),
        covered_by("tools/xtask/src/finding.rs", "tests::gone", 4),
        covered_by("tools/xtask/src/nowhere.rs", "tests::a", 5),
        covered_by("upstream/grimp/tests/test_graph.py", "test_a", 6),
        covered_by("docs/spec/output.md", "the first case", 7),
    ];
    let mut ours = BTreeMap::new();
    ours.insert(
        "tools/xtask/src/finding.rs".to_owned(),
        tests(&[("tests::a", 10)]),
    );

    let found = covered(&rows, &ours);

    assert_eq!(
        printed(&found),
        [
            format!(
                "[UPSTREAM-001] upstream/ledger.toml:4: The row `test_a` is covered by the test `tests::gone` of `tools/xtask/src/finding.rs`, and that file holds no test of that name. — fix: {NAME_A_TEST}"
            ),
            format!(
                "[UPSTREAM-001] upstream/ledger.toml:5: The row `test_a` is covered by `tools/xtask/src/nowhere.rs`, and the repository holds no file of that name that reads as text. — fix: {NAME_A_TEST}"
            ),
        ]
    );
}
