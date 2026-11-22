// SPDX-License-Identifier: MIT OR Apache-2.0
//! What could reach a step of a workflow, held by that workflow's own
//! allow-lists ([`Lists`]): its trigger, its permissions, its runners, every
//! expression, every action with its `with`, and every key of the workflow,
//! of a job, of a step and of an `env` are each one of its lists, and
//! anything else is a finding, in any spelling. A list of refused spellings
//! over the scripts stays beside them as a tripwire for the plain ones
//! alone: a script can always be written another way, and the hold is that
//! no credential reaches it.

use std::collections::BTreeSet;

use serde_json::{Map, Value};

use super::actions::fits;
use crate::ci::workflow::flat;

/// The allow-lists that one workflow is held to.
pub(crate) struct Lists {
    /// The one event that starts it, given with no input.
    pub(crate) trigger: &'static str,
    /// The keys that the workflow states at its top.
    pub(crate) top_keys: &'static [&'static str],
    /// The keys that a job states.
    pub(crate) job_keys: &'static [&'static str],
    /// The keys that a step states.
    pub(crate) step_keys: &'static [&'static str],
    /// The labels of GitHub's hosted runners that a job runs on, byte for byte.
    pub(crate) runners: &'static [&'static str],
    /// The variables that the workflow's `env` or a step's sets.
    pub(crate) env_keys: &'static [&'static str],
    /// The variables that a job's `env` sets.
    pub(crate) job_env_keys: &'static [&'static str],
    /// What each job is granted, each scope with its access, and nothing more.
    pub(crate) permissions: &'static [(&'static str, &'static str)],
    /// The actions that a step uses, each by its full commit.
    pub(crate) actions: &'static [&'static str],
    /// Every expression that the workflow holds, byte for byte.
    pub(crate) expressions: &'static [&'static str],
    /// Every condition that a step runs on, byte for byte.
    pub(crate) conditions: &'static [&'static str],
}

/// The one value of a job's `defaults`: its scripts run under bash, and
/// under no other program.
const DEFAULTS: &str = r#"{"run":{"shell":"bash"}}"#;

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
/// and whose parsed document is `document`, that `lists` do not admit, and
/// for each plain spelling that the tripwire finds; nothing for a workflow
/// that no credential can reach.
pub(crate) fn reaching(text: &str, document: &Value, lists: &Lists) -> Vec<String> {
    let mut found = Vec::new();
    let Some(top) = document.as_object() else {
        return vec!["the workflow does not read as a map".to_owned()];
    };
    let on = top.get("on");
    let alone = match on {
        Some(Value::String(event)) => event == lists.trigger,
        Some(Value::Array(events)) => events.as_slice() == [Value::from(lists.trigger)],
        Some(Value::Object(events)) => {
            events.len() == 1
                && events.get(lists.trigger).is_some_and(|given| {
                    given.is_null() || given.as_object().is_some_and(Map::is_empty)
                })
        }
        Some(Value::Null | Value::Bool(_) | Value::Number(_)) | None => false,
    };
    if !alone {
        found.push(format!(
            "the workflow starts on {}, and not by hand alone",
            shown(on)
        ));
    }
    for key in top
        .keys()
        .filter(|key| !lists.top_keys.contains(&key.as_str()))
    {
        found.push(format!("the workflow states `{key}` at its top"));
    }
    if top.get("permissions") != Some(&Value::Object(Map::new())) {
        found.push(format!(
            "the workflow grants {} at its top, where it grants nothing",
            shown(top.get("permissions"))
        ));
    }
    environment("the workflow", top.get("env"), lists.env_keys, &mut found);
    match top.get("jobs") {
        Some(Value::Object(jobs)) => {
            for (id, job) in jobs {
                self::job(id, job, lists, &mut found);
            }
        }
        Some(_) | None => found.push("the workflow's `jobs` is not a map".to_owned()),
    }
    expressions(text, document, lists.expressions, &mut found);
    found
}

/// What one job, `id`, admits: its keys, its runner, its permissions and its
/// steps.
fn job(id: &str, job: &Value, lists: &Lists, found: &mut Vec<String>) {
    let Some(job) = job.as_object() else {
        found.push(format!("the job `{id}` is not a map"));
        return;
    };
    for key in job
        .keys()
        .filter(|key| !lists.job_keys.contains(&key.as_str()))
    {
        found.push(format!("the job `{id}` states `{key}`"));
    }
    if !job
        .get("runs-on")
        .and_then(Value::as_str)
        .is_some_and(|label| lists.runners.contains(&label))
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
        lists.job_env_keys,
        found,
    );
    let granted: Map<String, Value> = lists
        .permissions
        .iter()
        .map(|(scope, access)| ((*scope).to_owned(), Value::from(*access)))
        .collect();
    if job.get("permissions") != Some(&Value::Object(granted)) {
        let alone: Vec<String> = lists
            .permissions
            .iter()
            .map(|(scope, access)| format!("`{scope}: {access}`"))
            .collect();
        found.push(format!(
            "the job `{id}` is granted {}, where it is granted {} alone",
            shown(job.get("permissions")),
            alone.join(" and ")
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
        self::step(id, step, lists, found);
    }
}

/// What one step of the job `id` admits: its keys, its action, its
/// condition, its `env`, and the tripwire over its script.
fn step(id: &str, step: &Value, lists: &Lists, found: &mut Vec<String>) {
    let Some(step) = step.as_object() else {
        found.push(format!("a step of `{id}` is not a map"));
        return;
    };
    for key in step
        .keys()
        .filter(|key| !lists.step_keys.contains(&key.as_str()))
    {
        found.push(format!("a step of `{id}` states `{key}`"));
    }
    match step.get("uses") {
        Some(action) => {
            let with = step.get("with");
            match action.as_str() {
                Some(known) if lists.actions.contains(&known) => {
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
            .is_some_and(|condition| lists.conditions.contains(&condition))
    {
        found.push(format!(
            "a step of `{id}` runs on the condition {}, which is none of the list",
            shown(Some(condition))
        ));
    }
    environment(
        &format!("a step of `{id}`"),
        step.get("env"),
        lists.env_keys,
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

/// Every expression of the workflow is one of `listed`, byte for byte: in
/// its text, and in each text of its parsed document, where an escape of
/// YAML can spell `${{` otherwise.
fn expressions(text: &str, document: &Value, listed: &[&str], found: &mut Vec<String>) {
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
        .filter(|expression| !listed.contains(&expression.as_str()))
    {
        found.push(format!(
            "the workflow holds the expression `{expression}`, which is none of the list"
        ));
    }
}
