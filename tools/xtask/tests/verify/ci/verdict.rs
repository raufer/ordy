// SPDX-License-Identifier: MIT OR Apache-2.0
//! The verdict of `ci-ok` over a run's list of jobs as GitHub's API gives
//! it: each way a run must not be green, through `cargo xtask verdict` on a
//! machine that holds two files and is asked to start no program.

use xtask::finding::Exit;

use super::ask;
use crate::fake::Fake;

/// The workflow as `ci-ok` reads it, for the jobs' lines: `plan` opens on
/// line 5, `verify` on line 7 and `listed` on line 9.
const WORKFLOW: &str = "name: ci\non:\n  pull_request:\njobs:\n  plan:\n    runs-on: x\n  verify:\n    runs-on: x\n  listed:\n    runs-on: x\n  ci-ok:\n    runs-on: x\n";

/// The line of a finding about the job `name`, on `line` of the workflow,
/// which `said` this of it.
fn finding(name: &str, line: u32, said: &str) -> String {
    format!(
        "[ci-ok] .github/workflows/ci.yml:{line}: The job `{name}` {said} — fix: Read the log of `{name}` in this run, mend what it reports, and run the workflow again; `ci-ok` is green only when every job the run is due succeeds."
    )
}

/// The API's answer for a run whose jobs ended as `ended` says, `ci-ok`
/// still running beside them.
fn listed(ended: &[(&str, &str)]) -> String {
    let mut jobs: Vec<String> = ended
        .iter()
        .map(|(name, conclusion)| {
            format!(r#"{{"id":1,"name":"{name}","status":"completed","conclusion":"{conclusion}","steps":[]}}"#)
        })
        .collect();
    jobs.push(r#"{"id":9,"name":"ci-ok","status":"in_progress","conclusion":null}"#.to_owned());
    format!(
        r#"{{"total_count":{},"jobs":[{}]}}"#,
        jobs.len(),
        jobs.join(",")
    )
}

/// Runs `cargo xtask verdict` on `due` and the run's `list`, and returns its
/// exit and what it printed on standard output. The machine must have been
/// asked to start no program: the job that judges holds no toolchain.
fn judged(due: &str, list: &str) -> (Exit, Vec<String>) {
    let fake = Fake::clean()
        .with_file(".github/workflows/ci.yml", WORKFLOW)
        .with_file("jobs.json", list);

    let run = ask(&["verdict", "--due", due, "--jobs", "jobs.json"], &fake);

    assert_eq!(fake.lines(""), Vec::<String>::new());
    (run.exit, run.out)
}

/// A run whose due jobs each succeeded is green, and a job that was not due
/// may have been skipped.
///
/// Scenario: the plan names `plan` and `verify`, which succeeded; `listed`,
/// which the plan does not name, was skipped; `ci-ok` is still running.
///
/// Expected behavior:
/// - the verdict is clean and prints nothing.
#[test]
fn every_due_job_that_succeeded_is_green_and_a_job_not_due_may_be_skipped() {
    let list = listed(&[
        ("plan", "success"),
        ("verify", "success"),
        ("listed", "skipped"),
    ]);

    assert_eq!(judged("plan verify", &list), (Exit::Clean, Vec::new()));
}

/// A due job that was skipped is red: a job that did not run is no success.
///
/// Scenario: the plan names `plan` and `verify`; `plan` succeeded and
/// `verify` was skipped.
///
/// Expected behavior:
/// - one finding of `ci-ok`, at the line of `verify`, which says that it was
///   skipped; the exit is that of findings.
#[test]
fn a_due_job_that_was_skipped_is_red() {
    let list = listed(&[("plan", "success"), ("verify", "skipped")]);

    assert_eq!(
        judged("plan verify", &list),
        (
            Exit::Findings,
            vec![finding(
                "verify",
                7,
                "was due, and it was skipped: a job that did not run is not a success."
            )]
        )
    );
}

/// A due job that the run's list does not hold is red: it never started.
///
/// Scenario: the plan names `plan` and `verify`, and the list holds `plan`
/// alone, as when the workflow drops the job.
///
/// Expected behavior:
/// - one finding, at the line of `verify`, which says that it never started.
#[test]
fn a_due_job_that_is_missing_from_the_list_is_red() {
    let list = listed(&[("plan", "success")]);

    assert_eq!(
        judged("plan verify", &list),
        (
            Exit::Findings,
            vec![finding(
                "verify",
                7,
                "was due, and it is not in the run's list of jobs: it never started."
            )]
        )
    );
}

/// A due job that failed, timed out, was cancelled, or ended in any way
/// that is not success, is red.
///
/// Scenario: the plan names `plan` and `verify`; `verify` ended, in turn,
/// `failure`, `timed_out`, `cancelled`, and three conclusions that the
/// verdict has no words of its own for.
///
/// Expected behavior:
/// - each is one finding at the line of `verify`, which says how it ended.
#[test]
fn a_due_job_that_failed_timed_out_or_was_cancelled_is_red() {
    for (conclusion, said) in [
        ("failure", "it failed"),
        ("timed_out", "it timed out"),
        ("cancelled", "it was cancelled before it passed"),
        ("neutral", "it ended `neutral`, which is not `success`"),
        (
            "action_required",
            "it ended `action_required`, which is not `success`",
        ),
        ("stale", "it ended `stale`, which is not `success`"),
    ] {
        let list = listed(&[("plan", "success"), ("verify", conclusion)]);

        assert_eq!(
            judged("plan verify", &list),
            (
                Exit::Findings,
                vec![finding("verify", 7, &format!("was due, and {said}."))]
            ),
            "{conclusion}"
        );
    }
}

/// A due job that has not ended is red, and `ci-ok` itself, which is still
/// running, is not judged.
///
/// Scenario: the plan names `plan` and `verify`; the list holds `verify`
/// with no conclusion, beside `ci-ok` with none.
///
/// Expected behavior:
/// - one finding, about `verify` alone.
#[test]
fn a_due_job_that_has_not_ended_is_red_and_ci_ok_itself_is_not_judged() {
    let list = r#"{"jobs":[{"name":"plan","conclusion":"success"},{"name":"verify","conclusion":null},{"name":"ci-ok","conclusion":null}]}"#;

    assert_eq!(
        judged("plan verify", list),
        (
            Exit::Findings,
            vec![finding("verify", 7, "was due, and it has not ended.")]
        )
    );
}

/// A job that the list holds twice is judged each time.
///
/// Scenario: the plan names `plan` and `verify`; the list holds `verify`
/// twice: once it succeeded and then it failed, and then the other way
/// round.
///
/// Expected behavior:
/// - each order is one finding, that `verify` failed: neither the first of
///   the two nor the last stands for both.
#[test]
fn a_job_that_the_list_holds_twice_is_judged_each_time() {
    for (first, second) in [("success", "failure"), ("failure", "success")] {
        let list = listed(&[("plan", "success"), ("verify", first), ("verify", second)]);

        assert_eq!(
            judged("plan verify", &list),
            (
                Exit::Findings,
                vec![finding("verify", 7, "was due, and it failed.")]
            ),
            "{first}, then {second}"
        );
    }
}

/// A due job is found by its whole name, in its own case.
///
/// Scenario: the plan names `plan` and `verify`; beside `plan`, the list
/// holds, in turn, a job whose name opens with `verify`, and a job named
/// `Verify`, each of which succeeded.
///
/// Expected behavior:
/// - each is one finding, that `verify` never started: neither job stands
///   for it, and neither, which succeeded, is a finding of its own.
#[test]
fn a_due_job_is_found_by_its_whole_name_in_its_own_case() {
    for other in ["verify-all", "Verify"] {
        let list = listed(&[("plan", "success"), (other, "success")]);

        assert_eq!(
            judged("plan verify", &list),
            (
                Exit::Findings,
                vec![finding(
                    "verify",
                    7,
                    "was due, and it is not in the run's list of jobs: it never started."
                )]
            ),
            "{other}"
        );
    }
}

/// A job that was not due and has not ended is red.
///
/// Scenario: the plan names `plan` and `verify`, which succeeded; `listed`,
/// which the plan does not name, is in the list with no conclusion, as a
/// job that `ci-ok` did not wait for.
///
/// Expected behavior:
/// - one finding, at the line of `listed`, which says that it was not due,
///   ran and has not ended.
#[test]
fn a_job_that_was_not_due_and_has_not_ended_is_red() {
    let list = r#"{"jobs":[{"name":"plan","conclusion":"success"},{"name":"verify","conclusion":"success"},{"name":"listed","conclusion":null},{"name":"ci-ok","conclusion":null}]}"#;

    assert_eq!(
        judged("plan verify", list),
        (
            Exit::Findings,
            vec![finding(
                "listed",
                9,
                "was not due, and it ran and it has not ended."
            )]
        )
    );
}

/// A run with no plan is red, though every job in its list succeeded.
///
/// Scenario: the plan names no job, and the list holds `plan` and `verify`,
/// which both succeeded.
///
/// Expected behavior:
/// - one finding, at the line of `plan`, which says that there is no plan;
///   the exit is that of findings.
#[test]
fn a_run_with_no_plan_is_red() {
    let list = listed(&[("plan", "success"), ("verify", "success")]);

    for due in ["", "  "] {
        assert_eq!(
            judged(due, &list),
            (
                Exit::Findings,
                vec![finding(
                    "plan",
                    5,
                    "gave no plan, and with nothing known to be due nothing is known to have passed."
                )]
            ),
            "{due:?}"
        );
    }
}

/// The job that plans is due on every run, whatever the plan names.
///
/// Scenario: the plan names `verify` alone; the list holds `verify`, which
/// succeeded, and then `plan` as well, skipped.
///
/// Expected behavior:
/// - with no `plan` in the list, one finding that it never started;
/// - with `plan` skipped, one finding that it was skipped.
#[test]
fn the_job_that_plans_is_due_on_every_run() {
    assert_eq!(
        judged("verify", &listed(&[("verify", "success")])),
        (
            Exit::Findings,
            vec![finding(
                "plan",
                5,
                "was due, and it is not in the run's list of jobs: it never started."
            )]
        )
    );
    assert_eq!(
        judged(
            "verify",
            &listed(&[("plan", "skipped"), ("verify", "success")])
        ),
        (
            Exit::Findings,
            vec![finding(
                "plan",
                5,
                "was due, and it was skipped: a job that did not run is not a success."
            )]
        )
    );
}

/// A job that ran and did not succeed is red, though the run was not due
/// it; one that was not due and was skipped is not.
///
/// Scenario: the plan names `plan` and `verify`, which succeeded; `listed`,
/// which the plan does not name, failed.
///
/// Expected behavior:
/// - one finding, at the line of `listed`, which says that it was not due,
///   ran and failed.
#[test]
fn a_job_that_ran_and_failed_is_red_though_the_run_was_not_due_it() {
    let list = listed(&[
        ("plan", "success"),
        ("verify", "success"),
        ("listed", "failure"),
    ]);

    assert_eq!(
        judged("plan verify", &list),
        (
            Exit::Findings,
            vec![finding(
                "listed",
                9,
                "was not due, and it ran and it failed."
            )]
        )
    );
}

/// Each job that keeps the run from green has its finding, in the
/// workflow's order.
///
/// Scenario: the plan names `plan`, `verify` and `listed`; `verify` failed,
/// `listed` was cancelled, and a job that the workflow does not hold, which
/// the plan does not name, timed out.
///
/// Expected behavior:
/// - three findings: the job that the workflow does not hold at line 1,
///   then `verify` and `listed` at their lines.
#[test]
fn each_job_that_keeps_the_run_from_green_has_its_finding() {
    let list = listed(&[
        ("plan", "success"),
        ("verify", "failure"),
        ("listed", "cancelled"),
        ("stray", "timed_out"),
    ]);

    assert_eq!(
        judged("plan verify listed", &list),
        (
            Exit::Findings,
            vec![
                finding("stray", 1, "was not due, and it ran and it timed out."),
                finding("verify", 7, "was due, and it failed."),
                finding(
                    "listed",
                    9,
                    "was due, and it was cancelled before it passed."
                ),
            ]
        )
    );
}

/// A list of jobs that cannot be read is a failed tool, and never green.
///
/// Scenario: the list is, in turn, no JSON, an answer with no `jobs`, and
/// an answer whose job has no name; then the file is not there.
///
/// Expected behavior:
/// - each ends as a failed tool, with nothing on standard output.
#[test]
fn a_list_of_jobs_that_cannot_be_read_is_a_failed_tool_and_never_green() {
    for list in [
        "not json",
        r#"{"total_count":0}"#,
        r#"{"jobs":[{"conclusion":"success"}]}"#,
    ] {
        assert_eq!(
            judged("plan", list),
            (Exit::ToolFailed, Vec::new()),
            "{list}"
        );
    }
    let fake = Fake::clean();

    let run = ask(&["verdict", "--due", "plan", "--jobs", "jobs.json"], &fake);

    assert_eq!((run.exit, run.out), (Exit::ToolFailed, Vec::new()));
    assert_eq!(
        run.err,
        [
            "tool `xtask` failed: The file `jobs.json`, the run's list of jobs, cannot be read: No such file or directory. — fix: Write the run's list of jobs from GitHub's API to that file first, as `.github/workflows/ci.yml` does."
        ]
    );
}

/// A command line of `verdict` that cannot be read is refused.
///
/// Scenario: `verdict` with no `--due`, with no `--jobs`, with an argument
/// it does not take, with one that `plan` takes, with `--due` given twice,
/// and with `--jobs` given no value; the list holds `plan`, which succeeded.
///
/// Expected behavior:
/// - each ends as a failed tool, and prints nothing on standard output.
#[test]
fn a_command_line_of_verdict_that_cannot_be_read_is_refused() {
    for args in [
        &["verdict", "--jobs", "jobs.json"][..],
        &["verdict", "--due", "plan"],
        &[
            "verdict",
            "--due",
            "plan",
            "--jobs",
            "jobs.json",
            "--all",
            "x",
        ],
        &[
            "verdict",
            "--due",
            "plan",
            "--jobs",
            "jobs.json",
            "--stage",
            "pr",
        ],
        &[
            "verdict",
            "--due",
            "plan",
            "--due",
            "verify",
            "--jobs",
            "jobs.json",
        ],
        &["verdict", "--due", "plan", "--jobs"],
    ] {
        let fake = Fake::clean().with_file("jobs.json", &listed(&[("plan", "success")]));

        let run = ask(args, &fake);

        assert_eq!(
            (run.exit, run.out),
            (Exit::ToolFailed, Vec::new()),
            "{args:?}"
        );
    }
}
