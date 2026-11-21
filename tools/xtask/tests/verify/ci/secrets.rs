// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the workflow holds of secrets: none, and the run's own token in one
//! step alone, planted in a copy of the committed workflow.

use super::shape::assert_each_is_found;

/// The lines of the judging step, to its environment's one line, that each
/// plant follows: two other steps state that line too.
const AGAINST: &str = "      - name: Judge every stage, a change against its base\n        env:\n          AGAINST: ${{ needs.plan.outputs.against }}\n";

/// The finding of an expression at `place` that reads `github` whole.
fn whole(place: &str) -> String {
    format!(
        "An expression at `{place}` reads `github` whole, or a part of it that this workflow does not read, and the run's token is a part of `github`."
    )
}

/// The finding of an expression at `place` that reads a secret.
fn secret(place: &str) -> String {
    format!("An expression at `{place}` reads a secret, and no job of this workflow holds one.")
}

/// `line`, followed by one more line of a step's environment, `added`.
fn with(line: &str, added: &str) -> String {
    format!("{line}          {added}\n")
}

/// No job holds a secret.
///
/// Scenario: in turn, the step that judges is given a secret in its
/// environment; the checkout of `ci-ok` is given a secret that is read with
/// brackets; the step that judges is given every secret at once; and it
/// runs on a condition, written with no braces, that reads one.
///
/// Expected behavior:
/// - each line that the scenario replaces stands once in the committed
///   workflow;
/// - each of the first three is one finding, which names the place that
///   the secret is read at;
/// - the condition is that finding, and the one of a step's condition.
#[test]
fn no_job_holds_a_secret() {
    let sparse =
        "          sparse-checkout: .github/workflows\n          persist-credentials: false\n";
    let judge = "      - name: Judge every stage, a change against its base\n";
    assert_each_is_found(&[
        (
            AGAINST,
            &with(AGAINST, "TOKEN: ${{ secrets.DEPLOY }}"),
            &[secret("jobs.verify.steps.env.TOKEN").as_str()],
        ),
        (
            sparse,
            &with(sparse, "token: ${{ secrets['DEPLOY'] }}"),
            &[secret("jobs.ci-ok.steps.with.token").as_str()],
        ),
        (
            AGAINST,
            &with(AGAINST, "ALL: ${{ toJSON(secrets) }}"),
            &[secret("jobs.verify.steps.env.ALL").as_str()],
        ),
        (
            judge,
            &format!("{judge}        if: secrets.DEPLOY != ''\n"),
            &[
                "A step of `verify` runs on the condition `secrets.DEPLOY != ''`.",
                secret("jobs.verify.steps.if").as_str(),
            ],
        ),
    ]);
}

/// One step alone holds the run's token, and no expression reads `github`
/// whole.
///
/// Scenario: in turn, the step that judges is given the token under the
/// name that the one step uses, under another name, and with spaces around
/// its full stop; the step that runs the verdict is given it, beside the
/// step that lists the jobs, under that name and under another; the step
/// that lists the jobs takes it in capitals, and with brackets under
/// single and under double quotes; and the step that judges is given
/// everything that GitHub knows of the run, and a part of it that this
/// workflow does not read.
///
/// Expected behavior:
/// - each line that the scenario replaces stands once in the committed
///   workflow;
/// - the token in another job is one finding, which names the place it is
///   read at, whatever the variable's name and the spaces;
/// - the token in a second step of `ci-ok` under the one step's name is
///   one finding, that more than one step of `ci-ok` holds it; under
///   another name it is one finding, which names the place it is read at;
/// - the token in capitals, in the one step, is one finding, which names
///   that step's place;
/// - `github` read with brackets, whole, or for a part that this workflow
///   does not read, is one finding at its place.
#[test]
fn one_step_alone_holds_the_run_s_token() {
    let read = |place: &str| {
        format!(
            "The run's token is read at `{place}`, and not as `GH_TOKEN: ${{{{ github.token }}}}` in the one step of `ci-ok` that lists the run's jobs."
        )
    };
    let due = "          DUE: ${{ needs.plan.outputs.due }}\n";
    let held = "          GH_TOKEN: ${{ github.token }}\n";
    let listing = "jobs.ci-ok.steps.env.GH_TOKEN";
    let twice = "The run's token is given to more than one step of `ci-ok`.";
    let plant = |line: &'static str, added: &str, found: String| (line, with(line, added), found);
    let faults = [
        plant(
            AGAINST,
            "GH_TOKEN: ${{ github.token }}",
            read("jobs.verify.steps.env.GH_TOKEN"),
        ),
        plant(
            AGAINST,
            "TOKEN: ${{ github.token }}",
            read("jobs.verify.steps.env.TOKEN"),
        ),
        plant(
            AGAINST,
            "TOKEN: ${{ github . token }}",
            read("jobs.verify.steps.env.TOKEN"),
        ),
        plant(due, "GH_TOKEN: ${{ github.token }}", twice.to_owned()),
        plant(
            due,
            "TOKEN: ${{ github.token }}",
            read("jobs.ci-ok.steps.env.TOKEN"),
        ),
        (
            held,
            "          GH_TOKEN: ${{ github.TOKEN }}\n".to_owned(),
            read(listing),
        ),
        (
            held,
            "          GH_TOKEN: ${{ github['token'] }}\n".to_owned(),
            whole(listing),
        ),
        (
            held,
            "          GH_TOKEN: ${{ github[\"token\"] }}\n".to_owned(),
            whole(listing),
        ),
        plant(
            AGAINST,
            "RUN: ${{ toJSON(github) }}",
            whole("jobs.verify.steps.env.RUN"),
        ),
        plant(
            AGAINST,
            "ACTOR: ${{ github.actor }}",
            whole("jobs.verify.steps.env.ACTOR"),
        ),
    ];

    for (old, new, found) in &faults {
        assert_each_is_found(&[(old, new, &[found.as_str()])]);
    }
}

/// An expression that reads every secret, or the whole of `github`, is
/// found whatever its spaces and its case.
///
/// Scenario: the step that judges is given, in turn, every secret at once
/// and everything that GitHub knows of the run, each written with spaces
/// inside the call, and each again in capitals with a tab and a line break
/// inside it.
///
/// Expected behavior:
/// - each line that the scenario replaces stands once in the committed
///   workflow;
/// - each of the two that read `secrets` is one finding, that an expression
///   reads a secret;
/// - each of the two that read `github` is one finding, that an expression
///   reads `github` whole.
#[test]
fn an_expression_is_judged_whatever_its_spaces_and_its_case() {
    let place = "jobs.verify.steps.env.ALL";
    assert_each_is_found(&[
        (
            AGAINST,
            &with(AGAINST, "ALL: ${{ toJSON( secrets ) }}"),
            &[secret(place).as_str()],
        ),
        (
            AGAINST,
            &with(AGAINST, "ALL: \"${{ TOJSON(\\t SECRETS\\n) }}\""),
            &[secret(place).as_str()],
        ),
        (
            AGAINST,
            &with(AGAINST, "ALL: ${{ toJSON( github ) }}"),
            &[whole(place).as_str()],
        ),
        (
            AGAINST,
            &with(AGAINST, "ALL: \"${{ TOJSON(\\t GITHUB\\n) }}\""),
            &[whole(place).as_str()],
        ),
    ]);
}
