// SPDX-License-Identifier: MIT OR Apache-2.0
use super::{moved, of_copy, regressions, unpinned};
use crate::changed::Changed;
use crate::upstream::ledger::{Row, State};

fn kept(path: &str) -> Changed {
    Changed {
        path: path.to_owned(),
        deleted: false,
    }
}

fn deleted(path: &str) -> Changed {
    Changed {
        path: path.to_owned(),
        deleted: true,
    }
}

/// A row of `tests/test_graph.py` in `copy`, at `line`.
fn row(copy: &str, test: &str, state: State, line: u32) -> Row {
    Row {
        copy: copy.to_owned(),
        file: "tests/test_graph.py".to_owned(),
        test: test.to_owned(),
        state,
        line,
    }
}

fn covered() -> State {
    State::Covered {
        path: "crates/a/src/tests.rs".to_owned(),
        test: "tests::holds".to_owned(),
    }
}

fn does_not_apply() -> State {
    State::DoesNotApply {
        reason: "It measures speed.".to_owned(),
    }
}

/// Each finding, as it prints.
fn printed(findings: &[crate::finding::Finding]) -> Vec<String> {
    findings.iter().map(ToString::to_string).collect()
}

/// A file of a copy is a path under a folder of `upstream/`.
///
/// Scenario: a test file of a copy, and a copy's pin; then the ledger, a
/// folder's own name with and without `/`, a path with no copy's name, and a
/// path that only holds `upstream/` further in.
///
/// Expected behavior:
/// - the first two give the copy and the file's path in it;
/// - none of the others is a file of a copy.
#[test]
fn a_file_of_a_copy_is_a_path_under_a_folder_of_upstream() {
    assert_eq!(
        of_copy("upstream/grimp/tests/test_graph.py"),
        Some(("grimp", "tests/test_graph.py"))
    );
    assert_eq!(
        of_copy("upstream/grimp/PIN.toml"),
        Some(("grimp", "PIN.toml"))
    );
    for path in [
        "upstream/ledger.toml",
        "upstream/grimp",
        "upstream/grimp/",
        "upstream//PIN.toml",
        "tools/upstream/grimp/PIN.toml",
    ] {
        assert_eq!(of_copy(path), None, "{path}");
    }
}

/// A pin moves when its file is among the changed paths and is still there.
///
/// Scenario: the changed set holds the pin of `grimp`, the pin of
/// `import-linter` as deleted, a file named `PIN.toml` deeper in a third
/// copy, and a test file.
///
/// Expected behavior:
/// - `grimp` alone has a pin that moved.
#[test]
fn a_pin_moves_when_its_file_changed_and_is_still_there() {
    let paths = [
        kept("upstream/grimp/PIN.toml"),
        deleted("upstream/import-linter/PIN.toml"),
        kept("upstream/other/tests/PIN.toml"),
        kept("upstream/other/tests/test_a.py"),
    ];

    assert_eq!(moved(&paths), ["grimp"]);
}

/// A file of a copy that changes without its pin is a finding at the file.
///
/// Scenario: against `main`, a file of data of `grimp` changed and a test file of
/// `grimp` was deleted; the pin of `import-linter` moved, with one of its
/// files; the ledger and a file outside `upstream/` changed too.
///
/// Expected behavior:
/// - one finding for each of the two files of `grimp`, at its first line,
///   which names the base, the copy and the pin that did not move;
/// - none for the files of `import-linter`, whose pin moved, for a pin
///   itself, for the ledger, or for the file outside `upstream/`.
#[test]
fn a_file_of_a_copy_that_changes_without_its_pin_is_a_finding_at_the_file() {
    let paths = [
        kept("tools/xtask/src/lib.rs"),
        kept("upstream/grimp/tests/assets/graph.json"),
        deleted("upstream/grimp/tests/test_graph.py"),
        kept("upstream/import-linter/PIN.toml"),
        kept("upstream/import-linter/tests/test_contracts.py"),
        kept("upstream/ledger.toml"),
    ];

    let fix = "Restore the file as the commit of the pin holds it; a copy changes only in the change that moves its pin.";
    let said = "The change against `main` touches this file of the copy `grimp`, and does not move the copy's pin, `upstream/grimp/PIN.toml`.";
    assert_eq!(
        printed(&unpinned("main", &paths)),
        [
            format!("[UPSTREAM-001] upstream/grimp/tests/assets/graph.json:1: {said} — fix: {fix}"),
            format!("[UPSTREAM-001] upstream/grimp/tests/test_graph.py:1: {said} — fix: {fix}"),
        ]
    );
}

/// A pin that is deleted has not moved, and a pin alone is no finding.
///
/// Scenario: the pin of `grimp` is deleted with one of its files; then the
/// pin of `grimp` is the one changed path.
///
/// Expected behavior:
/// - the first is one finding, for the file;
/// - the second is none.
#[test]
fn a_deleted_pin_has_not_moved_and_a_pin_alone_is_no_finding() {
    let gone = [
        deleted("upstream/grimp/PIN.toml"),
        deleted("upstream/grimp/tests/test_graph.py"),
    ];

    let paths: Vec<String> = unpinned("main", &gone)
        .into_iter()
        .map(|finding| finding.path)
        .collect();

    assert_eq!(paths, ["upstream/grimp/tests/test_graph.py"]);
    assert_eq!(
        unpinned("main", &[kept("upstream/grimp/PIN.toml")]),
        Vec::new()
    );
}

/// A row never goes back to `not yet covered`.
///
/// Scenario: at `main` the ledger held a covered row, a row that does not
/// apply and a row not yet covered; the change holds all three as not yet
/// covered, at lines 3, 4 and 5, and moves the copy's pin.
///
/// Expected behavior:
/// - one finding at line 3, which says the row was `covered`;
/// - one at line 4, which says it was `does not apply`;
/// - none for the row that was not yet covered, and the moved pin excuses
///   neither of the two.
#[test]
fn a_row_never_goes_back_to_not_yet_covered() {
    let was = [
        row("grimp", "test_a", covered(), 3),
        row("grimp", "test_b", does_not_apply(), 4),
        row("grimp", "test_c", State::NotYetCovered, 5),
    ];
    let rows = [
        row("grimp", "test_a", State::NotYetCovered, 3),
        row("grimp", "test_b", State::NotYetCovered, 4),
        row("grimp", "test_c", State::NotYetCovered, 5),
    ];

    let found = regressions("main", &was, &rows, &["grimp".to_owned()]);

    let fix = "Restore the state that the row had; a row never goes back to `not yet covered`.";
    assert_eq!(
        printed(&found),
        [
            format!(
                "[UPSTREAM-001] upstream/ledger.toml:3: The row `test_a` went back to `not yet covered`: at `main` it was `covered`. — fix: {fix}"
            ),
            format!(
                "[UPSTREAM-001] upstream/ledger.toml:4: The row `test_b` went back to `not yet covered`: at `main` it was `does not apply`. — fix: {fix}"
            ),
        ]
    );
}

/// A row moves between the other states, and leaves `not yet covered`,
/// freely.
///
/// Scenario: at `main` one row was covered, one did not apply and one was
/// not yet covered; the change holds the first as not applying, the second
/// as covered and the third as covered, and moves no pin.
///
/// Expected behavior:
/// - no finding.
#[test]
fn a_row_moves_between_the_other_states_and_leaves_not_yet_covered_freely() {
    let was = [
        row("grimp", "test_a", covered(), 3),
        row("grimp", "test_b", does_not_apply(), 4),
        row("grimp", "test_c", State::NotYetCovered, 5),
    ];
    let rows = [
        row("grimp", "test_a", does_not_apply(), 3),
        row("grimp", "test_b", covered(), 4),
        row("grimp", "test_c", covered(), 5),
    ];

    assert_eq!(regressions("main", &was, &rows, &[]), Vec::new());
}

/// The rows of a copy that are not yet covered rise only in the change that
/// moves its pin.
///
/// Scenario: the base holds one row of `grimp`. The change adds a row not
/// yet covered to `grimp`, at line 4, a row not yet covered to
/// `import-linter`, at line 7, and a covered row to `grimp`; it moves the
/// pin of `import-linter` alone.
///
/// Expected behavior:
/// - one finding at line 4, for the row added to `grimp`, which names the
///   pin that did not move;
/// - none for the row of `import-linter`, whose pin moved;
/// - none for the row that is added as covered.
#[test]
fn the_rows_not_yet_covered_rise_only_in_the_change_that_moves_the_pin() {
    let was = [row("grimp", "test_a", State::NotYetCovered, 3)];
    let rows = [
        row("grimp", "test_a", State::NotYetCovered, 3),
        row("grimp", "test_b", State::NotYetCovered, 4),
        row("grimp", "test_c", covered(), 5),
        row("import-linter", "test_d", State::NotYetCovered, 7),
    ];

    let found = regressions("main", &was, &rows, &["import-linter".to_owned()]);

    assert_eq!(
        printed(&found),
        [
            "[UPSTREAM-001] upstream/ledger.toml:4: The change against `main` adds the row `test_b` as `not yet covered`, and does not move `upstream/grimp/PIN.toml`. — fix: Add the row as `covered` or as `does not apply`; the rows of a copy that are not yet covered rise only in the change that moves its pin."
        ]
    );
}

/// A row is the row of a test by its copy, its file and its name together.
///
/// Scenario: at `main` a covered row `test_a` of `grimp`. The change keeps
/// it covered, and holds a row not yet covered of the same name in
/// `import-linter`, and one of the same name in another file of `grimp`;
/// the pins of both copies move.
///
/// Expected behavior:
/// - no finding: each of the two is another test's row, added with its
///   pin, and did not go back.
#[test]
fn a_row_is_the_row_of_a_test_by_its_copy_its_file_and_its_name() {
    let was = [row("grimp", "test_a", covered(), 3)];
    let elsewhere = Row {
        file: "tests/test_layers.py".to_owned(),
        ..row("grimp", "test_a", State::NotYetCovered, 9)
    };
    let rows = [
        row("grimp", "test_a", covered(), 3),
        row("import-linter", "test_a", State::NotYetCovered, 6),
        elsewhere,
    ];
    let moved = ["grimp".to_owned(), "import-linter".to_owned()];

    assert_eq!(regressions("main", &was, &rows, &moved), Vec::new());
}
