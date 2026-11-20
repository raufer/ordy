// SPDX-License-Identifier: MIT OR Apache-2.0
//! The workflow's structure, judged on its parsed document: the committed
//! workflow keeps it, and each way of weakening the verdict, planted in a
//! copy of the workflow, is a finding, in the spellings of YAML that a
//! reading of lines would miss among them.

use serde_json::Value;
use xtask::ci::plan::JOBS;
use xtask::ci::shape::findings;

use super::WORKFLOW;

/// Reads a workflow as one YAML document, its booleans strict, so that `on`
/// stays a key. A text that is no YAML document reads as nothing, which
/// keeps nothing of the structure.
pub(super) fn parse(text: &str) -> Value {
    serde_saphyr::from_str_with_options::<Value>(
        text,
        serde_saphyr::options! { strict_booleans: true },
    )
    .unwrap_or_default()
}

/// The messages of the findings of the committed workflow with `old`
/// replaced by `new`, by name.
fn planted(old: &str, new: &str) -> Vec<String> {
    assert_eq!(WORKFLOW.1.matches(old).count(), 1, "{old}");
    let text = WORKFLOW.1.replacen(old, new, 1);
    let mut found: Vec<String> = findings(WORKFLOW.0, &text, &parse(&text), &JOBS)
        .into_iter()
        .map(|finding| finding.message)
        .collect();
    found.sort();
    found
}

/// Holds that each planted fault gives exactly the findings beside it.
pub(super) fn each_is_found(faults: &[(&str, &str, &[&str])]) {
    for (old, new, expected) in faults {
        assert_eq!(planted(old, new), *expected, "{new}");
    }
}

/// The lines that open the job `ci-ok`.
const CI_OK: &str = "  ci-ok:\n    needs: [plan, verify]\n    if: ${{ always() }}\n";

/// The condition of the job `verify`.
const DUE: &str = "    if: ${{ contains(format(' {0} ', needs.plan.outputs.due), ' verify ') }}\n";

/// The step that holds every tool to its pin, by its first line.
const DOCTOR: &str = "      - name: Hold every tool to its pin\n";

/// The step that saves the cache.
const SAVE: &str = "      - name: Keep the build for later runs\n        if: ${{ github.event_name == 'push' && github.ref == 'refs/heads/main' && steps.cache.outputs.cache-hit != 'true' }}\n        uses: actions/cache/save@55cc8345863c7cc4c66a329aec7e433d2d1c52a9 # v6.1.0\n        with:\n          path: |\n            ~/.cargo/registry/index\n            ~/.cargo/registry/cache\n            target\n          key: build-${{ runner.os }}-${{ hashFiles('rust-toolchain.toml', 'Cargo.lock') }}\n";

/// The committed workflow keeps its structure.
///
/// Scenario: the workflow, as committed, is parsed and judged against the
/// jobs that a plan can owe.
///
/// Expected behavior:
/// - nothing is found.
#[test]
fn the_committed_workflow_keeps_its_structure() {
    let found: Vec<String> = findings(WORKFLOW.0, WORKFLOW.1, &parse(WORKFLOW.1), &JOBS)
        .iter()
        .map(ToString::to_string)
        .collect();

    assert_eq!(found, Vec::<String>::new());
}

/// A workflow that holds no jobs, or states no event, is found.
///
/// Scenario: in turn, the key `jobs` is spelled otherwise, so that the
/// steps it held are in no job; and `on` is a number.
///
/// Expected behavior:
/// - the key spelled otherwise is two findings: that the workflow holds no
///   jobs, and that the run's token, which the step that lists the jobs
///   holds, is then read at a place that is no step of a job;
/// - an `on` that names no event is one finding.
#[test]
fn a_workflow_that_holds_no_jobs_or_states_no_event_is_found() {
    each_is_found(&[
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

    let found: Vec<String> = findings(WORKFLOW.0, &text, &parse(&text), &JOBS)
        .into_iter()
        .map(|finding| finding.message)
        .collect();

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
/// - each is one finding, which names the job and what it holds or lacks.
#[test]
fn a_workflow_or_a_job_that_holds_more_than_it_uses_is_found() {
    let top = "The workflow does not state `permissions: {}` at its top.";
    let granted = "      contents: read\n      actions: read\n";
    each_is_found(&[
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
        assert_eq!(planted(on, new), [expected], "{new}");
    }
}

/// `ci-ok` answers whatever happened, for every job, and a plan can owe
/// each job of the workflow.
///
/// Scenario: in turn, `ci-ok` loses its condition, runs on success alone,
/// needs `plan` alone as a list and as a word, and states a name; then the
/// job `verify` is renamed, so that the plan names a job that is not there.
///
/// Expected behavior:
/// - each of the first five is one finding about `ci-ok`;
/// - the renamed job is found four ways: the plan's job is missing, the
///   job is none that a plan can owe, `ci-ok` does not need it, and its
///   condition asks the plan for another job.
#[test]
fn ci_ok_answers_whatever_happened_for_every_job_a_plan_can_owe() {
    let unneeded = "The job `ci-ok` does not need `verify`, so it can answer before `verify` ends.";
    each_is_found(&[
        (
            CI_OK,
            "  ci-ok:\n    needs: [plan, verify]\n",
            &["The job `ci-ok` runs on the condition `none`."],
        ),
        (
            CI_OK,
            "  ci-ok:\n    needs: [plan, verify]\n    if: ${{ success() }}\n",
            &["The job `ci-ok` runs on the condition `${{ success() }}`."],
        ),
        (
            CI_OK,
            "  ci-ok:\n    needs: [plan]\n    if: ${{ always() }}\n",
            &[unneeded],
        ),
        (
            CI_OK,
            "  ci-ok:\n    needs: plan\n    if: ${{ always() }}\n",
            &[unneeded],
        ),
        (
            CI_OK,
            "  ci-ok:\n    name: ci-ok\n    needs: [plan, verify]\n    if: ${{ always() }}\n",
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
/// - each is one finding, which names the job and the condition.
#[test]
fn a_job_or_a_step_that_is_switched_off_is_found_however_it_is_spelled() {
    let step = "A step of `verify` runs on the condition `false`.";
    let passed = "`continue-on-error` lets a failed step or job read as passed.";
    each_is_found(&[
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
/// - each is one finding.
#[test]
fn an_action_is_pinned_a_checkout_leaves_no_token_and_a_script_is_strict() {
    let sparse =
        "          sparse-checkout: .github/workflows\n          persist-credentials: false\n";
    let kept = "The checkout keeps its credentials on disk.";
    let doctor = "          set -euo pipefail\n          cargo xtask doctor\n";
    let loose = "A script of `verify` does not open with `set -euo pipefail`.";
    each_is_found(&[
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

/// `main` alone writes the cache, under the one key.
///
/// Scenario: in turn, the step that saves the cache loses its condition,
/// runs always, and runs on any push; it uses the action that also saves at
/// the job's end; its key leaves out the lock file; and it falls back on
/// another key.
///
/// Expected behavior:
/// - each is found: a save on another condition by its condition, the
///   action that does both by what it does and by the condition it keeps,
///   a key by what it lacks, and a fallback by what it lets a run read.
#[test]
fn main_alone_writes_the_cache_under_the_one_key() {
    let condition = "        if: ${{ github.event_name == 'push' && github.ref == 'refs/heads/main' && steps.cache.outputs.cache-hit != 'true' }}\n        uses: actions/cache/save@";
    let key = "          key: build-${{ runner.os }}-${{ hashFiles('rust-toolchain.toml', 'Cargo.lock') }}\n";
    each_is_found(&[
        (
            condition,
            "        uses: actions/cache/save@",
            &["A step of `verify` runs on the condition `none`."],
        ),
        (
            condition,
            "        if: ${{ always() }}\n        uses: actions/cache/save@",
            &["A step of `verify` runs on the condition `${{ always() }}`."],
        ),
        (
            condition,
            "        if: ${{ github.event_name == 'push' }}\n        uses: actions/cache/save@",
            &["A step of `verify` runs on the condition `${{ github.event_name == 'push' }}`."],
        ),
        (
            "        uses: actions/cache/save@",
            "        uses: actions/cache@",
            &[
                "A step of `verify` runs on the condition `${{ github.event_name == 'push' && github.ref == 'refs/heads/main' && steps.cache.outputs.cache-hit != 'true' }}`.",
                "The job `verify` uses the action that restores the cache and saves it at the job's end, on any run.",
            ],
        ),
        (
            SAVE,
            &SAVE.replace(
                key,
                "          key: build-${{ runner.os }}-${{ hashFiles('rust-toolchain.toml') }}\n",
            ),
            &[
                "A cache of `verify` is not keyed by the runner's system, the toolchain file and the lock file.",
            ],
        ),
        (
            SAVE,
            &format!("{SAVE}          restore-keys: build-\n"),
            &[
                "A cache of `verify` falls back on another key, so a run can read a build made for another lock file.",
            ],
        ),
    ]);
}

/// The tool that judges is the one that `plan` built: kept for a day, and
/// fetched by its id alone.
///
/// Scenario: in turn, the artefact is kept for ninety days, and for no
/// stated time; it is fetched with no id, by its id and a name, and by its
/// id and a pattern.
///
/// Expected behavior:
/// - each is one finding, which names the job.
#[test]
fn the_tool_that_judges_is_kept_a_day_and_fetched_by_its_id_alone() {
    let kept = "The job `plan` keeps an artefact for longer than one day.";
    let ids = "          artifact-ids: ${{ needs.plan.outputs.artifact }}\n";
    let named =
        "The job `ci-ok` fetches an artefact by name, which a job of the run could have written.";
    each_is_found(&[
        (
            "          retention-days: 1\n",
            "          retention-days: 90\n",
            &[kept],
        ),
        ("          retention-days: 1\n", "", &[kept]),
        (ids, "", &[named]),
        (
            ids,
            "          artifact-ids: ${{ needs.plan.outputs.artifact }}\n          name: xtask\n",
            &[named],
        ),
        (
            ids,
            "          artifact-ids: ${{ needs.plan.outputs.artifact }}\n          pattern: x*\n",
            &[named],
        ),
    ]);
}
