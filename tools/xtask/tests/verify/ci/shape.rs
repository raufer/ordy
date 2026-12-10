// SPDX-License-Identifier: MIT OR Apache-2.0
//! The workflow's structure, judged on its parsed document: the committed
//! workflow keeps it, and each way of weakening the verdict, planted in a
//! copy of the workflow, is a finding, in the spellings of YAML that a
//! reading of lines would miss among them.

use serde_json::Value;
use xtask::ci::plan::JOBS;
use xtask::ci::shape::findings;
use xtask::finding::Finding;

use super::WORKFLOW;
use super::text::read;

/// Returns the findings of the workflow `text`, at `file` from the root,
/// judged against the jobs that a plan can owe, in the workflow's order,
/// once its text is read; or the sentence that refuses its text.
pub(super) fn judged(file: &str, text: &str) -> Result<Vec<Finding>, String> {
    let document = read(file, text)?;
    Ok(findings(file, text, &document, &JOBS))
}

/// Returns the message of each finding that `judged` gives, or its one
/// sentence where it refuses the text.
fn messages(judged: Result<Vec<Finding>, String>) -> Vec<String> {
    judged.map_or_else(
        |refused| vec![refused],
        |found| found.into_iter().map(|finding| finding.message).collect(),
    )
}

/// Returns how many times `old` stands in the committed workflow, and the
/// messages of the findings of that workflow with `old` replaced by `new`,
/// by name.
fn planted(old: &str, new: &str) -> (usize, Vec<String>) {
    let text = WORKFLOW.1.replacen(old, new, 1);
    let mut found = messages(judged(WORKFLOW.0, &text));
    found.sort();
    (WORKFLOW.1.matches(old).count(), found)
}

/// Holds that the line of each planted fault stands once in the committed
/// workflow, and that the fault gives exactly the findings beside it.
pub(super) fn assert_each_is_found(faults: &[(&str, &str, &[&str])]) {
    for (old, new, expected) in faults {
        let (stands, found) = planted(old, new);
        assert_eq!(stands, 1, "{old}");
        assert_eq!(found, *expected, "{new}");
    }
}

/// The lines that open the job `ci-ok`.
const CI_OK: &str = "  ci-ok:\n    needs: [plan, verify, listed, scan]\n    if: ${{ always() }}\n";

/// The condition of the job `verify`.
const DUE: &str = "    if: ${{ contains(format(' {0} ', needs.plan.outputs.due), ' verify ') }}\n";

/// The step that holds every tool to its pin, by its first line.
const DOCTOR: &str = "      - name: Hold every tool to its pin\n";

/// The committed workflow keeps its structure.
///
/// Scenario: the workflow, as committed, is read through the check of its
/// text and judged against the jobs that a plan can owe; each finding, or
/// the sentence that refuses its text, is a line of the assertion's
/// message, so that the line that `verify` prints for this test, failed,
/// holds the first.
///
/// Expected behavior:
/// - nothing is found.
#[test]
fn the_committed_workflow_keeps_its_structure() {
    let found: Vec<String> = judged(WORKFLOW.0, WORKFLOW.1).map_or_else(
        |refused| vec![refused],
        |found| found.iter().map(ToString::to_string).collect(),
    );

    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// A workflow that holds no jobs, or states no event, is found.
///
/// Scenario: in turn, the key `jobs` is spelled otherwise, so that the
/// steps it held are in no job; and `on` is a number.
///
/// Expected behavior:
/// - each line that the scenario replaces stands once in the committed
///   workflow;
/// - the key spelled otherwise is two findings: that the workflow holds no
///   jobs, and that the run's token, which the step that lists the jobs
///   holds, is then read at a place that is no step of a job;
/// - an `on` that names no event is one finding.
#[test]
fn a_workflow_that_holds_no_jobs_or_states_no_event_is_found() {
    assert_each_is_found(&[
        (
            "\njobs:\n",
            "\nworks:\n",
            &[
                "The run's token is read at `works.ci-ok.steps.env.GH_TOKEN`, and not as `GH_TOKEN: ${{ github.token }}` in the one step of `ci-ok` that lists the run's jobs.",
                "The workflow holds no jobs.",
            ],
        ),
        (
            "on:\n  pull_request:\n  push:\n    branches: [main]\n",
            "on: 3\n",
            &["The workflow states no event under `on`."],
        ),
    ]);
}

/// The findings come in the workflow's order, whatever order its jobs are
/// read in.
///
/// Scenario: `ci-ok`, the workflow's last job, and `plan`, its first, each
/// lose their time limit.
///
/// Expected behavior:
/// - two findings: that of `plan`, then that of `ci-ok`.
#[test]
fn the_findings_come_in_the_workflow_s_order() {
    let text = WORKFLOW
        .1
        .replacen("    timeout-minutes: 10\n", "", 1)
        .replacen("    timeout-minutes: 15\n", "", 1);

    let found = messages(judged(WORKFLOW.0, &text));

    assert_eq!(
        found,
        [
            "The job `plan` states no `timeout-minutes`.",
            "The job `ci-ok` states no `timeout-minutes`."
        ]
    );
}

/// A workflow or a job that holds more than it uses is found.
///
/// Scenario: in turn, the workflow's top grants a permission, and states
/// none; `ci-ok` states no permissions, may write the contents, holds a
/// token for another service, and may read the issues; `plan`, which
/// fetches no artefact, may read the run's artefacts; and `ci-ok` states no
/// time limit.
///
/// Expected behavior:
/// - each line that the scenario replaces stands once in the committed
///   workflow;
/// - each is one finding, which names the job and what it holds or lacks.
#[test]
fn a_workflow_or_a_job_that_holds_more_than_it_uses_is_found() {
    let top = "The workflow does not state `permissions: {}` at its top.";
    let granted = "      contents: read\n      actions: read\n";
    assert_each_is_found(&[
        (
            "permissions: {}\n",
            "permissions:\n  contents: read\n",
            &[top],
        ),
        ("permissions: {}\n", "", &[top]),
        (
            "    permissions:\n      contents: read\n      actions: read\n",
            "",
            &["The job `ci-ok` states no `permissions`."],
        ),
        (
            granted,
            "      contents: write\n      actions: read\n",
            &["The job `ci-ok` is granted `contents: write`, which is more than it uses."],
        ),
        (
            granted,
            "      contents: read\n      actions: read\n      id-token: write\n",
            &["The job `ci-ok` is granted `id-token: write`, which is more than it uses."],
        ),
        (
            granted,
            "      contents: read\n      actions: read\n      issues: read\n",
            &["The job `ci-ok` is granted `issues: read`, which is more than it uses."],
        ),
        (
            "      contents: read\n    outputs:\n",
            "      contents: read\n      actions: read\n    outputs:\n",
            &["The job `plan` is granted `actions: read`, which is more than it uses."],
        ),
        (
            "    # Two requests to the API and one judgment.\n    timeout-minutes: 10\n",
            "",
            &["The job `ci-ok` states no `timeout-minutes`."],
        ),
    ]);
}

/// A trigger that would keep `ci-ok` from reporting, or hand a stranger's
/// change a secret, is found, however YAML spells it.
///
/// Scenario: in turn, `pull_request` is filtered by paths, by ignored paths
/// under a quoted key, and by branches; `push` is filtered by paths; the
/// events are written as one flow mapping with a path filter; and the
/// workflow also runs on `pull_request_target`.
///
/// Expected behavior:
/// - each line that the scenario replaces stands once in the committed
///   workflow;
/// - each is one finding, which names the event and its filter.
#[test]
fn a_trigger_that_filters_the_workflow_is_found_however_it_is_spelled() {
    let on = "on:\n  pull_request:\n  push:\n    branches: [main]\n";
    let filtered = |event: &str, key: &str| {
        format!(
            "`{event}` is filtered by `{key}`, so on some changes the workflow does not run and `ci-ok` never reports."
        )
    };
    for (new, expected) in [
        (
            "on:\n  pull_request:\n    paths: [\"crates/**\"]\n  push:\n    branches: [main]\n",
            filtered("pull_request", "paths"),
        ),
        (
            "on:\n  pull_request:\n    \"paths-ignore\": [\"docs/**\"]\n  push:\n    branches: [main]\n",
            filtered("pull_request", "paths-ignore"),
        ),
        (
            "on:\n  pull_request:\n    branches-ignore: [wip]\n  push:\n    branches: [main]\n",
            filtered("pull_request", "branches-ignore"),
        ),
        (
            "on:\n  pull_request:\n    branches: [main]\n  push:\n    branches: [main]\n",
            filtered("pull_request", "branches"),
        ),
        (
            "on:\n  pull_request:\n  push:\n    branches: [main]\n    paths-ignore: [\"docs/**\"]\n",
            filtered("push", "paths-ignore"),
        ),
        (
            "on: {pull_request: {}, push: {branches: [main], paths: [\"crates/**\"]}}\n",
            filtered("push", "paths"),
        ),
        (
            "on:\n  pull_request:\n  pull_request_target:\n  push:\n    branches: [main]\n",
            "The workflow runs on `pull_request_target`, which gives a stranger's change the repository's secrets.".to_owned(),
        ),
    ] {
        let (stands, found) = planted(on, new);

        assert_eq!(stands, 1, "{on}");
        assert_eq!(found, [expected], "{new}");
    }
}

/// `ci-ok` answers whatever happened, for every job, and a plan can owe
/// each job of the workflow.
///
/// Scenario: in turn, `ci-ok` loses its condition, runs on success alone,
/// needs `plan` alone as a list and as a word, needs every job but
/// `listed` and every job but `scan`, and states a name; then the job
/// `verify` is renamed, so that the plan names a job that is not there.
///
/// Expected behavior:
/// - each line that the scenario replaces stands once in the committed
///   workflow;
/// - a condition that is lost or is another, and a name, are each one
///   finding about `ci-ok`;
/// - needing `plan` alone is three findings, one for each job that `ci-ok`
///   can then answer before; needing every job but `listed` is the one of
///   `listed`, and needing every job but `scan`, which itself needs no
///   job, is the one of `scan`;
/// - the renamed job is found four ways: the plan's job is missing, the
///   job is none that a plan can owe, `ci-ok` does not need it, and its
///   condition asks the plan for another job.
#[test]
fn ci_ok_answers_whatever_happened_for_every_job_a_plan_can_owe() {
    let unneeded = "The job `ci-ok` does not need `verify`, so it can answer before `verify` ends.";
    let unlisted = "The job `ci-ok` does not need `listed`, so it can answer before `listed` ends.";
    let unscanned = "The job `ci-ok` does not need `scan`, so it can answer before `scan` ends.";
    assert_each_is_found(&[
        (
            CI_OK,
            "  ci-ok:\n    needs: [plan, verify, listed, scan]\n",
            &["The job `ci-ok` runs on the condition `none`."],
        ),
        (
            CI_OK,
            "  ci-ok:\n    needs: [plan, verify, listed, scan]\n    if: ${{ success() }}\n",
            &["The job `ci-ok` runs on the condition `${{ success() }}`."],
        ),
        (
            CI_OK,
            "  ci-ok:\n    needs: [plan]\n    if: ${{ always() }}\n",
            &[unlisted, unscanned, unneeded],
        ),
        (
            CI_OK,
            "  ci-ok:\n    needs: plan\n    if: ${{ always() }}\n",
            &[unlisted, unscanned, unneeded],
        ),
        (
            CI_OK,
            "  ci-ok:\n    needs: [plan, verify, scan]\n    if: ${{ always() }}\n",
            &[unlisted],
        ),
        (
            CI_OK,
            "  ci-ok:\n    needs: [plan, verify, listed]\n    if: ${{ always() }}\n",
            &[unscanned],
        ),
        (
            CI_OK,
            "  ci-ok:\n    name: ci-ok\n    needs: [plan, verify, listed, scan]\n    if: ${{ always() }}\n",
            &["The job `ci-ok` states a `name`, which GitHub lists in place of its id."],
        ),
        (
            "  verify:\n    needs: plan\n",
            "  checks:\n    needs: plan\n",
            &[
                "A plan can owe the job `verify`, and the workflow holds no such job.",
                "The job `checks` is none that a plan can owe, so no run is due it.",
                "The job `checks` runs on the condition `${{ contains(format(' {0} ', needs.plan.outputs.due), ' verify ') }}`.",
                "The job `ci-ok` does not need `checks`, so it can answer before `checks` ends.",
            ],
        ),
    ]);
}

/// A job or a step that is switched off is found, however YAML spells it,
/// and so is a failure that is let pass.
///
/// Scenario: in turn, the job `verify` runs on a constant, written as an
/// expression and as a bare word; the step that holds the pins runs on a
/// constant, as a bare word, under a quoted key, and as an expression; that
/// step, and then its job, lets a failure pass.
///
/// Expected behavior:
/// - each line that the scenario replaces stands once in the committed
///   workflow;
/// - each is one finding, which names the job and the condition.
#[test]
fn a_job_or_a_step_that_is_switched_off_is_found_however_it_is_spelled() {
    let step = "A step of `verify` runs on the condition `false`.";
    let passed = "`continue-on-error` lets a failed step or job read as passed.";
    assert_each_is_found(&[
        (
            DUE,
            "    if: ${{ false }}\n",
            &["The job `verify` runs on the condition `${{ false }}`."],
        ),
        (
            DUE,
            "    if: false\n",
            &["The job `verify` runs on the condition `false`."],
        ),
        (
            DOCTOR,
            "      - name: Hold every tool to its pin\n        if: false\n",
            &[step],
        ),
        (
            DOCTOR,
            "      - name: Hold every tool to its pin\n        \"if\": false\n",
            &[step],
        ),
        (
            DOCTOR,
            "      - name: Hold every tool to its pin\n        if: ${{ github.event_name == 'push' }}\n",
            &["A step of `verify` runs on the condition `${{ github.event_name == 'push' }}`."],
        ),
        (
            DOCTOR,
            "      - name: Hold every tool to its pin\n        continue-on-error: true\n",
            &[passed],
        ),
        (DUE, "    continue-on-error: true\n", &[passed]),
    ]);
}

/// An action is pinned by a full commit, a checkout leaves no token, and a
/// script stops at its first failure and takes no expression.
///
/// Scenario: in turn, the action that fetches the artefact is named by a
/// tag; the checkout of `ci-ok` keeps its credentials, by leaving the key
/// out and by setting it; the script that runs `doctor` does not open with
/// the strict line, and opens with a weaker one; and the script that judges
/// holds an expression.
///
/// Expected behavior:
/// - each line that the scenario replaces stands once in the committed
///   workflow;
/// - each is one finding.
#[test]
fn an_action_is_pinned_a_checkout_leaves_no_token_and_a_script_is_strict() {
    let sparse =
        "          sparse-checkout: .github/workflows\n          persist-credentials: false\n";
    let kept = "The checkout keeps its credentials on disk.";
    let doctor = "          set -euo pipefail\n          cargo xtask doctor\n";
    let loose = "A script of `verify` does not open with `set -euo pipefail`.";
    assert_each_is_found(&[
        (
            "actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2",
            "actions/download-artifact@v8",
            &["`actions/download-artifact@v8` is not pinned by a full commit."],
        ),
        (
            sparse,
            "          sparse-checkout: .github/workflows\n",
            &[kept],
        ),
        (
            sparse,
            "          sparse-checkout: .github/workflows\n          persist-credentials: true\n",
            &[kept],
        ),
        (doctor, "          cargo xtask doctor\n", &[loose]),
        (
            doctor,
            "          set -eo pipefail\n          cargo xtask doctor\n",
            &[loose],
        ),
        (
            "          cargo xtask verify --all --base \"$AGAINST\"\n",
            "          cargo xtask verify --all --base \"${{ needs.plan.outputs.against }}\"\n",
            &["An expression is written inside a `run` script."],
        ),
    ]);
}

/// A workflow whose text in quotes goes on less deep than its key, or after
/// a tab, reads as nothing.
///
/// Scenario: three workflows of one job, `a`, whose name stands in double
/// quotes over two lines: the second line opens two spaces in, less deep
/// than the job's keys; it opens with a tab; and it opens six spaces in.
///
/// Expected behavior:
/// - the first two read as nothing, and among the findings of each is that
///   the workflow holds no jobs;
/// - the third reads as a map whose job `a` is named `a b`.
#[test]
fn a_workflow_whose_quoted_text_goes_on_less_deep_than_its_key_or_after_a_tab_reads_as_nothing() {
    let workflow = |second: &str| {
        format!("on: push\njobs:\n  a:\n    name: \"a\n{second}b\"\n    runs-on: x\n")
    };
    for second in ["  ", "\t"] {
        let text = workflow(second);
        let document = read(WORKFLOW.0, &text).expect("the text is read");
        let found = findings(WORKFLOW.0, &text, &document, &JOBS);

        assert_eq!(document, Value::Null, "{second:?}");
        assert!(
            found
                .iter()
                .any(|finding| finding.message == "The workflow holds no jobs."),
            "{second:?}"
        );
    }
    assert_eq!(
        read(WORKFLOW.0, workflow("      ")).expect("the text is read")["jobs"]["a"]["name"],
        "a b"
    );
}
