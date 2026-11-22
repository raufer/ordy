// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each exit of `cargo xtask semantic`, and what the mode does to a finding.

use xtask::finding::Exit;

use crate::fake::{Answer, Fake, exits, tool_lines};
use crate::semantic::far::{FINDING, Far, HEAD, PATH, RULE, RULES, notes, planted, ran};

mod silence;

/// What perch 0.5.2 printed last, as recorded against a local stand-in for
/// the far side, for each way that the far side did not answer.
const SILENT: [&str; 3] = [
    "perch: nothing could be read: 4 failed; last error: fetch failed\n",
    "perch: nothing could be read: 4 failed; last error: System One request failed with HTTP 503 after four attempts\n",
    "perch: nothing could be read: 4 failed; last error: System One request failed with HTTP 429 after four attempts\n",
];

/// What it printed last for a key that the endpoint refuses, and for a
/// request that the endpoint rejects; and the same two with perch's words
/// for an outage inside what the far side sent back.
const REFUSED: [&str; 4] = [
    "perch: System One request failed with HTTP 401: {\"error\":{\"message\":\"stand-in\",\"type\":\"server_error\"}}\n",
    "perch: nothing could be read: 4 failed; last error: System One request failed with HTTP 400: {\"error\":{\"message\":\"stand-in\",\"type\":\"server_error\"}}\n",
    "perch: System One request failed with HTTP 401: {\"error\":{\"message\":\"fetch failed\"}}\n",
    "perch: nothing could be read: 4 failed; last error: System One request failed with HTTP 400: {\"error\":{\"message\":\"upstream: System One request failed with HTTP 503 after four attempts\"}}\n",
];

/// A scan that ended with exit 1 after printing `stderr`.
fn failing(stderr: &str) -> Answer {
    Answer::Exits(1, String::new(), stderr.to_owned())
}

/// With no rule in force nothing is asked, and the run is clean.
///
/// Scenario: a change edits one file in a tree whose `.perch/rules/` holds
/// no rule file, and no endpoint is named.
///
/// Expected behavior:
/// - the exit is 0;
/// - nothing is printed on standard output;
/// - the one note says that no rule is in force;
/// - no program of the far side is started.
#[test]
fn with_no_rule_in_force_nothing_is_asked_and_the_run_is_clean() {
    let far = Far::on(Fake::clean().in_git(&format!("M\0{PATH}\0"), ""));

    let run = ran("semantic", &far);

    assert_eq!((run.exit, run.exit.code()), (Exit::Clean, 0));
    assert_eq!(run.out, Vec::<String>::new());
    assert_eq!(
        notes(&run),
        ["no rule is in force: `.perch/rules/` holds none, so nothing is asked."]
    );
    assert_eq!(far.scans(), 0);
}

/// A unit that fires is a finding, and exit 1 where the run enforces.
///
/// Scenario: a change edits a file whose one test the model gives 86%
/// under a rule that gates, with a floor of 70; the base's text of the
/// file is quiet; the run is under `IMPORTA_SEMANTIC=enforce`.
///
/// Expected behavior:
/// - the exit is 1;
/// - the one line on standard output is the finding, in the tool's form:
///   the rule's id, the unit's line, the probability, the floor, the
///   rule's sentence and the two ways out;
/// - the notes count one scan of the head and one of the base, and the
///   rule's units: asked 1, broken 1.
#[test]
fn a_unit_that_fires_is_a_finding_and_exit_1_where_the_run_enforces() {
    let far = Far::changed(RULE, HEAD)
        .later(|fake| fake.with_var("IMPORTA_SEMANTIC", "enforce"))
        .scanning("The head.", planted(0.86));

    let run = ran("semantic", &far);

    assert_eq!((run.exit, run.exit.code()), (Exit::Findings, 1));
    assert_eq!(run.out, [FINDING]);
    assert_eq!(
        notes(&run),
        [
            "the change against `main`, from `0123456789ab`, holds 1 path(s), and puts 1 file(s) to a rule.",
            "perch answered 1 scan(s), with 1 request(s) for $0.000025; 0 answer(s) were kept from an earlier run.",
            "at the base, perch answered 1 scan(s), with 0 request(s) for $0.000025; 0 answer(s) were kept from an earlier run.",
            "`TEST-005.outcomes`: asked 1, broken 1, dismissed 0, inherited 0.",
        ]
    );
}

/// A run that reports prints the finding and exits 0.
///
/// Scenario: the members are the two ways to report: the variable unset,
/// and set to `report`. In each, a change's one test fires at 86% under a
/// rule that gates.
///
/// Expected behavior:
/// - each exits 0;
/// - each prints the finding on standard output;
/// - the last note of each says that the mode is `report`, and that what
///   the model found does not fail the run.
#[test]
fn a_run_that_reports_prints_the_finding_and_exits_0() {
    for mode in [None, Some("report")] {
        let far = Far::changed(RULE, HEAD)
            .later(|fake| match mode {
                Some(mode) => fake.with_var("IMPORTA_SEMANTIC", mode),
                None => fake,
            })
            .scanning("The head.", planted(0.86));

        let run = ran("semantic", &far);

        assert_eq!((run.exit, run.exit.code()), (Exit::Clean, 0), "{mode:?}");
        assert_eq!(run.out, [FINDING], "{mode:?}");
        assert_eq!(
            notes(&run).last().copied(),
            Some(
                "`IMPORTA_SEMANTIC` is `report`: what the model found is printed, and does not fail the run."
            ),
            "{mode:?}"
        );
    }
}

/// A finding of a rule that does not gate never fails a run.
///
/// Scenario: a change's one test fires at 86% under the stand-in rule
/// with `gate: false`, and the run enforces.
///
/// Expected behavior:
/// - the finding is printed on standard output;
/// - the exit is 0.
#[test]
fn a_finding_of_a_rule_that_does_not_gate_never_fails_a_run() {
    let advisory = RULE.replace("gate: true", "gate: false");
    assert_ne!(advisory, RULE);
    let far = Far::changed(&advisory, HEAD)
        .later(|fake| fake.with_var("IMPORTA_SEMANTIC", "enforce"))
        .scanning("The head.", planted(0.86));

    let run = ran("semantic", &far);

    assert_eq!(run.out, [FINDING]);
    assert_eq!((run.exit, run.exit.code()), (Exit::Clean, 0));
}

/// A unit at the floor is quiet, and one just past it fires.
///
/// Scenario: the members are two answers for the change's one test under
/// a floor of 70, with the run enforcing: 70%, the floor itself, and
/// 70.01%, the least that perch can give past it.
///
/// Expected behavior:
/// - at 70% nothing is printed, and the exit is 0;
/// - at 70.01% one finding is printed, and the exit is 1.
#[test]
fn a_unit_at_the_floor_is_quiet_and_one_just_past_it_fires() {
    for (sure, findings, exit) in [(0.70, 0, Exit::Clean), (0.7001, 1, Exit::Findings)] {
        let far = Far::changed(RULE, HEAD)
            .later(|fake| fake.with_var("IMPORTA_SEMANTIC", "enforce"))
            .scanning("The head.", planted(sure));

        let run = ran("semantic", &far);

        assert_eq!(run.out.len(), findings, "{sure}");
        assert_eq!(run.exit, exit, "{sure}");
    }
}

/// A mode that is neither `report` nor `enforce` is refused.
///
/// Scenario: a change's one test would fire, and `IMPORTA_SEMANTIC` is
/// `loud`.
///
/// Expected behavior:
/// - the exit is 2;
/// - the one failed tool is `xtask`, and its line names the variable, the
///   value and the two modes;
/// - nothing is printed on standard output, and no scan is started.
#[test]
fn a_mode_that_is_neither_report_nor_enforce_is_refused() {
    let far = Far::changed(RULE, HEAD)
        .later(|fake| fake.with_var("IMPORTA_SEMANTIC", "loud"))
        .scanning("The head.", planted(0.86));

    let run = ran("semantic", &far);

    assert_eq!((run.exit, run.exit.code()), (Exit::ToolFailed, 2));
    assert_eq!(
        tool_lines(&run.err),
        [
            "tool `xtask` failed: `IMPORTA_SEMANTIC` is `loud`, which names no mode. — fix: Set `IMPORTA_SEMANTIC` to `report` or to `enforce`, or unset it."
        ]
    );
    assert_eq!(run.out, Vec::<String>::new());
    assert_eq!(far.scans(), 0);
}

/// Each silence of the far side is exit 3 while nothing has fired.
///
/// Scenario: the members are the four ways that the far side does not
/// answer the scan of a change's one file: the launcher ends the scan at
/// its time limit, with its own exit 124; and perch ends with exit 1 after
/// the words recorded for a refused connection, for a `503` and for a
/// `429`. The run enforces.
///
/// Expected behavior:
/// - each exits 3;
/// - each prints nothing on standard output, and no failed tool;
/// - the last note of each says that the far side did not answer, that
///   nothing had fired, and that the run fails open with exit 3.
#[test]
fn each_silence_of_the_far_side_is_exit_3_while_nothing_has_fired() {
    let mut silent = vec![Answer::Exits(124, String::new(), String::new())];
    silent.extend(SILENT.iter().map(|said| failing(said)));
    for answer in silent {
        let far = Far::changed(RULE, HEAD)
            .later(|fake| fake.with_var("IMPORTA_SEMANTIC", "enforce"))
            .scanning("The head.", answer);

        let run = ran("semantic", &far);

        assert_eq!((run.exit, run.exit.code()), (Exit::Unanswered, 3));
        assert_eq!(run.out, Vec::<String>::new());
        assert_eq!(tool_lines(&run.err), Vec::<&str>::new());
        let last = notes(&run).last().copied().unwrap_or_default();
        assert!(
            last.starts_with("the far side did not answer, and nothing had fired: the run fails open, with exit 3. "),
            "{last}"
        );
    }
}

/// A key that the endpoint refuses, and a request that it rejects, are a
/// failed tool and no silence.
///
/// Scenario: the members are perch's recorded words for a `401` and for a
/// `400`, and the same two where the far side's own answer holds the words
/// `fetch failed`, or quotes a `503` after four attempts; each ends the
/// scan of a change's one file with exit 1.
///
/// Expected behavior:
/// - each exits 2;
/// - the one failed tool of each is `perch`, and its line gives the exit
///   and perch's own words;
/// - nothing is printed on standard output.
#[test]
fn a_refused_key_and_a_rejected_request_are_a_failed_tool() {
    for said in REFUSED {
        let far = Far::changed(RULE, HEAD).scanning("The head.", failing(said));

        let run = ran("semantic", &far);

        assert_eq!((run.exit, run.exit.code()), (Exit::ToolFailed, 2), "{said}");
        let failed = tool_lines(&run.err);
        assert_eq!(failed.len(), 1, "{said}");
        assert!(
            failed[0].starts_with(&format!(
                "tool `perch` failed: The scan of `{PATH}` ended with exit 1. It printed: {}",
                said.trim()
            )),
            "{}",
            failed[0]
        );
        assert_eq!(run.out, Vec::<String>::new());
    }
}

/// Silence at the base, after a unit fired at the head, is a failed tool.
///
/// Scenario: a change's one test fires at 86%, and the scan of the base's
/// text of its file ends with perch's recorded words for a `503`. The
/// members are the two modes.
///
/// Expected behavior:
/// - each exits 2, and never 3;
/// - the one failed tool is `perch`: the far side stopped answering after
///   1 unit fired, so the run cannot say which the change brought;
/// - the unit that fired is not printed as a finding.
#[test]
fn silence_at_the_base_after_a_unit_fired_is_a_failed_tool() {
    for mode in ["report", "enforce"] {
        let far = Far::changed(RULE, HEAD)
            .later(|fake| fake.with_var("IMPORTA_SEMANTIC", mode))
            .scanning("The head.", planted(0.86))
            .scanning("The base.", failing(SILENT[1]));

        let run = ran("semantic", &far);

        assert_eq!((run.exit, run.exit.code()), (Exit::ToolFailed, 2), "{mode}");
        assert_eq!(
            tool_lines(&run.err),
            [
                "tool `perch` failed: The far side stopped answering after 1 unit(s) fired, so the run cannot say which of them the change brought. perch said of `crates/a/src/lib.rs`: perch: nothing could be read: 4 failed; last error: System One request failed with HTTP 503 after four attempts. — fix: Run the command again: each answer already given is kept, and only the rest is asked."
            ],
            "{mode}"
        );
        assert_eq!(run.out, Vec::<String>::new(), "{mode}");
    }
}

/// Silence at the head, after another file's unit fired, is a failed tool.
///
/// Scenario: a change edits two files; the one test of the first fires at
/// 86%, and the scan of the second ends with perch's recorded words for a
/// refused connection.
///
/// Expected behavior:
/// - the exit is 2;
/// - the failed tool is `perch`, after 1 unit fired;
/// - nothing is printed on standard output.
#[test]
fn silence_at_the_head_after_another_file_s_unit_fired_is_a_failed_tool() {
    let far = Far::changed(RULE, HEAD)
        .later(|fake| {
            fake.in_git(&format!("M\0{PATH}\0M\0crates/b/src/lib.rs\0"), "")
                .with_file("/r/crates/b/src/lib.rs", "// The other.\n")
        })
        .scanning("The head.", planted(0.86))
        .scanning("The other.", failing(SILENT[0]));

    let run = ran("semantic", &far);

    assert_eq!((run.exit, run.exit.code()), (Exit::ToolFailed, 2));
    let failed = tool_lines(&run.err);
    assert_eq!(failed.len(), 1);
    assert!(
        failed[0].starts_with(
            "tool `perch` failed: The far side stopped answering after 1 unit(s) fired"
        ),
        "{}",
        failed[0]
    );
    assert_eq!(run.out, Vec::<String>::new());
}

/// With no endpoint named, nothing is asked and the tool has failed.
///
/// Scenario: a change's file is put to a rule, and `PERCH_BASE_URL` is
/// not set.
///
/// Expected behavior:
/// - the exit is 2;
/// - the failed tool is `perch`, and its line names the variable;
/// - no scan is started.
#[test]
fn with_no_endpoint_named_nothing_is_asked_and_the_tool_has_failed() {
    let far = Far::on(
        Fake::clean()
            .in_git(&format!("M\0{PATH}\0"), "")
            .with_file(RULES, RULE)
            .with_file(&format!("/r/{PATH}"), HEAD),
    );

    let run = ran("semantic", &far);

    assert_eq!((run.exit, run.exit.code()), (Exit::ToolFailed, 2));
    assert_eq!(
        tool_lines(&run.err),
        [
            "tool `perch` failed: `PERCH_BASE_URL` is not set, so perch has no endpoint to ask. — fix: Set `PERCH_BASE_URL` to the endpoint's address and `PERCH_API_KEY` to its key, for this command alone."
        ]
    );
    assert_eq!(far.scans(), 0);
}

/// Outside a git repository the change is unknown, and nothing is asked.
///
/// Scenario: the tree holds a rule and a file that it covers, and git
/// says that the folder is no repository.
///
/// Expected behavior:
/// - the exit is 2;
/// - the failed tool is `xtask`, and its line says that the changed set
///   is unknown;
/// - no scan is started.
#[test]
fn outside_a_git_repository_the_change_is_unknown_and_nothing_is_asked() {
    let far = Far::on(
        Fake::clean()
            .with_var("PERCH_BASE_URL", "https://far.example/systemone")
            .with_file(RULES, RULE)
            .with_file(&format!("/r/{PATH}"), HEAD),
    );

    let run = ran("semantic", &far);

    assert_eq!((run.exit, run.exit.code()), (Exit::ToolFailed, 2));
    assert_eq!(
        tool_lines(&run.err),
        [
            "tool `xtask` failed: `semantic` asks about a change against its base, and the changed set is unknown. — fix: Run it in a git checkout of the repository."
        ]
    );
    assert_eq!(far.scans(), 0);
}

/// A scan whose report is not perch's is a failed tool.
///
/// Scenario: the scan of a change's one file ends with exit 0 and prints
/// text that is no report.
///
/// Expected behavior:
/// - the exit is 2;
/// - the failed tool is `perch`, of a report that cannot be read.
#[test]
fn a_scan_whose_report_is_not_perch_s_is_a_failed_tool() {
    let far = Far::changed(RULE, HEAD).scanning("The head.", exits(0, "no report\n"));

    let run = ran("semantic", &far);

    assert_eq!((run.exit, run.exit.code()), (Exit::ToolFailed, 2));
    let failed = tool_lines(&run.err);
    assert_eq!(failed.len(), 1);
    assert!(
        failed[0].starts_with(&format!(
            "tool `perch` failed: The report of the scan of `{PATH}` cannot be read: it is not JSON ("
        )),
        "{}",
        failed[0]
    );
}

/// A failed tool outranks the far side's silence.
///
/// Scenario: a change edits two files, and nothing fires: the scan of the
/// first ends with perch's recorded words for a key that the endpoint
/// refuses, and the scan of the second with its words for a `503`.
///
/// Expected behavior:
/// - the exit is 2, the failed tool's, and not the 3 of silence;
/// - the failed tool is `perch`.
#[test]
fn a_failed_tool_outranks_the_far_side_s_silence() {
    let far = Far::changed(RULE, HEAD)
        .later(|fake| {
            fake.in_git(&format!("M\0{PATH}\0M\0crates/b/src/lib.rs\0"), "")
                .with_file("/r/crates/b/src/lib.rs", "// The other.\n")
        })
        .scanning("The head.", failing(REFUSED[0]))
        .scanning("The other.", failing(SILENT[1]));

    let run = ran("semantic", &far);

    assert_eq!((run.exit, run.exit.code()), (Exit::ToolFailed, 2));
    let failed = tool_lines(&run.err);
    assert_eq!(failed.len(), 1);
    assert!(
        failed[0].starts_with("tool `perch` failed: "),
        "{}",
        failed[0]
    );
}
