// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed workflow of the release, held whole to its tables: each
//! step, each other key, and no credential that reaches a step.

use serde_json::Value;
use xtask::ci::LISTED;

use super::table::{JOBS, REST};
use crate::ci::shape::parse;
use crate::ci::workflow::{Held, flat, stated};

/// The workflow, as committed.
pub(super) const WORKFLOW: &str = include_str!("../../../../../../.github/workflows/release.yml");

/// Returns the script of the step named `name` of the job `publish`, as
/// the committed workflow holds it, or nothing where no such step runs one:
/// what a test of that step runs.
pub(super) fn script_of_publish(name: &str) -> String {
    parse(WORKFLOW)
        .pointer("/jobs/publish/steps")
        .and_then(Value::as_array)
        .and_then(|steps| {
            steps
                .iter()
                .find(|step| step.get("name").and_then(Value::as_str) == Some(name))
        })
        .and_then(|step| step.get("run"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

/// Every step of the workflow of the release is the table's, with its
/// script whole.
///
/// Scenario: the committed workflow is parsed, and the steps of each of its
/// jobs are set beside the steps of that job's table, in order: a step's
/// name, or its action where it has no name; each key it states beside its
/// name and its script; and its script.
///
/// Expected behavior:
/// - the workflow is the third that the tool lists, `release.yml`;
/// - its jobs are the ten of the table, in its order: `ref`, `notices`,
///   `linux`, `linux-arm`, `macos-arm64`, `macos-x86_64`, `windows`,
///   `windows-arm`, `installers` and `publish`, and each job's table holds
///   steps of that job alone;
/// - each job states as many steps as its table holds, each in its place
///   with the same name, the same keys with the same values, and the same
///   script, line for line.
#[test]
fn every_step_of_the_workflow_of_the_release_is_the_table_s() {
    let document = parse(WORKFLOW);
    let jobs: Vec<String> = document
        .get("jobs")
        .and_then(Value::as_object)
        .map_or_default(|jobs| jobs.keys().cloned().collect());
    let tabled: Vec<&str> = JOBS.iter().map(|(job, _)| *job).collect();

    assert_eq!(LISTED.get(2), Some(&"release.yml"));
    assert_eq!(
        tabled,
        [
            "ref",
            "notices",
            "linux",
            "linux-arm",
            "macos-arm64",
            "macos-x86_64",
            "windows",
            "windows-arm",
            "installers",
            "publish"
        ]
    );
    assert_eq!(jobs, tabled);
    for (job, steps) in JOBS {
        let held: Vec<Held> = steps
            .iter()
            .map(|step| {
                let keys = step
                    .keys
                    .iter()
                    .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
                    .collect();
                (step.name.to_owned(), keys, step.run.map(str::to_owned))
            })
            .collect();
        let stated = stated(&document, job);
        assert!(steps.iter().all(|step| step.job == job), "the job `{job}`");
        assert_eq!(stated.len(), held.len(), "the job `{job}`");
        for (place, (stated, held)) in stated.iter().zip(&held).enumerate() {
            assert_eq!(stated, held, "the job `{job}`, step {place}");
        }
    }
}

/// Every other key of the workflow of the release is the table's.
///
/// Scenario: the committed workflow is parsed, its jobs' steps are left
/// out, and every key that remains is flattened: the name, the one event
/// with its one input, the permissions and the variables at the top, and
/// each job's needs, condition, runner, time limit, environment,
/// permissions, shell, variables and outputs.
///
/// Expected behavior:
/// - the keys and their values are the table's: no key more, none less, and
///   no value another.
#[test]
fn every_other_key_of_the_workflow_of_the_release_is_the_table_s() {
    let mut document = parse(WORKFLOW);
    for job in document
        .get_mut("jobs")
        .and_then(Value::as_object_mut)
        .into_iter()
        .flat_map(|jobs| jobs.values_mut())
    {
        if let Some(job) = job.as_object_mut() {
            job.remove("steps");
        }
    }
    let mut stated = Vec::new();
    flat("", &document, &mut stated);
    stated.sort();
    let mut tabled: Vec<(String, String)> = REST
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect();
    tabled.sort();

    assert_eq!(stated, tabled);
}

/// No credential can reach a step of the workflow of the release but the
/// job `publish`'s, which runs from `main` alone, in its environment.
///
/// Scenario: the committed workflow is read whole, as text and as its
/// parsed document, whatever its tables say, and held to the allow-lists:
/// its trigger, its permissions, every expression, every action, and every
/// key of the workflow, of a job, of a step and of an `env`; and its
/// scripts to the tripwire of plain spellings. Each thing found is a line of
/// the assertion's message, so that the line that `verify` prints for this
/// test, failed, holds the first.
///
/// Expected behavior:
/// - nothing is found: it starts by hand alone with its one input, grants
///   nothing at its top and `contents: read` alone in each job but
///   `publish`, which runs in the environment `release` on its one
///   condition with its own grants; it holds no expression, action or key
///   outside its lists, and no script of another job holds a plain
///   spelling of an upload.
#[test]
fn no_credential_can_reach_a_step_of_the_workflow_of_the_release_but_the_publishing_job_s() {
    let document = parse(WORKFLOW);

    let reached = super::credentials::reaching(WORKFLOW, &document);

    assert!(reached.is_empty(), "{}", reached.join("\n"));
}
