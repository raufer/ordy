// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the workflow holds of secrets: none, and the run's own token in one
//! step alone, planted in a copy of the committed workflow.

use super::shape::each_is_found;

/// No job holds a secret, and one step alone holds the run's token.
///
/// Scenario: in turn, the step that judges is given a secret in its
/// environment; the checkout of `ci-ok` is given a secret that is read with
/// brackets; the step that judges is given every secret at once. Then the
/// run's token: the step that judges is given it under the name that the
/// one step uses, and under another name; the step that runs the verdict is
/// given it, beside the step that lists the jobs, under that name and under
/// another; the step that lists the jobs takes it under a spelling in
/// capitals, and under each spelling with brackets; and the step that
/// judges is given everything that GitHub knows of the run, the token in
/// it.
///
/// Expected behavior:
/// - each secret is one finding, that a value reads a secret;
/// - the token in another job is one finding, which names the place it is
///   read at, whatever the variable's name;
/// - the token in a second step of `ci-ok` under the one step's name is
///   one finding, that more than one step of `ci-ok` holds it; under
///   another name it is one finding, which names the place it is read at;
/// - the token under another spelling, in the one step, is one finding,
///   which names that step's place;
/// - the token inside a larger value is one finding, at its place.
#[test]
fn no_job_holds_a_secret_and_one_step_alone_holds_the_run_s_token() {
    let secret = "A value of the workflow reads a secret, and no job of this workflow holds one.";
    let read = |place: &str| {
        format!(
            "The run's token is read at `{place}`, and not as `GH_TOKEN: ${{{{ github.token }}}}` in the one step of `ci-ok` that lists the run's jobs."
        )
    };
    let against = "          AGAINST: ${{ needs.plan.outputs.against }}\n";
    let sparse =
        "          sparse-checkout: .github/workflows\n          persist-credentials: false\n";
    let due = "          DUE: ${{ needs.plan.outputs.due }}\n";
    let held = "          GH_TOKEN: ${{ github.token }}\n";
    let with = |line: &str, added: &str| format!("{line}          {added}\n");
    each_is_found(&[
        (
            against,
            &with(against, "TOKEN: ${{ secrets.DEPLOY }}"),
            &[secret],
        ),
        (
            sparse,
            &with(sparse, "token: ${{ secrets['DEPLOY'] }}"),
            &[secret],
        ),
        (
            against,
            &with(against, "ALL: ${{ toJSON(secrets) }}"),
            &[secret],
        ),
        (
            against,
            &with(against, "GH_TOKEN: ${{ github.token }}"),
            &[read("jobs.verify.steps.env.GH_TOKEN").as_str()],
        ),
        (
            against,
            &with(against, "TOKEN: ${{ github.token }}"),
            &[read("jobs.verify.steps.env.TOKEN").as_str()],
        ),
        (
            due,
            &with(due, "GH_TOKEN: ${{ github.token }}"),
            &["The run's token is given to more than one step of `ci-ok`."],
        ),
        (
            due,
            &with(due, "TOKEN: ${{ github.token }}"),
            &[read("jobs.ci-ok.steps.env.TOKEN").as_str()],
        ),
        (
            held,
            "          GH_TOKEN: ${{ github.TOKEN }}\n",
            &[read("jobs.ci-ok.steps.env.GH_TOKEN").as_str()],
        ),
        (
            held,
            "          GH_TOKEN: ${{ github['token'] }}\n",
            &[read("jobs.ci-ok.steps.env.GH_TOKEN").as_str()],
        ),
        (
            held,
            "          GH_TOKEN: ${{ github[\"token\"] }}\n",
            &[read("jobs.ci-ok.steps.env.GH_TOKEN").as_str()],
        ),
        (
            against,
            &with(against, "RUN: ${{ toJSON(github) }}"),
            &[read("jobs.verify.steps.env.RUN").as_str()],
        ),
    ]);
}
