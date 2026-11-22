// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed workflow of the release's dry run: held whole by equality
//! with the tables of `table.rs` and `scripts.rs`, as the other workflows are
//! by theirs; and held, on its parsed document, to publishing nothing, so
//! that an edit that changes the workflow and its tables together still
//! cannot make it publish. What it builds with, the profiles and maturin's
//! settings, is held in `profiles.rs`.

mod profiles;
mod scripts;
mod table;

use serde_json::{Map, Value};
use xtask::ci::LISTED;

use self::table::{REST, STEPS};
use super::shape::parse;
use super::workflow::{Held, flat, stated};

/// The workflow, as committed.
const WORKFLOW: &str = include_str!("../../../../../../.github/workflows/release.yml");

/// The actions that a step may use, by the name before `@`: none of them
/// sends anything out of the run.
const ACTIONS: [&str; 1] = ["actions/checkout"];

/// What no script holds: each starts a program that publishes, tags or
/// makes a release, or reads a token that could.
const PUBLISHING: [&str; 13] = [
    "twine",
    "uv publish",
    "maturin publish",
    "maturin upload",
    "cargo publish",
    "gh release",
    "gh api",
    "git tag",
    "git push",
    "GITHUB_TOKEN",
    "GH_TOKEN",
    "ACTIONS_ID_TOKEN",
    "ACTIONS_RUNTIME_TOKEN",
];

/// What no line of a script that starts `curl` holds: each makes it send
/// something in place of fetching.
const SENDING: [&str; 8] = [
    "--data",
    "-d ",
    "--form",
    "-F ",
    "--upload-file",
    "-T ",
    "--request",
    "-X ",
];

/// Returns what in the parsed `document` could publish, tag or make a
/// release, each as a sentence; nothing for a workflow that cannot.
fn publishing(document: &Value) -> Vec<String> {
    let mut found = Vec::new();
    let events: Vec<&String> = document
        .get("on")
        .and_then(Value::as_object)
        .map_or_default(|events| events.keys().collect());
    if events != ["workflow_dispatch"] {
        found.push(format!(
            "the workflow starts on {events:?}, and not by hand alone"
        ));
    }
    if document.get("permissions") != Some(&Value::Object(Map::new())) {
        found.push("the workflow grants a permission at its top".to_owned());
    }
    let read = serde_json::json!({ "contents": "read" });
    let jobs = document.get("jobs").and_then(Value::as_object);
    for (id, job) in jobs.into_iter().flatten() {
        if job.get("permissions") != Some(&read) {
            found.push(format!(
                "the job `{id}` is granted more or other than `contents: read`"
            ));
        }
        for key in ["environment", "secrets", "uses"] {
            if job.get(key).is_some() {
                found.push(format!("the job `{id}` states `{key}`"));
            }
        }
        let steps = job.get("steps").and_then(Value::as_array);
        for step in steps.into_iter().flatten() {
            if let Some(action) = step.get("uses").and_then(Value::as_str) {
                let name = action.split_once('@').map_or(action, |(name, _)| name);
                if !ACTIONS.contains(&name) {
                    found.push(format!("a step of `{id}` uses `{action}`"));
                }
            }
            let script = step.get("run").and_then(Value::as_str).unwrap_or_default();
            for word in PUBLISHING.iter().filter(|word| script.contains(**word)) {
                found.push(format!("a script of `{id}` holds `{word}`"));
            }
            for line in script.lines().filter(|line| line.contains("curl")) {
                for flag in SENDING.iter().filter(|flag| line.contains(**flag)) {
                    found.push(format!(
                        "a script of `{id}` sends with `curl {}`",
                        flag.trim()
                    ));
                }
            }
        }
    }
    let mut all = Vec::new();
    flat("", document, &mut all);
    for (at, text) in &all {
        if at.split('.').any(|key| key == "id-token") {
            found.push(format!("`{at}` asks for an identity token"));
        }
        if text.contains("secrets") || text.contains("github.token") {
            found.push(format!("`{at}` reads `{text}`"));
        }
    }
    found
}

/// Every step of the workflow of the release is the table's, with its
/// script whole.
///
/// Scenario: the committed workflow is parsed, and the steps of each of its
/// two jobs are set beside the table's steps of that job, in order: a step's
/// name, or its action where it has no name; each key it states beside its
/// name and its script; and its script.
///
/// Expected behavior:
/// - the workflow is the second that the tool lists, `release.yml`;
/// - its jobs are `ref` and `build`, and the table holds steps of no other
///   job;
/// - each job states as many steps as the table holds for it, each in its
///   place with the same name, the same keys with the same values, and the
///   same script, line for line.
#[test]
fn every_step_of_the_workflow_of_the_release_is_the_table_s() {
    let document = parse(WORKFLOW);
    let jobs: Vec<String> = document
        .get("jobs")
        .and_then(Value::as_object)
        .map_or_default(|jobs| jobs.keys().cloned().collect());
    let tabled = |job: &str| -> Vec<Held> {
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
    };

    assert_eq!(LISTED.get(1), Some(&"release.yml"));
    assert_eq!(jobs, ["ref", "build"]);
    assert!(
        STEPS
            .iter()
            .all(|step| step.job == "ref" || step.job == "build")
    );
    for job in &jobs {
        let (stated, tabled) = (stated(&document, job), tabled(job));
        assert_eq!(stated.len(), tabled.len(), "the job `{job}`");
        for (place, (stated, tabled)) in stated.iter().zip(&tabled).enumerate() {
            assert_eq!(stated, tabled, "the job `{job}`, step {place}");
        }
    }
}

/// Every other key of the workflow of the release is the table's.
///
/// Scenario: the committed workflow is parsed, its jobs' steps are left
/// out, and every key that remains is flattened: the name, the one event,
/// the permissions and the environment at the top, and each job's needs,
/// runner, time limit and permissions.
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

/// The workflow of the release publishes nothing, and cannot.
///
/// Scenario: the committed workflow is parsed and read whole, whatever its
/// tables say: its events, its permissions, each job's keys, each step's
/// action and script, and every text at any depth.
///
/// Expected behavior:
/// - nothing in it could publish: it starts by hand alone; it grants no
///   permission at its top and `contents: read` alone in each job; no job
///   runs in an environment, passes secrets or calls another workflow; no
///   step uses an action but a checkout; no script starts a program that
///   publishes, tags or makes a release, reads a token, or sends with
///   `curl`; and nothing asks for an identity token or reads a secret or
///   the run's token.
#[test]
fn the_workflow_of_the_release_publishes_nothing() {
    let document = parse(WORKFLOW);

    assert_eq!(publishing(&document), Vec::<String>::new());
}

/// Each way of making the workflow of the release publish is found.
///
/// Scenario: in turn, one line of the committed workflow is replaced, so
/// that it starts on a push of a tag as well; the build job is granted an
/// identity token; it runs in the environment `release`; a step uses the
/// action that uploads to Python's package index; a script uploads with
/// uv; a script sends a file with `curl`; and a step reads a secret.
///
/// Expected behavior:
/// - each line that the scenario replaces stands once in the committed
///   workflow;
/// - each planted workflow gives exactly the sentences beside it.
#[test]
fn each_way_of_making_the_workflow_of_the_release_publish_is_found() {
    let faults: [(&str, &str, &[&str]); 7] = [
        (
            "on:\n  workflow_dispatch:\n",
            "on:\n  workflow_dispatch:\n  push:\n    tags: [\"v*\"]\n",
            &["the workflow starts on [\"workflow_dispatch\", \"push\"], and not by hand alone"],
        ),
        (
            "    timeout-minutes: 45\n    permissions:\n      contents: read\n",
            "    timeout-minutes: 45\n    permissions:\n      contents: read\n      id-token: write\n",
            &[
                "the job `build` is granted more or other than `contents: read`",
                "`jobs.build.permissions.id-token` asks for an identity token",
            ],
        ),
        (
            "    timeout-minutes: 45\n",
            "    timeout-minutes: 45\n    environment: release\n",
            &["the job `build` states `environment`"],
        ),
        (
            "      - name: Install the pinned Rust toolchain\n",
            "      - uses: pypa/gh-action-pypi-publish@0000000000000000000000000000000000000000\n      - name: Install the pinned Rust toolchain\n",
            &[
                "a step of `build` uses `pypa/gh-action-pypi-publish@0000000000000000000000000000000000000000`",
            ],
        ),
        (
            "          ls -l \"$out\"\n",
            "          ls -l \"$out\"\n          uv publish \"$out\"/*\n",
            &["a script of `build` holds `uv publish`"],
        ),
        (
            "--retry 3 --output",
            "--retry 3 --upload-file \"$out\" --output",
            &["a script of `build` sends with `curl --upload-file`"],
        ),
        (
            "          UV_PYTHON_DOWNLOADS: never\n",
            "          UV_PYTHON_DOWNLOADS: never\n          KEY: ${{ secrets.KEY }}\n",
            &["`jobs.build.steps.7.env.KEY` reads `${{ secrets.KEY }}`"],
        ),
    ];

    for (old, new, expected) in faults {
        let planted = WORKFLOW.replacen(old, new, 1);
        let mut found = publishing(&parse(&planted));
        found.sort();
        let mut expected: Vec<String> = expected.iter().map(|line| (*line).to_owned()).collect();
        expected.sort();
        assert_eq!(WORKFLOW.matches(old).count(), 1, "{old}");
        assert_eq!(found, expected, "{new}");
    }
}
