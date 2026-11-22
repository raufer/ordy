// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed workflow of the benchmark, held whole by equality with the
//! tables of `table.rs`, as the first workflow is by its own.

use serde_json::Value;
use xtask::ci::LISTED;

use super::table::{REST, STEPS};
use crate::ci::shape::parse;
use crate::ci::workflow::{Held, flat, stated};

/// The workflow, as committed.
pub(super) const WORKFLOW: &str = include_str!("../../../../../../.github/workflows/bench.yml");

/// Every step of the workflow of the benchmark is the table's, with its script whole.
///
/// Scenario: the committed workflow is parsed, and the steps of its one job
/// are set beside the table's, in order: a step's name, or its action where
/// it has no name; each key it states beside its name and its script; and
/// its script.
///
/// Expected behavior:
/// - the workflow is the first that the tool lists, `bench.yml`;
/// - its one job is `parse`, and the table holds steps of no other job;
/// - the job states the seven steps of the table, each in its place with
///   the same name, the same keys with the same values, and the same script,
///   line for line.
#[test]
fn every_step_of_the_workflow_of_the_benchmark_is_the_table_s() {
    let document = parse(WORKFLOW);
    let jobs: Vec<String> = document
        .get("jobs")
        .and_then(Value::as_object)
        .map_or_default(|jobs| jobs.keys().cloned().collect());
    let tabled: Vec<Held> = STEPS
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

    assert_eq!(LISTED.first(), Some(&"bench.yml"));
    assert_eq!(jobs, ["parse"]);
    assert!(STEPS.iter().all(|step| step.job == "parse"));
    let stated = stated(&document, "parse");
    assert_eq!(stated.len(), 7);
    assert_eq!(stated, tabled);
}

/// Every other key of the workflow of the benchmark is the table's.
///
/// Scenario: the committed workflow is parsed, its job's steps are left out,
/// and every key that remains is flattened: the name, the one event, which
/// is a start by hand, the permissions and the environment at the top, and
/// the job's runner, time limit and permissions.
///
/// Expected behavior:
/// - the keys and their values are the table's: no key more, none less, and
///   no value another, so that the workflow starts on no other event, has no
///   permission at its top, and reads the repository's contents alone.
#[test]
fn every_other_key_of_the_workflow_of_the_benchmark_is_the_table_s() {
    let mut document = parse(WORKFLOW);
    if let Some(job) = document
        .pointer_mut("/jobs/parse")
        .and_then(Value::as_object_mut)
    {
        job.remove("steps");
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
