// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed workflow, held whole by equality with the tables of
//! `table.rs`: every step of every job, with its script and each key it
//! states, and every other key and value. The folder of workflows, held to
//! the tool's list: one test here reads the tree's folder from the disk,
//! since no file that is not there can be read at build time. And the
//! committed manifest: the tool links no YAML parser.

use std::path::Path;

use serde_json::Value;
use xtask::ci::{LISTED, WORKFLOWS};

use super::WORKFLOW;
use super::shape::parse;
use super::table::{REST, STEPS};

/// One step as the table spells it: its name, or its action where it has no
/// name; each key it states beside those, by key; and its script.
type Held = (String, Vec<(String, String)>, Option<String>);

/// Flattens `value` under `at` into `out`: a key of a map follows a full
/// stop, a place in a list is its number, and a value is its text; a map or
/// a list that holds nothing is a value.
fn flat(at: &str, value: &Value, out: &mut Vec<(String, String)>) {
    let under = |key: &str| {
        if at.is_empty() {
            key.to_owned()
        } else {
            format!("{at}.{key}")
        }
    };
    match value {
        Value::Object(map) if !map.is_empty() => {
            for (key, inner) in map {
                flat(&under(key), inner, out);
            }
        }
        Value::Array(items) if !items.is_empty() => {
            for (index, inner) in items.iter().enumerate() {
                flat(&under(&index.to_string()), inner, out);
            }
        }
        Value::String(text) => out.push((at.to_owned(), text.clone())),
        Value::Object(_) | Value::Array(_) | Value::Null | Value::Bool(_) | Value::Number(_) => {
            out.push((at.to_owned(), value.to_string()));
        }
    }
}

/// The steps that the job `job` of `document` states, in order.
fn stated(document: &Value, job: &str) -> Vec<Held> {
    document
        .pointer(&format!("/jobs/{job}/steps"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|step| {
            let text = |key: &str| step.get(key).and_then(Value::as_str).map(str::to_owned);
            let mut rest = step.as_object().cloned().unwrap_or_default();
            rest.remove("name");
            rest.remove("run");
            let mut keys = Vec::new();
            if !rest.is_empty() {
                flat("", &Value::Object(rest), &mut keys);
            }
            keys.sort();
            let name = text("name").or_else(|| text("uses")).unwrap_or_default();
            (name, keys, text("run"))
        })
        .collect()
}

/// The steps that the table holds for the job `job`, in order.
fn tabled(job: &str) -> Vec<Held> {
    STEPS
        .iter()
        .filter(|step| step.job == job)
        .map(|step| {
            let keys = step
                .keys
                .iter()
                .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
                .collect();
            (step.name.to_owned(), keys, step.run.map(str::to_owned))
        })
        .collect()
}

/// Every step of the committed workflow is the table's: its script, whole,
/// its environment, and every other key it states.
///
/// Scenario: the committed workflow is parsed, and the steps of each of its
/// jobs are set beside the table's steps of that job, in order: a step's
/// name, or its action where it has no name; each key it states beside its
/// name and its script, a key of `with` or of `env` after a full stop; and
/// its script.
///
/// Expected behavior:
/// - the workflow's jobs are the table's jobs, and no other;
/// - each job states as many steps as the table holds for it;
/// - each step, in its place, is the table's: the same name, the same keys
///   with the same values, and the same script, line for line.
#[test]
fn every_step_of_the_workflow_is_the_table_s_with_its_script_whole() {
    let document = parse(WORKFLOW.1);
    let mut jobs: Vec<String> = document
        .get("jobs")
        .and_then(Value::as_object)
        .map_or_default(|jobs| jobs.keys().cloned().collect());
    jobs.sort();
    let mut held: Vec<&str> = STEPS.iter().map(|step| step.job).collect();
    held.sort_unstable();
    held.dedup();

    assert_eq!(jobs, held);
    for job in &jobs {
        let (stated, tabled) = (stated(&document, job), tabled(job));
        assert_eq!(stated.len(), tabled.len(), "the job `{job}`");
        for (place, (stated, tabled)) in stated.iter().zip(&tabled).enumerate() {
            assert_eq!(stated, tabled, "the job `{job}`, step {place}");
        }
    }
}

/// Every key of the committed workflow outside its jobs' steps is the
/// table's, with its value.
///
/// Scenario: the committed workflow is parsed, each job's steps are left
/// out, and every key that remains is flattened: the name, the events, the
/// concurrency, the permissions and the environment at the top, and each
/// job's needs, condition, runner, time limit, permissions and outputs.
///
/// Expected behavior:
/// - the keys and their values are the table's: no key more, none less, and
///   no value another.
#[test]
fn every_other_key_of_the_workflow_is_the_table_s() {
    let mut document = parse(WORKFLOW.1);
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

/// The folder of workflows holds the listed workflow, and no other file.
///
/// Scenario: the folder `.github/workflows` of the tree that this test was
/// built in is read from the disk, every entry of it, whatever its name and
/// whether it is a file or a folder.
///
/// Expected behavior:
/// - the folder's entries, by name, are the tool's list: `ci.yml` alone;
/// - the one listed workflow is the workflow that these tests hold, at its
///   path from the root.
#[test]
fn the_folder_of_workflows_holds_the_listed_workflow_and_no_other() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(WORKFLOWS);

    let mut names: Vec<String> = std::fs::read_dir(&folder)
        .expect("the folder of workflows is there")
        .map(|entry| {
            let entry = entry.expect("an entry of the folder is read");
            entry.file_name().to_string_lossy().into_owned()
        })
        .collect();
    names.sort();

    assert_eq!(names, LISTED);
    assert_eq!(LISTED, ["ci.yml"]);
    assert_eq!(format!("{WORKFLOWS}/{}", LISTED[0]), WORKFLOW.0);
}

/// The tool links no YAML parser: the parser of these tests is a dependency
/// of the tool's tests alone.
///
/// Scenario: this crate's manifest, as committed, read as lines between its
/// table headers.
///
/// Expected behavior:
/// - `[dev-dependencies]` names the parser;
/// - `[dependencies]` does not name it, and names `serde_json`, so that the
///   reading of the manifest is known to find a name that is there.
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
