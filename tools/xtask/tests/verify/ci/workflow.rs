// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed workflow and manifest, beyond the structure: the workflow
//! judges once, against the plan's base, and hands the verdict the plan's
//! jobs; the tool links no YAML parser.

use serde_json::Value;

use super::WORKFLOW;
use super::shape::parse;

/// The scripts of the job `job` in the committed workflow, in order, each
/// with its step.
fn scripts(job: &str) -> Vec<(String, Value)> {
    parse(WORKFLOW.1)
        .pointer(&format!("/jobs/{job}/steps"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|step| {
            let script = step.get("run")?.as_str()?.to_owned();
            Some((script, step.clone()))
        })
        .collect()
}

/// The scripts of the job `job` that hold `words`.
fn holding(job: &str, words: &str) -> Vec<String> {
    scripts(job)
        .into_iter()
        .map(|(script, _)| script)
        .filter(|script| script.contains(words))
        .collect()
}

/// The job `plan` gives the plan as its outputs, and asks the planner of the
/// base on a pull request.
///
/// Scenario: the committed workflow's parsed document.
///
/// Expected behavior:
/// - the job `plan` gives the plan's two lines as its outputs;
/// - one script hands this planner what the planner of the base printed,
///   and plans a push to `main` alone;
/// - one script asks the planner of the base, which is built into a folder
///   of its own, never into the change's: in one folder cargo takes the two
///   checkouts for one crate, and runs the base's program as the change's.
#[test]
fn the_job_plan_gives_the_plan_and_asks_the_planner_of_the_base() {
    let document = parse(WORKFLOW.1);
    let output = |name: &str| {
        document
            .pointer(&format!("/jobs/plan/outputs/{name}"))
            .and_then(Value::as_str)
    };

    assert_eq!(output("due"), Some("${{ steps.plan.outputs.due }}"));
    assert_eq!(output("against"), Some("${{ steps.plan.outputs.against }}"));
    let planned = holding(
        "plan",
        "xtask plan --stage pr --base \"$BASE\" --main \"$mains\"",
    );
    assert_eq!(planned.len(), 1);
    assert!(planned[0].contains("xtask plan --stage main"));
    let asked = holding(
        "plan",
        "planner-of-the-base\" plan --stage pr --base \"$BASE\"",
    );
    assert_eq!(asked.len(), 1);
    assert!(asked[0].contains("--target-dir \"$RUNNER_TEMP/base-target\""));
    assert!(!asked[0].contains("$GITHUB_WORKSPACE/target"));
}

/// The workflow judges once, against the base that the plan gives, after
/// `doctor`, and hands the verdict the plan's jobs.
///
/// Scenario: the committed workflow's parsed document.
///
/// Expected behavior:
/// - one script of the workflow, in the job `verify`, runs `verify`: every
///   stage, against the plan's base; a script before it runs `doctor`;
/// - one script of `ci-ok` runs `verdict`, on the plan's jobs, with no token
///   in its environment.
#[test]
fn the_workflow_judges_once_against_the_base_that_the_plan_gives() {
    let judging: Vec<(String, String, Value)> = ["plan", "verify", "ci-ok"]
        .into_iter()
        .flat_map(|job| {
            scripts(job)
                .into_iter()
                .map(move |(script, step)| (job.to_owned(), script, step))
        })
        .filter(|(_, script, _)| script.contains("xtask verify"))
        .collect();
    assert_eq!(judging.len(), 1);
    let (job, script, step) = &judging[0];
    assert_eq!(job, "verify");
    assert_eq!(
        script,
        "set -euo pipefail\ncargo xtask verify --all --base \"$AGAINST\"\n"
    );
    assert_eq!(
        step.pointer("/env/AGAINST").and_then(Value::as_str),
        Some("${{ needs.plan.outputs.against }}")
    );
    let order: Vec<String> = scripts("verify")
        .into_iter()
        .map(|(script, _)| script)
        .collect();
    let doctor = order
        .iter()
        .position(|script| script == "set -euo pipefail\ncargo xtask doctor\n");
    let verify = order.iter().position(|run| run == script);
    assert!(doctor.is_some() && doctor < verify, "{doctor:?} {verify:?}");

    let verdicts: Vec<(String, Value)> = scripts("ci-ok")
        .into_iter()
        .filter(|(script, _)| script.contains("verdict"))
        .collect();
    assert_eq!(verdicts.len(), 1);
    assert_eq!(
        verdicts[0].0,
        "set -euo pipefail\n\"$RUNNER_TEMP/judge\" verdict --due \"$DUE\" --jobs \"$RUNNER_TEMP/jobs.json\"\n"
    );
    assert_eq!(
        verdicts[0].1.pointer("/env/DUE").and_then(Value::as_str),
        Some("${{ needs.plan.outputs.due }}")
    );
    assert_eq!(verdicts[0].1.pointer("/env/GH_TOKEN"), None);
}

/// The tool links no YAML parser: the parser of this file is a dependency
/// of the tool's tests alone.
///
/// Scenario: this crate's manifest, as committed, read as lines between its
/// table headers.
///
/// Expected behavior:
/// - `[dev-dependencies]` names the parser, and `[dependencies]` does not.
#[test]
fn the_tool_links_no_yaml_parser() {
    let manifest = include_str!("../../../Cargo.toml");
    let table = |header: &str| -> Vec<&str> {
        manifest
            .lines()
            .skip_while(|line| line.trim() != header)
            .skip(1)
            .take_while(|line| !line.starts_with('['))
            .filter_map(|line| line.split_once('=').map(|(name, _)| name.trim()))
            .collect()
    };

    assert!(table("[dev-dependencies]").contains(&"serde-saphyr"));
    assert!(!table("[dependencies]").contains(&"serde-saphyr"));
    assert!(table("[dependencies]").contains(&"serde_json"));
}
