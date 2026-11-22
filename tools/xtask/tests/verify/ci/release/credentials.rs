// SPDX-License-Identifier: MIT OR Apache-2.0
//! What could reach a step of the release's workflow, held by allow-lists:
//! no upload, tag or release can authenticate without an identity token or
//! a secret, so the workflow is held to admit no credential by structure,
//! whatever its scripts say. Its trigger, its permissions, its runners,
//! every expression, every action and every key of the workflow, of a job,
//! of a step and of an `env` are each one of a fixed list written out here,
//! and anything else is a finding, in any spelling. A list of refused spellings over the
//! scripts stays beside them as a tripwire for the plain ones alone: a
//! script can always be written another way, and the hold is that no
//! credential reaches it.

use std::collections::BTreeSet;

use serde_json::{Map, Value};

use crate::ci::workflow::flat;

/// The keys that the workflow states at its top.
const TOP_KEYS: [&str; 5] = ["name", "on", "permissions", "env", "jobs"];

/// The keys that a job states.
const JOB_KEYS: [&str; 8] = [
    "needs",
    "runs-on",
    "timeout-minutes",
    "permissions",
    "defaults",
    "env",
    "outputs",
    "steps",
];

/// The keys that a step states.
const STEP_KEYS: [&str; 7] = ["name", "id", "uses", "with", "env", "run", "if"];

/// The labels of GitHub's hosted runners that a job runs on, byte for byte:
/// a runner of the repository's own could hold what a hosted one does not.
const RUNNERS: [&str; 6] = [
    "ubuntu-latest",
    "ubuntu-24.04-arm",
    "macos-15",
    "macos-15-intel",
    "windows-latest",
    "windows-11-arm",
];

/// The variables that the workflow's `env` or a step's sets.
const ENV_KEYS: [&str; 4] = [
    "CARGO_TERM_COLOR",
    "CARGO_INCREMENTAL",
    "REF",
    "UV_PYTHON_PREFERENCE",
];

/// The variables that a job's `env` sets: the job's system, its runner's
/// triple, the tools it fetches for that triple, and the folder of the
/// wheels it runs. `TOOLS` and `TRIPLE` are set here alone, so that what
/// a job fetches is read from one place.
const JOB_ENV_KEYS: [&str; 4] = ["SYSTEM", "TRIPLE", "TOOLS", "WHEELS"];

/// The one value of a job's `defaults`: its scripts run under bash, on
/// Windows as elsewhere, and under no other program.
const DEFAULTS: &str = r#"{"run":{"shell":"bash"}}"#;

/// The checkout, by its full commit, which a step uses with
/// `persist-credentials: false` alone.
const CHECKOUT: &str = "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1";

/// The action that keeps an artefact with the run, by its full commit: a
/// step uses it with `name`, `path`, `retention-days: 1` and
/// `if-no-files-found: error`, and nothing else.
const UPLOAD: &str = "actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9";

/// The action that fetches an artefact of the run, by its full commit: a
/// step uses it with `artifact-ids` and `path`, and nothing else.
const DOWNLOAD: &str = "actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333";

/// Every expression that the workflow holds, byte for byte: the ref, the
/// summary's condition, and the ids of the artefacts that jobs keep and
/// fetch.
const EXPRESSIONS: [&str; 9] = [
    "${{ github.ref }}",
    "${{ always() }}",
    "${{ steps.keep.outputs.artifact-id }}",
    "${{ needs.notices.outputs.artifact }}",
    "${{ needs.linux.outputs.artifact }}",
    "${{ needs.linux-arm.outputs.artifact }}",
    "${{ needs.macos-arm64.outputs.artifact }}",
    "${{ needs.macos-x86_64.outputs.artifact }}",
    "${{ needs.windows.outputs.artifact }}",
];

/// Every condition that a step runs on, byte for byte.
const CONDITIONS: [&str; 1] = ["${{ always() }}"];

/// The tripwire: the plain spellings of a program that publishes, tags or
/// makes a release, or of a token that could, which no script holds.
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

/// The tripwire's plain spellings of `curl` sending in place of fetching,
/// read on a line that starts `curl`.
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

/// Returns a value as one line of JSON.
fn shown(value: Option<&Value>) -> String {
    value.map_or_else(|| "null".to_owned(), Value::to_string)
}

/// Returns a sentence for each thing in the workflow, whose text is `text`
/// and whose parsed document is `document`, that the allow-lists do not
/// admit, and for each plain spelling that the tripwire finds; nothing for
/// a workflow that no credential can reach.
pub(super) fn reaching(text: &str, document: &Value) -> Vec<String> {
    let mut found = Vec::new();
    let Some(top) = document.as_object() else {
        return vec!["the workflow does not read as a map".to_owned()];
    };
    let on = top.get("on");
    let by_hand = match on {
        Some(Value::String(event)) => event == "workflow_dispatch",
        Some(Value::Array(events)) => events.as_slice() == [Value::from("workflow_dispatch")],
        Some(Value::Object(events)) => {
            events.len() == 1
                && events.get("workflow_dispatch").is_some_and(|given| {
                    given.is_null() || given.as_object().is_some_and(Map::is_empty)
                })
        }
        Some(Value::Null | Value::Bool(_) | Value::Number(_)) | None => false,
    };
    if !by_hand {
        found.push(format!(
            "the workflow starts on {}, and not by hand alone",
            shown(on)
        ));
    }
    for key in top.keys().filter(|key| !TOP_KEYS.contains(&key.as_str())) {
        found.push(format!("the workflow states `{key}` at its top"));
    }
    if top.get("permissions") != Some(&Value::Object(Map::new())) {
        found.push(format!(
            "the workflow grants {} at its top, where it grants nothing",
            shown(top.get("permissions"))
        ));
    }
    environment("the workflow", top.get("env"), &ENV_KEYS, &mut found);
    match top.get("jobs") {
        Some(Value::Object(jobs)) => {
            for (id, job) in jobs {
                self::job(id, job, &mut found);
            }
        }
        Some(_) | None => found.push("the workflow's `jobs` is not a map".to_owned()),
    }
    expressions(text, document, &mut found);
    found
}

/// What one job, `id`, admits: its keys, its runner, its permissions and its
/// steps.
fn job(id: &str, job: &Value, found: &mut Vec<String>) {
    let Some(job) = job.as_object() else {
        found.push(format!("the job `{id}` is not a map"));
        return;
    };
    for key in job.keys().filter(|key| !JOB_KEYS.contains(&key.as_str())) {
        found.push(format!("the job `{id}` states `{key}`"));
    }
    if !job
        .get("runs-on")
        .and_then(Value::as_str)
        .is_some_and(|label| RUNNERS.contains(&label))
    {
        found.push(format!(
            "the job `{id}` runs on {}, which is no hosted runner of the list",
            shown(job.get("runs-on"))
        ));
    }
    if let Some(defaults) = job.get("defaults")
        && *defaults != serde_json::json!({ "run": { "shell": "bash" } })
    {
        found.push(format!(
            "the job `{id}` gives `defaults` as {defaults}, where it gives `{DEFAULTS}` alone"
        ));
    }
    environment(
        &format!("the job `{id}`"),
        job.get("env"),
        &JOB_ENV_KEYS,
        found,
    );
    if job.get("permissions") != Some(&serde_json::json!({ "contents": "read" })) {
        found.push(format!(
            "the job `{id}` is granted {}, where it is granted `contents: read` alone",
            shown(job.get("permissions"))
        ));
    }
    let Some(steps) = job.get("steps").and_then(Value::as_array) else {
        found.push(format!(
            "the job `{id}` gives `steps` as {}, where it is a list",
            shown(job.get("steps"))
        ));
        return;
    };
    for step in steps {
        self::step(id, step, found);
    }
}

/// What one step of the job `id` admits: its keys, its action, its
/// condition, its `env`, and the tripwire over its script.
fn step(id: &str, step: &Value, found: &mut Vec<String>) {
    let Some(step) = step.as_object() else {
        found.push(format!("a step of `{id}` is not a map"));
        return;
    };
    for key in step.keys().filter(|key| !STEP_KEYS.contains(&key.as_str())) {
        found.push(format!("a step of `{id}` states `{key}`"));
    }
    match step.get("uses") {
        Some(action) => {
            let with = step.get("with");
            match action.as_str() {
                Some(known @ (CHECKOUT | UPLOAD | DOWNLOAD)) => {
                    if !fits(known, with) {
                        found.push(format!(
                            "a step of `{id}` gives its action {}, which is not the form of `with` that the list gives it",
                            shown(with)
                        ));
                    }
                }
                Some(_) | None => found.push(format!(
                    "a step of `{id}` uses {}, which is no action of the list",
                    shown(Some(action))
                )),
            }
        }
        None if step.contains_key("with") => {
            found.push(format!("a step of `{id}` gives `with` to no action"));
        }
        None => {}
    }
    if let Some(condition) = step.get("if")
        && !condition
            .as_str()
            .is_some_and(|condition| CONDITIONS.contains(&condition))
    {
        found.push(format!(
            "a step of `{id}` runs on the condition {}, which is none of the list",
            shown(Some(condition))
        ));
    }
    environment(
        &format!("a step of `{id}`"),
        step.get("env"),
        &ENV_KEYS,
        found,
    );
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

/// Returns whether `with` is the one form that the list gives `action`:
/// exactly `persist-credentials: false` for the checkout; `name` and `path`
/// as texts, `retention-days: 1` and `if-no-files-found: error` for keeping
/// an artefact; and `artifact-ids` and `path` as texts for fetching one.
fn fits(action: &str, with: Option<&Value>) -> bool {
    let Some(with) = with.and_then(Value::as_object) else {
        return false;
    };
    let mut keys: Vec<&str> = with.keys().map(String::as_str).collect();
    keys.sort_unstable();
    let text = |key: &str| with.get(key).is_some_and(Value::is_string);
    match action {
        CHECKOUT => {
            with.get("persist-credentials") == Some(&Value::Bool(false))
                && keys == ["persist-credentials"]
        }
        UPLOAD => {
            keys == ["if-no-files-found", "name", "path", "retention-days"]
                && text("name")
                && text("path")
                && with.get("retention-days") == Some(&Value::from(1))
                && with.get("if-no-files-found") == Some(&Value::from("error"))
        }
        DOWNLOAD => keys == ["artifact-ids", "path"] && text("artifact-ids") && text("path"),
        _ => false,
    }
}

/// What an `env` of `who` admits: a map whose keys are each of `keys`.
fn environment(who: &str, env: Option<&Value>, keys: &[&str], found: &mut Vec<String>) {
    match env {
        None => {}
        Some(Value::Object(variables)) => {
            for key in variables.keys().filter(|key| !keys.contains(&key.as_str())) {
                found.push(format!("{who} sets `{key}` in its `env`"));
            }
        }
        Some(other) => found.push(format!(
            "{who} gives `env` as {}, where it is a map",
            shown(Some(other))
        )),
    }
}

/// Every expression of the workflow is one of the list, byte for byte: in
/// its text, and in each text of its parsed document, where an escape of
/// YAML can spell `${{` otherwise.
fn expressions(text: &str, document: &Value, found: &mut Vec<String>) {
    let mut texts = vec![text.to_owned()];
    let mut values = Vec::new();
    flat("", document, &mut values);
    texts.extend(values.into_iter().map(|(_, value)| value));
    let mut seen = BTreeSet::new();
    for text in &texts {
        let mut rest = text.as_str();
        while let Some(start) = rest.find("${{") {
            let after = rest.get(start..).unwrap_or_default();
            let Some(end) = after.find("}}") else {
                seen.insert(after.to_owned());
                break;
            };
            seen.insert(after.get(..end + 2).unwrap_or_default().to_owned());
            rest = after.get(end + 2..).unwrap_or_default();
        }
    }
    for expression in seen
        .iter()
        .filter(|expression| !EXPRESSIONS.contains(&expression.as_str()))
    {
        found.push(format!(
            "the workflow holds the expression `{expression}`, which is none of the list"
        ));
    }
}
