// SPDX-License-Identifier: MIT OR Apache-2.0
use super::{Row, State, read};

/// The three ways a row is written, which every fault of a row names.
const WRITTEN: &str = "Write the row as `{ state = \"not yet covered\" }`, as `{ state = \"covered\", path = \"<file>\", test = \"<test>\" }` or as `{ state = \"does not apply\", reason = \"<why>\" }`.";

/// The findings that a ledger gives, each as it prints; none where it reads.
fn faults(text: &str) -> Vec<String> {
    read(text)
        .err()
        .unwrap_or_default()
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// A row in each state is read under its copy and its file, at its line.
///
/// Scenario: a ledger of two copies. The first holds, in one file, a row not
/// yet covered, a covered row and a row that does not apply, the last a test
/// in a class; the second holds one row in another file.
///
/// Expected behavior:
/// - four rows, in the order of their copy, their file and their name;
/// - each carries its copy, its file, its name, its state with what the
///   state holds, and its line.
#[test]
fn a_row_in_each_state_is_read_under_its_copy_and_its_file_at_its_line() {
    let text = "# The ledger.\n\
        [grimp.\"tests/test_graph.py\"]\n\
        test_b = { state = \"not yet covered\" }\n\
        test_a = { state = \"covered\", path = \"crates/a/src/tests.rs\", test = \"tests::holds\" }\n\
        \"TestLayers::test_kept\" = { state = \"does not apply\", reason = \"It measures speed.\" }\n\
        \n\
        [import-linter.\"tests/unit/test_contracts.py\"]\n\
        test_c = { state = \"not yet covered\" }\n";

    let rows = read(text).expect("the ledger reads");

    let row = |copy: &str, file: &str, test: &str, state: State, line: u32| Row {
        copy: copy.to_owned(),
        file: file.to_owned(),
        test: test.to_owned(),
        state,
        line,
    };
    let does_not_apply = State::DoesNotApply {
        reason: "It measures speed.".to_owned(),
    };
    let covered = State::Covered {
        path: "crates/a/src/tests.rs".to_owned(),
        test: "tests::holds".to_owned(),
    };
    let (graph, contracts) = ("tests/test_graph.py", "tests/unit/test_contracts.py");
    assert_eq!(
        rows,
        [
            row("grimp", graph, "TestLayers::test_kept", does_not_apply, 5),
            row("grimp", graph, "test_a", covered, 4),
            row("grimp", graph, "test_b", State::NotYetCovered, 3),
            row(
                "import-linter",
                contracts,
                "test_c",
                State::NotYetCovered,
                8
            ),
        ]
    );
}

/// A state is spelt as the ledger spells it.
///
/// Scenario: each of the three states.
///
/// Expected behavior:
/// - `not yet covered`, `covered` and `does not apply`.
#[test]
fn a_state_is_spelt_as_the_ledger_spells_it() {
    let covered = State::Covered {
        path: "a.rs".to_owned(),
        test: "t".to_owned(),
    };
    let does_not_apply = State::DoesNotApply {
        reason: "Why.".to_owned(),
    };

    assert_eq!(State::NotYetCovered.word(), "not yet covered");
    assert_eq!(covered.word(), "covered");
    assert_eq!(does_not_apply.word(), "does not apply");
}

/// A ledger with no row reads as no row.
///
/// Scenario: a ledger that holds a comment alone.
///
/// Expected behavior:
/// - it reads, and holds no row.
#[test]
fn a_ledger_with_no_row_reads_as_no_row() {
    assert_eq!(read("# No copy yet.\n"), Ok(Vec::new()));
}

/// A test written twice is refused by TOML itself, at the second row.
///
/// Scenario: one file's table holds the key `test_a` on its second and on
/// its third line.
///
/// Expected behavior:
/// - one finding, at line 3, which says that the ledger is not TOML that can
///   be read, with the fix that a key is written once;
/// - no row is read.
#[test]
fn a_test_written_twice_is_refused_at_the_second_row() {
    let text = "[grimp.\"tests/test_graph.py\"]\n\
        test_a = { state = \"not yet covered\" }\n\
        test_a = { state = \"not yet covered\" }\n";

    let said = faults(text);

    assert_eq!(said.len(), 1, "{said:?}");
    assert!(
        said[0].starts_with(
            "[UPSTREAM-001] upstream/ledger.toml:3: The ledger is not TOML that can be read: "
        ),
        "{said:?}"
    );
    assert!(
        said[0].ends_with(
            " — fix: Correct the TOML at this line; a test has one row, and a key is written once."
        ),
        "{said:?}"
    );
}

/// A copy or a file that is not a table is a fault at its line.
///
/// Scenario: a ledger whose copy `grimp` is a number; then one whose file
/// `tests/a.py`, on the second line, is a text.
///
/// Expected behavior:
/// - the first is one finding at line 1, which names the copy and says how
///   the rows of a copy are written;
/// - the second is one finding at line 2, which names the file.
#[test]
fn a_copy_or_a_file_that_is_not_a_table_is_a_fault_at_its_line() {
    assert_eq!(
        faults("grimp = 1\n"),
        [
            "[UPSTREAM-001] upstream/ledger.toml:1: `grimp` is not a table of a copy's files. — fix: Write the rows of a copy under `[<copy>.\"<file>\"]`, one table for each file."
        ]
    );
    assert_eq!(
        faults("[grimp]\n\"tests/a.py\" = \"not yet covered\"\n"),
        [
            "[UPSTREAM-001] upstream/ledger.toml:2: `tests/a.py` is not a table of a file's rows. — fix: Write the rows of a file under `[<copy>.\"<file>\"]`, one row for each test function."
        ]
    );
}

/// A row that is not written as one of the three states is a fault at its
/// line, which says how a row is written.
///
/// Scenario: under one file, on line 2, in turn: a row that is a text; a row
/// whose `path` is a number; a row whose `reason` is blank; a row with no
/// `state`; and a row whose state is `done`.
///
/// Expected behavior:
/// - each is one finding at line 2 that names the row and what it lacks,
///   with the three ways a row is written as its fix.
#[test]
fn a_row_that_is_not_written_as_a_state_is_a_fault_at_its_line() {
    let said = |row: &str| faults(&format!("[grimp.\"tests/a.py\"]\ntest_a = {row}\n"));
    let expected =
        |what: &str| format!("[UPSTREAM-001] upstream/ledger.toml:2: {what} — fix: {WRITTEN}");

    assert_eq!(
        said("\"not yet covered\""),
        [expected("The row `test_a` is not a table with a `state`.")]
    );
    assert_eq!(
        said("{ state = \"covered\", path = 3, test = \"t\" }"),
        [expected("The row `test_a` gives `path` no text.")]
    );
    assert_eq!(
        said("{ state = \"does not apply\", reason = \" \" }"),
        [expected("The row `test_a` gives `reason` no text.")]
    );
    assert_eq!(
        said("{ reason = \"It measures speed.\" }"),
        [expected("The row `test_a` states no `state`.")]
    );
    assert_eq!(
        said("{ state = \"done\" }"),
        [expected(
            "The row `test_a` states `done`, which is no state of a row."
        )]
    );
}

/// A row holds the keys of its state, and no other.
///
/// Scenario: under one file, on line 2, in turn: a row not yet covered that
/// gives a reason; a covered row with no `test`; a covered row with no
/// `path`; a covered row that also gives a reason; a row that does not apply
/// and gives no reason; and one that does not apply and names a `path`.
///
/// Expected behavior:
/// - each is one finding at line 2 that names the row, its state and the
///   keys it holds, in the order of their names.
#[test]
fn a_row_holds_the_keys_of_its_state_and_no_other() {
    let said = |row: &str| faults(&format!("[grimp.\"tests/a.py\"]\ntest_a = {row}\n"));
    let expected = |state: &str, held: &str| {
        format!(
            "[UPSTREAM-001] upstream/ledger.toml:2: The row `test_a` is `{state}` and holds {held}, which are not the keys of that state. — fix: {WRITTEN}"
        )
    };

    assert_eq!(
        said("{ state = \"not yet covered\", reason = \"Why.\" }"),
        [expected("not yet covered", "`reason` and `state`")]
    );
    assert_eq!(
        said("{ state = \"covered\", path = \"a.rs\" }"),
        [expected("covered", "`path` and `state`")]
    );
    assert_eq!(
        said("{ state = \"covered\", test = \"t\" }"),
        [expected("covered", "`state` and `test`")]
    );
    assert_eq!(
        said("{ state = \"covered\", path = \"a.rs\", test = \"t\", reason = \"Why.\" }"),
        [expected("covered", "`path`, `reason`, `state` and `test`")]
    );
    assert_eq!(
        said("{ state = \"does not apply\" }"),
        [expected("does not apply", "`state`")]
    );
    assert_eq!(
        said("{ state = \"does not apply\", reason = \"Why.\", path = \"a.rs\" }"),
        [expected("does not apply", "`path`, `reason` and `state`")]
    );
}

/// A ledger with a fault gives its faults, and no row.
///
/// Scenario: a ledger with one row that reads and, after it, two rows that
/// do not.
///
/// Expected behavior:
/// - two findings, at lines 3 and 4, and no row.
#[test]
fn a_ledger_with_a_fault_gives_its_faults_and_no_row() {
    let text = "[grimp.\"tests/a.py\"]\n\
        test_a = { state = \"not yet covered\" }\n\
        test_b = { state = \"done\" }\n\
        test_c = 1\n";

    let faults = read(text).expect_err("two rows do not read");

    let lines: Vec<u32> = faults.iter().map(|fault| fault.line).collect();
    assert_eq!(lines, [3, 4]);
}
