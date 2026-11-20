// SPDX-License-Identifier: MIT OR Apache-2.0
use std::collections::BTreeMap;

use super::{of_copy, pin_of, regressions, unpinned};
use crate::changed::Changed;
use crate::upstream::ledger::{Row, State};
use crate::upstream::moved::Leave;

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

/// What a change may do to each of the copies named, by name.
fn leaves(named: &[(&str, Leave)]) -> BTreeMap<String, Leave> {
    named
        .iter()
        .map(|(copy, leave)| ((*copy).to_owned(), leave.clone()))
        .collect()
}

/// The leave of a copy whose pin's `commit` stands and whose `omitted`
/// gained `may_leave` and lost `may_come`.
fn stands(may_leave: &[&str], may_come: &[&str]) -> Leave {
    let owned = |paths: &[&str]| paths.iter().map(|path| (*path).to_owned()).collect();
    Leave::Stands {
        may_leave: owned(may_leave),
        may_come: owned(may_come),
    }
}

/// The one message and the one fix of a file that a change may not touch.
const UNMOVED: &str = "The change against `main` touches this file of the copy `grimp`, and does not move the copy's pin, `upstream/grimp/PIN.toml`, to another commit.";
const RESTORE: &str = "Restore the file as the commit of the pin holds it; a copy changes only in the change that moves its pin to another commit, but for a file that the pin's `omitted` gains or loses.";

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

/// The pin of a copy is `PIN.toml` in the copy's folder.
///
/// Scenario: the copy `grimp`.
///
/// Expected behavior:
/// - its pin is `upstream/grimp/PIN.toml`.
#[test]
fn the_pin_of_a_copy_is_in_the_copy_s_folder() {
    assert_eq!(pin_of("grimp"), "upstream/grimp/PIN.toml");
}

/// A file of a copy that did not move is a finding at the file, whether or
/// not the change touches the copy's pin.
///
/// Scenario: against `main`, the pin of `grimp` is among the changed paths
/// and its `commit` stands; a file of data of `grimp` changed and a test
/// file of `grimp` was deleted. `import-linter` moved, with one of its
/// files. The ledger and a file outside `upstream/` changed too.
///
/// Expected behavior:
/// - one finding for each of the two files of `grimp`, at its first line,
///   which names the base, the copy and the pin that did not move to
///   another commit;
/// - none for the file of `import-linter`, which moved, for either pin
///   itself, for the ledger, or for the file outside `upstream/`.
#[test]
fn a_file_of_a_copy_that_did_not_move_is_a_finding_at_the_file() {
    let paths = [
        kept("tools/xtask/src/lib.rs"),
        kept("upstream/grimp/PIN.toml"),
        kept("upstream/grimp/tests/assets/graph.json"),
        deleted("upstream/grimp/tests/test_graph.py"),
        kept("upstream/import-linter/PIN.toml"),
        kept("upstream/import-linter/tests/test_contracts.py"),
        kept("upstream/ledger.toml"),
    ];
    let leaves = leaves(&[("grimp", Leave::none()), ("import-linter", Leave::Moved)]);

    assert_eq!(
        printed(&unpinned("main", &paths, &leaves)),
        [
            format!(
                "[UPSTREAM-001] upstream/grimp/tests/assets/graph.json:1: {UNMOVED} — fix: {RESTORE}"
            ),
            format!(
                "[UPSTREAM-001] upstream/grimp/tests/test_graph.py:1: {UNMOVED} — fix: {RESTORE}"
            ),
        ]
    );
}

/// A copy of which nothing is known may not change, and a pin alone is no
/// finding.
///
/// Scenario: a file of `grimp` is deleted and a file of it is added, and no
/// leave is known for `grimp`; then the pin of `grimp` is the one changed
/// path, changed and then deleted.
///
/// Expected behavior:
/// - the first is one finding for each of the two files;
/// - the pin alone is none, changed or deleted.
#[test]
fn a_copy_of_which_nothing_is_known_may_not_change_and_a_pin_alone_is_no_finding() {
    let touched = [
        kept("upstream/grimp/tests/test_added.py"),
        deleted("upstream/grimp/tests/test_graph.py"),
    ];

    let paths: Vec<String> = unpinned("main", &touched, &BTreeMap::new())
        .into_iter()
        .map(|finding| finding.path)
        .collect();

    assert_eq!(
        paths,
        [
            "upstream/grimp/tests/test_added.py",
            "upstream/grimp/tests/test_graph.py"
        ]
    );
    for pin in [
        kept("upstream/grimp/PIN.toml"),
        deleted("upstream/grimp/PIN.toml"),
    ] {
        assert_eq!(unpinned("main", &[pin], &BTreeMap::new()), Vec::new());
    }
}

/// A file that the pin's `omitted` gained may leave the copy, and nothing
/// else may.
///
/// Scenario: the `commit` of the pin of `grimp` stands, and its `omitted`
/// gained `tests/assets/large.json`. In turn the change: deletes that file;
/// edits that file; deletes that file and another; deletes a file of that
/// name in `import-linter`, whose pin stands with nothing gained.
///
/// Expected behavior:
/// - the deletion of the one file is no finding;
/// - the edit of it is one, since an entry gained lets its file leave and
///   not change;
/// - the other file deleted beside it is one, and the one file is none;
/// - the file of the same name in another copy is one.
#[test]
fn a_file_that_omitted_gained_may_leave_the_copy_and_nothing_else_may() {
    let large = "upstream/grimp/tests/assets/large.json";
    let leaves = leaves(&[
        ("grimp", stands(&["tests/assets/large.json"], &[])),
        ("import-linter", Leave::none()),
    ]);
    let found = |paths: &[Changed]| -> Vec<String> {
        unpinned("main", paths, &leaves)
            .into_iter()
            .map(|finding| finding.path)
            .collect()
    };

    assert_eq!(found(&[deleted(large)]), Vec::<String>::new());
    assert_eq!(found(&[kept(large)]), [large]);
    assert_eq!(
        found(&[
            deleted(large),
            deleted("upstream/grimp/tests/assets/graph.json")
        ]),
        ["upstream/grimp/tests/assets/graph.json"]
    );
    assert_eq!(
        found(&[deleted("upstream/import-linter/tests/assets/large.json")]),
        ["upstream/import-linter/tests/assets/large.json"]
    );
}

/// A file that the pin's `omitted` lost may come to the copy, and nothing
/// else may.
///
/// Scenario: the `commit` of the pin of `grimp` stands, and its `omitted`
/// lost `tests/assets/large.json`. In turn the change: adds that file;
/// deletes a file of that name; adds that file and another.
///
/// Expected behavior:
/// - the one file added is no finding;
/// - a deletion of it is one, since an entry lost lets its file come and
///   not leave;
/// - the other file added beside it is one, and the one file is none.
#[test]
fn a_file_that_omitted_lost_may_come_to_the_copy_and_nothing_else_may() {
    let large = "upstream/grimp/tests/assets/large.json";
    let leaves = leaves(&[("grimp", stands(&[], &["tests/assets/large.json"]))]);
    let found = |paths: &[Changed]| -> Vec<String> {
        unpinned("main", paths, &leaves)
            .into_iter()
            .map(|finding| finding.path)
            .collect()
    };

    assert_eq!(found(&[kept(large)]), Vec::<String>::new());
    assert_eq!(found(&[deleted(large)]), [large]);
    assert_eq!(
        found(&[kept(large), kept("upstream/grimp/tests/test_added.py")]),
        ["upstream/grimp/tests/test_added.py"]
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
/// moves the copy.
///
/// Scenario: the base holds one row of `grimp`. The change adds a row not
/// yet covered to `grimp`, at line 4, a row not yet covered to
/// `import-linter`, at line 7, and a covered row to `grimp`; it moves
/// `import-linter` alone.
///
/// Expected behavior:
/// - one finding at line 4, for the row added to `grimp`, which names the
///   pin that did not move to another commit;
/// - none for the row of `import-linter`, which moved;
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
            "[UPSTREAM-001] upstream/ledger.toml:4: The change against `main` adds the row `test_b` as `not yet covered`, and does not move `upstream/grimp/PIN.toml` to another commit. — fix: Add the row as `covered` or as `does not apply`; the rows of a copy that are not yet covered rise only in the change that moves its pin to another commit."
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
