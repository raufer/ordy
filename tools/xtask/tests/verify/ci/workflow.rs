// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed workflow, held whole by equality with the tables of
//! `table.rs`: every step of every job, with its script and each key it
//! states, and every other key and value. The folder of workflows, held to
//! the tool's list, and every workflow in it, held to run each job on a
//! label that names its system's release: the tests of these two read the
//! tree's folder from the disk, since no file that is not there can be read
//! at build time.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::Value;
use xtask::ci::{LISTED, WORKFLOWS};

use super::shape::parse;
use super::table::{REST, STEPS};

/// The workflow, as committed, and its path from the root.
pub(crate) const WORKFLOW: (&str, &str) = (
    ".github/workflows/ci.yml",
    include_str!("../../../../../.github/workflows/ci.yml"),
);

/// One step as the table spells it: its name, or its action where it has no
/// name; each key it states beside those, by key; and its script.
pub(super) type Held = (String, Vec<(String, String)>, Option<String>);

/// Flattens `value` under `at` into `out`: a key of a map follows a full
/// stop, a place in a list is its number, and a value is its text; a map or
/// a list that holds nothing is a value.
pub(super) fn flat(at: &str, value: &Value, out: &mut Vec<(String, String)>) {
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
pub(super) fn stated(document: &Value, job: &str) -> Vec<Held> {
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

/// The folder of workflows holds the listed workflows, and no other file.
///
/// Scenario: the folder `.github/workflows` of the tree that this test was
/// built in is read from the disk, every entry of it, whatever its name and
/// whether it is a file or a folder.
///
/// Expected behavior:
/// - the folder's entries, by name, are the tool's list: `bench.yml`,
///   `ci.yml`, `release.yml` and `rules.yml`, and no other;
/// - the second listed workflow is the workflow that these tests hold, at
///   its path from the root.
#[test]
fn the_folder_of_workflows_holds_the_listed_workflows_and_no_other() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows");

    let mut names: Vec<String> = std::fs::read_dir(&folder)
        .expect("the folder of workflows is there")
        .map(|entry| {
            let entry = entry.expect("an entry of the folder is read");
            entry.file_name().to_string_lossy().into_owned()
        })
        .collect();
    names.sort();

    assert_eq!(names, LISTED);
    assert_eq!(LISTED, ["bench.yml", "ci.yml", "release.yml", "rules.yml"]);
    assert_eq!(format!("{WORKFLOWS}/{}", LISTED[1]), WORKFLOW.0);
}

/// A plant of a label that GitHub moves: the file of the workflow, the text
/// that the plant replaces and what replaces it, and the job and the label
/// that are then found.
type Moved = (
    &'static str,
    &'static str,
    &'static str,
    (&'static str, &'static str),
);

/// One plant in each workflow, each in one of the forms that a `runs-on`
/// takes: a label alone, a list, and a map whose `labels` name a label
/// that stays beside the one that moves.
const MOVED: [Moved; 4] = [
    (
        "bench.yml",
        "  parse:\n    runs-on: ubuntu-24.04\n",
        "  parse:\n    runs-on: ubuntu-latest\n",
        ("parse", "ubuntu-latest"),
    ),
    (
        "ci.yml",
        "  scan:\n    runs-on: ubuntu-26.04\n",
        "  scan:\n    runs-on: [ubuntu-latest]\n",
        ("scan", "ubuntu-latest"),
    ),
    (
        "release.yml",
        "  windows:\n    needs: [ref, notices]\n    runs-on: windows-2025\n",
        "  windows:\n    needs: [ref, notices]\n    runs-on: windows-latest\n",
        ("windows", "windows-latest"),
    ),
    (
        "rules.yml",
        "  drift:\n    runs-on: ubuntu-26.04\n",
        "  drift:\n    runs-on:\n      group: hosted\n      labels: [ubuntu-24.04, macos-latest]\n",
        ("drift", "macos-latest"),
    ),
];

/// Every workflow of the folder `.github/workflows` of the tree that the
/// tests were built in, read from the disk: its file's name and its text,
/// by name. A folder that cannot be read gives no workflow, and a file that
/// cannot be read gives no text, so that a test that reads them finds the
/// list of workflows short or a workflow with no job.
fn committed() -> Vec<(String, String)> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows");
    let mut read: Vec<(String, String)> = std::fs::read_dir(&folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| {
            let path = entry.path();
            let name = path
                .file_name()
                .map_or_default(|name| name.to_string_lossy().into_owned());
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            (name, text)
        })
        .collect();
    read.sort();
    read
}

/// Each label that a `runs-on` names: a label alone, each label of a list,
/// or each of the `labels` of a map, which names a group of runners beside
/// them.
fn labels(runs_on: &Value) -> Vec<String> {
    match runs_on {
        Value::String(label) => vec![label.clone()],
        Value::Array(items) => items.iter().flat_map(labels).collect(),
        Value::Object(map) => map.get("labels").map_or_default(labels),
        Value::Null | Value::Bool(_) | Value::Number(_) => Vec::new(),
    }
}

/// Each job of `document`, by its id, with the labels of its runner.
fn runners(document: &Value) -> Vec<(String, Vec<String>)> {
    document
        .get("jobs")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .map(|(job, body)| {
            let named = body.get("runs-on").map_or_default(labels);
            (job.clone(), named)
        })
        .collect()
}

/// Each job of `document` with each label of its runner that ends in
/// `-latest`, a label that GitHub moves to its next image.
fn moving(document: &Value) -> Vec<(String, String)> {
    runners(document)
        .into_iter()
        .flat_map(|(job, named)| {
            named
                .into_iter()
                .filter(|label| label.ends_with("-latest"))
                .map(move |label| (job.clone(), label))
        })
        .collect()
}

/// No workflow runs a job on a label that GitHub moves to its next image,
/// so that the system under a run changes only with a commit, and the zsh
/// that `verify` installs stays at a version of its one Ubuntu release.
///
/// Scenario: every workflow of the folder `.github/workflows` of the tree
/// that this test was built in is read from the disk and parsed, and the
/// labels that each job's `runs-on` names are read, as a label alone, a
/// list or the `labels` of a map.
///
/// Expected behavior:
/// - the workflows read are the tool's list;
/// - each workflow has a job, and each job names a label;
/// - no label ends in `-latest`.
#[test]
fn no_workflow_runs_a_job_on_a_label_that_github_moves() {
    let workflows = committed();
    let names: Vec<&str> = workflows.iter().map(|(name, _)| name.as_str()).collect();

    assert_eq!(names, LISTED);
    for (name, text) in &workflows {
        let document = parse(text);
        let runners = runners(&document);
        assert!(!runners.is_empty(), "`{name}` has no job");
        for (job, named) in &runners {
            assert!(
                !named.is_empty(),
                "the job `{job}` of `{name}` names no label"
            );
        }
        assert_eq!(moving(&document), Vec::<(String, String)>::new(), "{name}");
    }
}

/// A label that GitHub moves is found in each workflow, though the plant
/// changes no row of the workflow but those of one job's runner, which its
/// table, edited alike, would hold whole.
///
/// Scenario: in each workflow, as read from the disk, one job's runner is
/// replaced by each plant of `MOVED`: `parse` of `bench.yml` on
/// `ubuntu-latest` alone, `scan` of `ci.yml` on a list of it, `windows` of
/// `release.yml` on `windows-latest`, and `drift` of `rules.yml` on a map
/// whose `labels` are `ubuntu-24.04` and `macos-latest`.
///
/// Expected behavior:
/// - the text that each plant replaces stands once in its workflow;
/// - each row that differs between the workflow and its planted copy,
///   flattened as the tables flatten them, is a row of that job's
///   `runs-on`, and some row differs;
/// - the workflow names no label that ends in `-latest`, and its planted
///   copy names that job with the planted label alone: `ubuntu-24.04`,
///   beside `macos-latest`, is not found.
#[test]
fn a_label_that_github_moves_is_found_in_each_workflow_whose_table_would_hold_it() {
    let workflows = committed();
    for (file, old, new, (job, label)) in MOVED {
        let text = workflows
            .iter()
            .find(|(name, _)| name == file)
            .map_or("", |(_, text)| text.as_str());
        let planted = text.replacen(old, new, 1);
        let (before, after) = (parse(text), parse(&planted));
        let (mut was, mut is) = (Vec::new(), Vec::new());
        flat("", &before, &mut was);
        flat("", &after, &mut is);
        let (was, is): (BTreeSet<_>, BTreeSet<_>) =
            (was.into_iter().collect(), is.into_iter().collect());
        let differ: Vec<&str> = was
            .symmetric_difference(&is)
            .map(|(key, _)| key.as_str())
            .collect();
        let runner = format!("jobs.{job}.runs-on");

        assert_eq!(text.matches(old).count(), 1, "{file}: {old}");
        assert!(!differ.is_empty(), "{file}: no row differs");
        assert!(
            differ.iter().all(|key| key.starts_with(&runner)),
            "{file}: {differ:?}"
        );
        assert_eq!(moving(&before), Vec::<(String, String)>::new(), "{file}");
        assert_eq!(
            moving(&after),
            [(job.to_owned(), label.to_owned())],
            "{file}"
        );
    }
}
