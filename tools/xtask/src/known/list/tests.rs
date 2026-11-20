// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the list's reader, over a roster of one stand-in stage.

use super::{Covers, NEVER, Producer, producer_of, quoted_key, read};

/// A stage that stands in for those whose findings the list may hold.
const ROSTER: [Producer; 1] = [Producer {
    stage: "stand-in",
    lints: &["STRUCT-001", "TEST-017"],
    sized: &["STRUCT-001"],
    covers: Covers::Workspace,
}];

/// A list with one row of each form.
const LIST: &str = r#"# SPDX-License-Identifier: MIT OR Apache-2.0
[STRUCT-001]
"crates/x/src/big.rs" = { size = 612, reason = "the parser's table, split in its own change" }

[TEST-017]
"crates/x/src/lib.rs: fn the_parser_runs() {" = "a smoke test of the parser, kept until it has a reader"
"#;

/// A row of each form reads with its line, its name and its path.
///
/// Scenario: a list with one row of a lint of sizes and one row of another
/// lint, both of which the roster's stage produces.
///
/// Expected behavior:
/// - no fault;
/// - two entries, each named by its lint and its quoted key, at its own
///   line, the first with its size.
#[test]
fn a_row_of_each_form_reads_with_its_line_and_its_name() {
    let list = read(LIST, &ROSTER);

    assert_eq!(list.faults, []);
    let found: Vec<(String, Option<u64>, u32, &str)> = list
        .entries
        .iter()
        .map(|entry| (entry.name(), entry.size, entry.line, entry.path()))
        .collect();
    assert_eq!(
        found,
        [
            (
                "STRUCT-001 \"crates/x/src/big.rs\"".to_owned(),
                Some(612),
                3,
                "crates/x/src/big.rs"
            ),
            (
                "TEST-017 \"crates/x/src/lib.rs: fn the_parser_runs() {\"".to_owned(),
                None,
                6,
                "crates/x/src/lib.rs"
            ),
        ]
    );
}

/// A lint that may never be listed is refused at its table, whatever its
/// rows.
///
/// Scenario: a list with a table of `KNOWN-001` and a table of `TEST-016`,
/// each with one row.
///
/// Expected behavior:
/// - one `[known]` finding at each table's line, with what to do instead;
/// - no entry is read.
#[test]
fn a_lint_that_may_never_be_listed_is_refused_at_its_table_whatever_its_rows() {
    let list = read(
        "[KNOWN-001]\n\"known.toml: x\" = \"long\"\n\n[TEST-016]\n\"a.rs: fn f() {\" = \"old\"\n",
        &ROSTER,
    );

    let found: Vec<String> = list.faults.iter().map(ToString::to_string).collect();
    assert_eq!(
        found,
        [
            "[known] known.toml:1: `KNOWN-001` guards this list, so an entry of it would admit the growth it refuses. — fix: Remove the table, and answer `KNOWN-001` with a `Known-Finding` trailer that names the entry.",
            "[known] known.toml:4: `TEST-016` guards the tests, and a commit answers it, never this list. — fix: Remove the table, and answer `TEST-016` with a `Test-Change` trailer that names the test.",
        ]
    );
    assert_eq!(list.entries, []);
}

/// A lint that no stage of the roster produces is a fault at its table, and
/// none of its rows is read.
///
/// Scenario: a list with one table of a Clippy lint, read with the stand-in's
/// roster and then with an empty one.
///
/// Expected behavior:
/// - one `[known]` finding at the table, which names the lints the list
///   holds, or says that it may hold none;
/// - no entry is read, so that the table gives that one finding alone.
#[test]
fn a_lint_that_no_stage_of_the_roster_produces_is_a_fault_and_its_rows_are_not_read() {
    let text = "[\"clippy::too_many_lines\"]\n\"a.rs: fn f() {\" = \"long\"\n";

    let list = read(text, &ROSTER);
    let alone = read(text, &[]);

    assert_eq!(
        list.faults
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<String>>(),
        [
            "[known] known.toml:1: No stage that judges this list produces `clippy::too_many_lines`, so an entry of it could never be found stale, and the list would not shrink. The list holds `STRUCT-001` and `TEST-017` alone. — fix: Remove the table. Suppress a lint of the compiler, Clippy or rustdoc where it fires, with `#[expect(<lint>, reason = \"…\")]`, and fix any other finding."
        ]
    );
    assert_eq!(
        alone.faults.first().map(|fault| fault.message.as_str()),
        Some(
            "No stage that judges this list produces `clippy::too_many_lines`, so an entry of it could never be found stale, and the list would not shrink. The list may hold no lint."
        )
    );
    assert_eq!((list.entries, alone.entries), (Vec::new(), Vec::new()));
}

/// No lint that may never be listed has a stage that judges it.
///
/// Scenario: a roster whose stage claims every lint of `NEVER` beside its
/// own.
///
/// Expected behavior:
/// - no lint of `NEVER` has a producer;
/// - the stage's own lint has one.
#[test]
fn no_lint_that_may_never_be_listed_has_a_stage_that_judges_it() {
    let greedy = [Producer {
        stage: "greedy",
        lints: &["KNOWN-001", "TEST-016", "known", "TEST-017"],
        sized: &[],
        covers: Covers::Workspace,
    }];

    for (never, _, _) in NEVER {
        assert_eq!(producer_of(&greedy, never), None, "{never}");
    }
    assert_eq!(
        producer_of(&greedy, "TEST-017").map(|producer| producer.stage),
        Some("greedy")
    );
}

/// A row of the wrong form is a fault at its line, and the others read.
///
/// Scenario: a list whose rows are, in turn: a size lint's row with no size,
/// a good one, one of size zero, one with a third field, a key with no line,
/// a reason that is no string, a blank reason, a key with no path, and a key
/// with no text after its path.
///
/// Expected behavior:
/// - eight faults, each at its row's line, each naming the entry and its
///   form;
/// - the one good row is the one entry.
#[test]
fn a_row_of_the_wrong_form_is_a_fault_at_its_line_and_the_others_read() {
    let list = read(
        "[STRUCT-001]\n\"a.rs\" = \"no size\"\n\"b.rs\" = { size = 600, reason = \"kept\" }\n\"c.rs\" = { size = 0, reason = \"x\" }\n\"d.rs\" = { size = 600, reason = \"kept\", more = 1 }\n\n[TEST-017]\n\"a.rs\" = \"no line\"\n\"a.rs: fn f() {\" = 3\n\"a.rs: fn g() {\" = \" \"\n\": fn h() {\" = \"kept\"\n\"a.rs: \" = \"kept\"\n",
        &ROSTER,
    );

    let lines: Vec<String> = list
        .faults
        .iter()
        .map(|fault| format!("{}: {}", fault.line, fault.message))
        .collect();
    assert_eq!(
        lines,
        [
            "2: The entry `STRUCT-001 \"a.rs\"` is not `{ size = <n>, reason = \"…\" }`, the form of a lint of sizes.",
            "4: The entry `STRUCT-001 \"c.rs\"` is not `{ size = <n>, reason = \"…\" }`, the form of a lint of sizes.",
            "5: The entry `STRUCT-001 \"d.rs\"` is not `{ size = <n>, reason = \"…\" }`, the form of a lint of sizes.",
            "8: The key `TEST-017 \"a.rs\"` names no line of a file.",
            "9: The entry `TEST-017 \"a.rs: fn f() {\"` is not a reason in quotes.",
            "10: The entry `TEST-017 \"a.rs: fn g() {\"` gives no reason.",
            "11: The key `TEST-017 \": fn h() {\"` names no line of a file.",
            "12: The key `TEST-017 \"a.rs: \"` names no line of a file.",
        ]
    );
    assert_eq!(list.entries.len(), 1);
}

/// A lint whose value is no table is a fault at its line, and the tables
/// after it read.
///
/// Scenario: a list that opens with `TEST-017 = 3`, and then holds a table of
/// a lint of sizes with one good row.
///
/// Expected behavior:
/// - one fault, at line 1, that says the lint is not a table;
/// - the good row is the one entry.
#[test]
fn a_lint_whose_value_is_no_table_is_a_fault_at_its_line() {
    let list = read(
        "TEST-017 = 3\n\n[STRUCT-001]\n\"b.rs\" = { size = 600, reason = \"kept\" }\n",
        &ROSTER,
    );

    assert_eq!(
        list.faults
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<String>>(),
        [
            "[known] known.toml:1: `TEST-017` is not a table of a lint's entries. — fix: Write it as `[<lint>]`, with one row for each key."
        ]
    );
    assert_eq!(list.entries.len(), 1);
}

/// Text that is not TOML is one fault at its line.
///
/// Scenario: a list whose second line holds a key and no value.
///
/// Expected behavior:
/// - exactly one fault, at line 2.
#[test]
fn text_that_is_not_toml_is_one_fault_at_its_line() {
    let list = read("[TEST-017]\n\"a.rs: x\" = \n", &ROSTER);

    assert_eq!(list.faults.len(), 1);
    assert_eq!(list.faults.first().map(|fault| fault.line), Some(2));
}

/// A key is quoted as TOML spells a basic string.
///
/// Scenario: a key that holds quotes and a backslash, a key that holds a tab
/// and a control character, a key that holds three spaces in a row, a key
/// that holds a no-break space, an ideographic space and a line separator,
/// and a key quoted and then read back from a list.
///
/// Expected behavior:
/// - each quote and the backslash are escaped;
/// - the tab is `\t`, and the control character its `\u` form;
/// - each space that follows a space is its `\u` form, and so is every
///   other white-space character, so that the quoted key holds no white
///   space but single plain spaces;
/// - the list reads each quoted key back as the key itself.
#[test]
fn a_key_is_quoted_as_toml_spells_a_basic_string() {
    assert_eq!(
        quoted_key(r#"a.rs: let s = "x\y";"#),
        r#""a.rs: let s = \"x\\y\";""#
    );
    assert_eq!(quoted_key("a.rs:\tx\u{1}"), r#""a.rs:\tx\u0001""#);
    assert_eq!(
        quoted_key("a.rs: x   = 1;"),
        r#""a.rs: x \u0020\u0020= 1;""#
    );
    assert_eq!(
        quoted_key("a.rs: a\u{a0}b\u{3000}c\u{2028}d \u{a0} e"),
        r#""a.rs: a\u00A0b\u3000c\u2028d \u00A0 e""#
    );
    for key in [
        "a.rs: \"q\"",
        "a.rs: x   = 1;",
        "a.rs: a\u{a0}b\u{3000}c\td",
    ] {
        let list = read(
            &format!("[TEST-017]\n{} = \"kept\"\n", quoted_key(key)),
            &ROSTER,
        );
        assert_eq!(
            list.entries.first().map(|entry| entry.key.as_str()),
            Some(key)
        );
    }
}
