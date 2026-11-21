// SPDX-License-Identifier: MIT OR Apache-2.0
//! A base that gives no plan, through `cargo xtask plan` and `cargo xtask
//! verdict` on the fake machine: the run owes every job that the table
//! names, says so where a reader of the run sees it, and is red only for a
//! job that did not pass.

use xtask::finding::Exit;

use super::ask;
use super::plan::{BASE, pull_request};
use super::verdict::listed;
use crate::fake::Fake;

/// A base that gives no plan owes every job that the table names, and the
/// run says so: in a note, in its summary and as an annotation.
///
/// Scenario: a pull request that changes one document, which `listed` does
/// not watch. In place of a plan, the step that asks the base kept the
/// refusal of a tool that knows no `--head`. `plan` is given that, and
/// `--summary` with a file that already holds one line.
///
/// Expected behavior:
/// - it exits clean: the run has a plan;
/// - the plan is `plan`, `verify`, `listed` and `scan`, every job that the
///   table names, whatever the change holds;
/// - standard error is exactly the two lines below: the note, and the
///   annotation, a warning under the title `plan`, each with what the base
///   said in place of a plan;
/// - the summary holds its first line still, and under it the same
///   sentence.
#[test]
fn a_base_that_gives_no_plan_owes_every_job_and_the_run_says_so() {
    let said =
        "tool `xtask` failed: `plan` takes no argument `--head`. — fix: Run `cargo xtask verify`.";
    let fake = pull_request().with_file("/run/summary.md", "An earlier line.\n");

    let run = ask(
        &[
            "plan",
            "--stage",
            "pr",
            "--base",
            BASE,
            "--main",
            said,
            "--summary",
            "/run/summary.md",
        ],
        &fake,
    );

    let against = format!("against={BASE}");
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.out, ["due=plan verify listed scan", against.as_str()]);
    assert_eq!(
        run.err,
        [
            "note: the planner of the base could not be asked, so this run owes every job that the plan's table names, whatever the change holds. In place of a plan the base said: tool `xtask` failed: `plan` takes no argument `--head`. — fix: Run `cargo xtask verify`.",
            "::warning title=plan::The planner of the base could not be asked, so this run owes every job that the plan's table names, whatever the change holds. In place of a plan the base said: tool `xtask` failed: `plan` takes no argument `--head`. — fix: Run `cargo xtask verify`.",
        ]
    );
    assert_eq!(
        fake.written("/run/summary.md").as_deref(),
        Some(
            "An earlier line.\nThe planner of the base could not be asked, so this run owes every job that the plan's table names, whatever the change holds. In place of a plan the base said: tool `xtask` failed: `plan` takes no argument `--head`. — fix: Run `cargo xtask verify`.\n"
        )
    );
}

/// A base that answers is said nothing of, and a summary that is not given
/// is not written.
///
/// Scenario: for a pull request that changes one document, `plan` is run
/// twice: with a plan of the base and `--summary`; and with no plan of the
/// base and no `--summary`.
///
/// Expected behavior:
/// - with a plan of the base, standard error is empty and no file is
///   written;
/// - with no plan and no summary, standard error holds the note alone, no
///   annotation, and no file is written.
#[test]
fn a_base_that_answers_is_said_nothing_of_and_no_summary_is_written_unasked() {
    let answered = pull_request();
    let unasked = pull_request();

    let with_a_plan = ask(
        &[
            "plan",
            "--stage",
            "pr",
            "--base",
            BASE,
            "--main",
            "due=plan verify\n",
            "--summary",
            "/run/summary.md",
        ],
        &answered,
    );
    let with_no_summary = ask(
        &["plan", "--stage", "pr", "--base", BASE, "--main", ""],
        &unasked,
    );

    assert_eq!(with_a_plan.err, Vec::<String>::new());
    assert_eq!(answered.written("/run/summary.md"), None);
    assert_eq!(
        with_no_summary.err,
        [
            "note: the planner of the base could not be asked, so this run owes every job that the plan's table names, whatever the change holds. The base said nothing in place of a plan."
        ]
    );
    assert_eq!(unasked.written("/run/summary.md"), None);
}

/// A summary that cannot be written leaves no plan.
///
/// Scenario: the base gave no plan, and `--summary` names a file in a
/// folder where nothing can be written.
///
/// Expected behavior:
/// - it ends as a failed tool, which names the file;
/// - it prints no line on standard output: a run that cannot say that its
///   base was not asked has no plan.
#[test]
fn a_summary_that_cannot_be_written_leaves_no_plan() {
    let fake = pull_request().unwritable("/run");

    let run = ask(
        &[
            "plan",
            "--stage",
            "pr",
            "--base",
            BASE,
            "--main",
            "",
            "--summary",
            "/run/summary.md",
        ],
        &fake,
    );

    assert_eq!((run.exit, run.out), (Exit::ToolFailed, Vec::new()));
    assert_eq!(
        run.err,
        [
            "tool `xtask` failed: The run's summary, `/run/summary.md`, cannot be written: Permission denied. — fix: Give `--summary` the file that the service names for the step's summary, or leave it out."
        ]
    );
}

/// With a base that gave no plan, the run is green when every job passed,
/// and red for the job that did not.
///
/// Scenario: a pull request that changes one document is planned with no
/// plan of the base, and what the plan names as due is given to `verdict`
/// twice: with `plan`, `verify`, `listed` and `scan` each ended in success;
/// and with `listed` failed.
///
/// Expected behavior:
/// - the plan names `plan`, `verify`, `listed` and `scan`;
/// - with each a success, `verdict` exits clean and finds nothing: a base
///   that could not be asked is not red of itself;
/// - with `listed` failed, it exits with one finding, of the job `listed`.
#[test]
fn with_a_base_that_gave_no_plan_the_run_is_red_only_for_a_job_that_did_not_pass() {
    let workflow = "name: ci\njobs:\n  plan:\n  verify:\n  listed:\n  scan:\n  ci-ok:\n";
    let planned = ask(
        &["plan", "--stage", "pr", "--base", BASE, "--main", ""],
        &pull_request(),
    );
    let due = planned.out[0]
        .strip_prefix("due=")
        .expect("the plan's first line names what is due");
    assert_eq!(due, "plan verify listed scan");
    let judged = |listed_ended: &str| {
        let fake = Fake::clean()
            .with_file(".github/workflows/ci.yml", workflow)
            .with_file(
                "jobs.json",
                &listed(&[
                    ("plan", "success"),
                    ("verify", "success"),
                    ("listed", listed_ended),
                    ("scan", "success"),
                ]),
            );
        ask(&["verdict", "--due", due, "--jobs", "jobs.json"], &fake)
    };

    let green = judged("success");
    let red = judged("failure");

    assert_eq!((green.exit, green.out), (Exit::Clean, Vec::new()));
    assert_eq!(red.exit, Exit::Findings);
    assert_eq!(
        red.out,
        [
            "[ci-ok] .github/workflows/ci.yml:5: The job `listed` was due, and it failed. — fix: Read the log of `listed` in this run, mend what it reports, and run the workflow again; `ci-ok` is green only when every job the run is due succeeds."
        ]
    );
}
