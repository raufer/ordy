// SPDX-License-Identifier: MIT OR Apache-2.0
//! The plan of a run, through `cargo xtask plan` on the fake machine: what
//! it prints for the workflow on `main` and on a pull request, what the
//! planner of the base adds, and the command lines it refuses.

use xtask::finding::Exit;

use super::ask;
use crate::fake::{Fake, exits};

/// The base of the pull request, as the event names it.
const BASE: &str = "0123456789abcdef0123456789abcdef01234567";

/// A machine inside a git repository whose change against [`BASE`] is one
/// document.
fn pull_request() -> Fake {
    Fake::clean()
        .in_git("M\0README.md\0", "")
        .answering(&format!("quiet {BASE}"), exits(0, &format!("{BASE}\n")))
}

/// On `main` the plan is `plan` and `verify`, judged against the pushed
/// commit, and no change is read.
///
/// Scenario: `plan --stage main`, on a machine outside a git repository.
///
/// Expected behavior:
/// - it prints the two lines that the workflow takes as outputs: `plan` and
///   `verify` as due, and not `listed`, which has no base to compare with
///   on `main`; and `HEAD` as what `verify` judges against;
/// - it adds no note, and asks git nothing.
#[test]
fn on_main_the_plan_is_plan_and_verify_against_the_pushed_commit() {
    let fake = Fake::clean();

    let run = ask(&["plan", "--stage", "main"], &fake);

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.out, ["due=plan verify", "against=HEAD"]);
    assert_eq!(run.err, Vec::<String>::new());
    assert!(!fake.ran("git"));
}

/// On a pull request the plan is what this planner and the planner of the
/// base name, judged against the pull request's base.
///
/// Scenario: a pull request that changes one document. The planner of the
/// base printed, in turn, the same plan, with its second line; and a plan
/// that names one job more. Then no answer of the base is asked for.
///
/// Expected behavior:
/// - each prints the jobs as due and the base as given;
/// - the same plan adds no note;
/// - a wider plan of the base adds its job, and a note that names it;
/// - with no `--main`, this planner answers alone, and adds no note.
#[test]
fn on_a_pull_request_the_plan_is_what_either_planner_names() {
    let against = format!("against={BASE}");
    let wider = "note: the planner of the base adds `listed` to the plan.";
    for (mains, due, notes) in [
        (
            Some("due=plan verify\nagainst=HEAD\n"),
            "due=plan verify",
            vec![],
        ),
        (
            Some("due=plan verify listed\n"),
            "due=plan verify listed",
            vec![wider],
        ),
        (None, "due=plan verify", vec![]),
    ] {
        let fake = pull_request();
        let mut args = vec!["plan", "--stage", "pr", "--base", BASE];
        args.extend(mains.iter().flat_map(|mains| ["--main", mains]));

        let run = ask(&args, &fake);

        assert_eq!(run.exit, Exit::Clean, "{mains:?}");
        assert_eq!(run.out, [due, against.as_str()], "{mains:?}");
        assert_eq!(run.err, notes, "{mains:?}");
    }
}

/// A pull request that changes a file of a crate is due `listed` as well.
///
/// Scenario: a pull request that changes a document and a file of a crate;
/// the planner of the base printed `plan` and `verify`.
///
/// Expected behavior:
/// - it prints `plan`, `verify` and `listed` as due, and the base as given;
/// - it adds no note: the base adds nothing to this planner's jobs.
#[test]
fn a_pull_request_that_changes_a_crate_is_due_listed_as_well() {
    let fake = Fake::clean()
        .in_git("M\0README.md\0M\0crates/formats/src/lib.rs\0", "")
        .answering(&format!("quiet {BASE}"), exits(0, &format!("{BASE}\n")));

    let run = ask(
        &[
            "plan",
            "--stage",
            "pr",
            "--base",
            BASE,
            "--main",
            "due=plan verify\n",
        ],
        &fake,
    );

    let against = format!("against={BASE}");
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.out, ["due=plan verify listed", against.as_str()]);
    assert_eq!(run.err, Vec::<String>::new());
}

/// A pull request whose base's planner did not answer has no plan.
///
/// Scenario: `plan --stage pr` for a pull request that changes one document,
/// with what the planner of the base printed given, in turn, as nothing and
/// as a line that names no job.
///
/// Expected behavior:
/// - each ends as a failed tool, with nothing on standard output, so the
///   run has no plan;
/// - standard error is exactly the line below: what happened, and what to
///   do about the base.
#[test]
fn a_pull_request_whose_base_s_planner_did_not_answer_has_no_plan() {
    for mains in ["", "error: no such command\n"] {
        let run = ask(
            &["plan", "--stage", "pr", "--base", BASE, "--main", mains],
            &pull_request(),
        );

        assert_eq!(
            (run.exit, run.out),
            (Exit::ToolFailed, Vec::new()),
            "{mains:?}"
        );
        assert_eq!(
            run.err,
            [
                "tool `xtask` failed: The planner of the base gave no plan for this change, and a pull request does not say alone what it owes. — fix: Read the step that asks the planner of the base in this run's log, and mend what stopped it: the base's tool must build, and print a line `due=` that names a job. A base that holds no `cargo xtask plan` judges no pull request: bring it up to `main` first."
            ],
            "{mains:?}"
        );
    }
}

/// A pull request whose base names no commit has no plan.
///
/// Scenario: `plan --stage pr` with a base that git does not know.
///
/// Expected behavior:
/// - it ends as a failed tool of git, which names the base;
/// - it prints no line on standard output, so the run has no plan.
#[test]
fn a_pull_request_whose_base_names_no_commit_has_no_plan() {
    let fake = Fake::clean()
        .in_git("", "")
        .answering("quiet nowhere", exits(1, ""));

    let run = ask(
        &["plan", "--stage", "pr", "--base", "nowhere", "--main", ""],
        &fake,
    );

    assert_eq!((run.exit, run.out), (Exit::ToolFailed, Vec::new()));
    assert_eq!(
        run.err,
        [
            "tool `git` failed: `--base nowhere` names no commit. — fix: Name a branch, a tag or a commit that `git rev-parse` knows, such as `--base main`."
        ]
    );
}

/// A command line of `plan` that cannot be read is refused, and prints no
/// plan.
///
/// Scenario: `plan` with no stage; with a stage that is neither; on a pull
/// request with no base; on `main` with a base, and with an answer of the
/// base; with `--stage` twice; with `--base` given no value, and given
/// another argument as its value; with an argument that it does not take,
/// and with one that `verdict` takes.
///
/// Expected behavior:
/// - each ends as a failed tool, with nothing on standard output;
/// - a stage that is neither is named in what is refused;
/// - a pull request with no base is refused as the line below says: `plan`
///   needs `--base`.
#[test]
fn a_command_line_of_plan_that_cannot_be_read_is_refused() {
    for args in [
        &["plan"][..],
        &["plan", "--stage", "queue"],
        &["plan", "--stage", "pr"],
        &["plan", "--stage", "main", "--base", BASE],
        &["plan", "--stage", "main", "--main", "due=plan"],
        &["plan", "--stage", "main", "--stage", "main"],
        &["plan", "--stage", "pr", "--base"],
        &["plan", "--stage", "pr", "--base", "--main"],
        &["plan", "--stage", "main", "--format", "json"],
        &["plan", "--stage", "main", "--due", "plan"],
    ] {
        let run = ask(args, &pull_request());

        assert_eq!(
            (run.exit, run.out),
            (Exit::ToolFailed, Vec::new()),
            "{args:?}"
        );
    }
    let run = ask(&["plan", "--stage", "queue"], &pull_request());

    assert_eq!(
        run.err,
        [
            "tool `xtask` failed: `--stage queue` names no stage. — fix: Run `cargo xtask plan --stage pr --base REF [--main PLAN]`, `cargo xtask plan --stage main`, `cargo xtask listed --base REF --base-tree DIR --before FILE --after FILE` or `cargo xtask verdict --due JOBS --jobs FILE`."
        ]
    );
    let run = ask(&["plan", "--stage", "pr"], &pull_request());

    assert_eq!(
        run.err,
        [
            "tool `xtask` failed: `plan` needs `--base`. — fix: Run `cargo xtask plan --stage pr --base REF [--main PLAN]`, `cargo xtask plan --stage main`, `cargo xtask listed --base REF --base-tree DIR --before FILE --after FILE` or `cargo xtask verdict --due JOBS --jobs FILE`."
        ]
    );
}
