// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed workflow of the release's dry run: held whole by equality
//! with the tables of `table.rs`, `table/` and `scripts/`, as the other
//! workflows are by theirs; and held to admit no credential, by the allow-lists of
//! `credentials.rs`, so that an edit that changes the workflow and its
//! tables together still cannot make it publish. `planted.rs` plants each
//! way in, and `profiles.rs` holds what it builds with.

mod credentials;
mod notices;
mod planted;
mod profiles;
mod scripts;
mod table;
mod tools;

use serde_json::Value;
use xtask::ci::LISTED;

use self::table::{JOBS, REST};
use super::shape::parse;
use super::workflow::{Held, flat, stated};

/// The workflow, as committed.
const WORKFLOW: &str = include_str!("../../../../../../.github/workflows/release.yml");

/// Every step of the workflow of the release is the table's, with its
/// script whole.
///
/// Scenario: the committed workflow is parsed, and the steps of each of its
/// jobs are set beside the steps of that job's table, in order: a step's
/// name, or its action where it has no name; each key it states beside its
/// name and its script; and its script.
///
/// Expected behavior:
/// - the workflow is the second that the tool lists, `release.yml`;
/// - its jobs are the nine of the table, in its order: `ref`, `notices`,
///   `linux`, `linux-arm`, `macos-arm64`, `macos-x86_64`, `windows`,
///   `windows-arm` and `installers`, and each job's table holds steps of
///   that job alone;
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

    assert_eq!(LISTED.get(1), Some(&"release.yml"));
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
            "installers"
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
/// out, and every key that remains is flattened: the name, the one event,
/// the permissions and the environment at the top, and each job's needs,
/// runner, time limit, permissions, shell, environment and outputs.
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

/// No credential can reach a step of the workflow of the release, so it
/// publishes nothing.
///
/// Scenario: the committed workflow is read whole, as text and as its
/// parsed document, whatever its tables say, and held to the allow-lists:
/// its trigger, its permissions, every expression, every action, and every
/// key of the workflow, of a job, of a step and of an `env`; and its
/// scripts to the tripwire of plain spellings.
///
/// Expected behavior:
/// - nothing is found: it starts by hand alone, grants nothing at its top
///   and `contents: read` alone in each job, holds no expression, action or
///   key outside its lists, and no script holds a plain spelling of an
///   upload.
#[test]
fn no_credential_can_reach_a_step_of_the_workflow_of_the_release() {
    let document = parse(WORKFLOW);

    assert_eq!(
        credentials::reaching(WORKFLOW, &document),
        Vec::<String>::new()
    );
}
