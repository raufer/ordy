// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the far side's silence may and may not become: a note that states
//! no exit the run does not give, and no clean run once a unit fired.

use serde_json::{Value, json};
use xtask::finding::Exit;

use super::{REFUSED, SILENT, failing};
use crate::fake::{Answer, exits, tool_lines};
use crate::semantic::far::{Far, HEAD, PATH, RULE, notes, ran, report};

/// The note of `run` that says that the far side did not answer.
fn unanswered(run: &crate::fake::Run) -> Vec<&str> {
    notes(run)
        .into_iter()
        .filter(|note| note.starts_with("the far side did not answer"))
        .collect()
}

/// A note states exit 3 only where the run gives it.
///
/// Scenario: the scan of a change's one file ends with perch's recorded
/// words for a refused connection, and nothing fires. The members are
/// three trees: one with the stand-in rule alone; one where a second rule
/// file holds a rule with a key that the tool does not read, a finding of
/// the command's own; and one whose change edits a second file, the scan
/// of which ends with perch's words for a refused key. The run enforces.
///
/// Expected behavior:
/// - the first exits 3, and its note says that nothing had fired and that
///   the run fails open, with exit 3;
/// - the second exits 1, and its note says that the far side did not
///   answer, and names no exit;
/// - the third exits 2, and its note names no exit either.
#[test]
fn a_note_states_exit_3_only_where_the_run_gives_it() {
    let silent = || {
        Far::changed(RULE, HEAD)
            .later(|fake| fake.with_var("IMPORTA_SEMANTIC", "enforce"))
            .scanning("The head.", failing(SILENT[0]))
    };
    let faulty =
        "- name: OTHER-RULE\n  min: 70\n  gate: false\n  ensure: It holds.\n  severity: high\n";
    let alone = silent();
    let with_fault = silent().later(|fake| fake.with_file("/r/.perch/rules/other.yaml", faulty));
    let with_failure = silent()
        .later(|fake| {
            fake.in_git(&format!("M\0{PATH}\0M\0crates/b/src/lib.rs\0"), "")
                .with_file("/r/crates/b/src/lib.rs", "// The other.\n")
        })
        .scanning("The other.", failing(REFUSED[0]));
    let said = "perch said of `crates/a/src/lib.rs`: perch: nothing could be read: 4 failed; last error: fetch failed";

    let (first, second, third) = (
        ran("semantic", &alone),
        ran("semantic", &with_fault),
        ran("semantic", &with_failure),
    );

    assert_eq!(first.exit, Exit::Unanswered);
    assert_eq!(
        unanswered(&first),
        [format!(
            "the far side did not answer, and nothing had fired: the run fails open, with exit 3. {said}"
        )]
    );
    assert_eq!(second.exit, Exit::Findings);
    assert_eq!(
        unanswered(&second),
        [format!("the far side did not answer. {said}")]
    );
    assert_eq!(third.exit, Exit::ToolFailed);
    assert_eq!(
        unanswered(&third),
        [format!("the far side did not answer. {said}")]
    );
}

/// Rows of another file are a failed tool, and never a clean run.
///
/// Scenario: the scan of a change's one file ends with exit 0 and a report
/// whose one row, at 99%, names another file than the one scanned. The run
/// enforces.
///
/// Expected behavior:
/// - the exit is 2, and nothing is printed on standard output;
/// - the one failure is of `perch`: the report cannot be read, since it
///   holds a row of the other file.
#[test]
fn rows_of_another_file_are_a_failed_tool_and_never_a_clean_run() {
    let other = report(
        "crates/a/src/other.rs",
        &[("TEST-005.outcomes", 1, &[("planted", 4, 0.99)])],
    );
    let far = Far::changed(RULE, HEAD)
        .later(|fake| fake.with_var("IMPORTA_SEMANTIC", "enforce"))
        .scanning("The head.", exits(0, &other));

    let run = ran("semantic", &far);

    assert_eq!((run.exit, run.out.len()), (Exit::ToolFailed, 0));
    let failed = tool_lines(&run.err);
    assert_eq!(failed.len(), 1, "{failed:?}");
    assert!(
        failed[0].starts_with("tool `perch` failed: The report of the scan of `crates/a/src/lib.rs` cannot be read: `run.broken` holds a row of `crates/a/src/other.rs`, and the scan was of `crates/a/src/lib.rs`."),
        "{}",
        failed[0]
    );
}

/// A request that failed beside a unit that fired never fails open.
///
/// Scenario: the scan of a change's one file ends with exit 0 and a report
/// that lists the one test and, under `run.failed`, a request that the far
/// side did not answer. The members are the test's two answers: 86%, which
/// fires under the floor of 70, and 20%, which is quiet. The run enforces.
///
/// Expected behavior:
/// - at 86% the exit is 2: the one failure is of `perch`, that the far
///   side stopped answering after 1 unit fired;
/// - at 20% the exit is 3, with no failed tool: nothing had fired.
#[test]
fn a_request_that_failed_beside_a_unit_that_fired_never_fails_open() {
    let partly = |sure: f64| -> Answer {
        let whole = report(PATH, &[("TEST-005.outcomes", 1, &[("planted", 4, sure)])]);
        let mut whole: Value = serde_json::from_str(&whole).expect("the report is JSON");
        let run = whole.get_mut("run").expect("the report holds a run");
        *run.get_mut("failed").expect("a list") = json!([{ "error": "fetch failed" }]);
        exits(0, &whole.to_string())
    };
    let asked = |sure: f64| {
        Far::changed(RULE, HEAD)
            .later(|fake| fake.with_var("IMPORTA_SEMANTIC", "enforce"))
            .scanning("The head.", partly(sure))
    };

    let (fired, quiet) = (ran("semantic", &asked(0.86)), ran("semantic", &asked(0.20)));

    assert_eq!(fired.exit, Exit::ToolFailed);
    let failed = tool_lines(&fired.err);
    assert_eq!(failed.len(), 1, "{failed:?}");
    assert!(
        failed[0].starts_with("tool `perch` failed: The far side stopped answering after 1 unit(s) fired, so the run cannot say which of them the change brought. The scan of `crates/a/src/lib.rs` left 1 unit(s) unread: fetch failed"),
        "{}",
        failed[0]
    );
    assert_eq!(quiet.exit, Exit::Unanswered);
    assert_eq!(tool_lines(&quiet.err), [""; 0]);
}
