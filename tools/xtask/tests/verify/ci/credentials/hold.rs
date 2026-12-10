// SPDX-License-Identifier: MIT OR Apache-2.0
//! What could reach a step of a workflow, held by that workflow's own
//! allow-lists ([`Lists`]): its trigger, its permissions, its runners, every
//! expression, every action with its `with`, and every key of the workflow,
//! of a job, of a step and of an `env` are each one of its lists, and
//! anything else is a finding, in any spelling. A list of refused spellings
//! over the scripts stays beside them as a tripwire for the plain ones
//! alone: a script can always be written another way, and the hold is that
//! no credential reaches it.
//!
//! A workflow may name one job that publishes ([`Publishing`]): that job
//! alone runs in its environment, on its one condition, with its own
//! grants, and may hold its own actions, expressions and variables beside
//! the workflow's. Everything else of it is held as any job is, and the
//! tripwire leaves its scripts alone, which the workflow's tables hold
//! whole.

use std::collections::BTreeSet;

use serde_json::{Map, Value};

use super::actions::fits;
use crate::ci::workflow::flat;

/// The one job of a workflow that may publish, and what it alone may hold.
pub(crate) struct Publishing {
    /// The job's id.
    pub(crate) job: &'static str,
    /// The environment that it runs in, byte for byte: the one whose
    /// approval it waits for.
    pub(crate) environment: &'static str,
    /// The one condition that it runs on, byte for byte.
    pub(crate) condition: &'static str,
    /// Its `concurrency`, as JSON, exactly: the group that keeps two runs
    /// from publishing at once.
    pub(crate) concurrency: &'static str,
    /// What it is granted, each scope with its access, and nothing more.
    pub(crate) permissions: &'static [(&'static str, &'static str)],
    /// The actions that its steps alone use, beside the workflow's.
    pub(crate) actions: &'static [&'static str],
    /// The expressions that it alone holds, beside the workflow's, its
    /// condition and its steps' conditions, byte for byte.
    pub(crate) expressions: &'static [&'static str],
    /// The conditions that its steps alone run on, beside the workflow's,
    /// byte for byte.
    pub(crate) conditions: &'static [&'static str],
    /// The variables that a step of it alone sets, beside the workflow's.
    pub(crate) env_keys: &'static [&'static str],
}

/// The allow-lists that one workflow is held to.
pub(crate) struct Lists {
    /// The one event that starts it.
    pub(crate) trigger: &'static str,
    /// The inputs that the event takes, as JSON, exactly; none where it
    /// takes no input.
    pub(crate) inputs: Option<&'static str>,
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
    /// The one job that may publish, where the workflow has one.
    pub(crate) publishing: Option<Publishing>,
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
    let inputs = lists
        .inputs
        .map(|inputs| serde_json::from_str::<Value>(inputs).unwrap_or_default());
    let given = |given: &Value| match &inputs {
        None => given.is_null() || given.as_object().is_some_and(Map::is_empty),
        Some(inputs) => *given == serde_json::json!({ "inputs": inputs }),
    };
    let alone = match on {
        Some(Value::String(event)) => event == lists.trigger && inputs.is_none(),
        Some(Value::Array(events)) => {
            events.as_slice() == [Value::from(lists.trigger)] && inputs.is_none()
        }
        Some(Value::Object(events)) => {
            events.len() == 1 && events.get(lists.trigger).is_some_and(given)
        }
        Some(Value::Null | Value::Bool(_) | Value::Number(_)) | None => false,
    };
    if !alone {
        let with = if inputs.is_some() {
            ", with the inputs of its list"
        } else {
            ""
        };
        found.push(format!(
            "the workflow starts on {}, and not by hand alone{with}",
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
    expressions(text, document, lists, &mut found);
    found
}

/// The keys that the job that publishes states beside a job's.
const PUBLISHING_KEYS: [&str; 3] = ["environment", "if", "concurrency"];

/// What one job, `id`, admits: its keys, its runner, its permissions and its
/// steps; and for the job that publishes, what [`publishing_head`] holds.
fn job(id: &str, job: &Value, lists: &Lists, found: &mut Vec<String>) {
    let Some(job) = job.as_object() else {
        found.push(format!("the job `{id}` is not a map"));
        return;
    };
    let publishing = lists
        .publishing
        .as_ref()
        .filter(|publishing| publishing.job == id);
    let admitted = |key: &str| {
        lists.job_keys.contains(&key) || (publishing.is_some() && PUBLISHING_KEYS.contains(&key))
    };
    for key in job.keys().filter(|key| !admitted(key.as_str())) {
        found.push(format!("the job `{id}` states `{key}`"));
    }
    if let Some(publishing) = publishing {
        publishing_head(id, job, publishing, found);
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
    let permissions = publishing.map_or(lists.permissions, |publishing| publishing.permissions);
    let granted: Map<String, Value> = permissions
        .iter()
        .map(|(scope, access)| ((*scope).to_owned(), Value::from(*access)))
        .collect();
    if job.get("permissions") != Some(&Value::Object(granted)) {
        let alone: Vec<String> = permissions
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
        self::step(id, step, lists, publishing, found);
    }
}

/// What the job that publishes, `id`, holds beside a job's: its one
/// environment, its one condition and its one concurrency, each byte for
/// byte.
fn publishing_head(
    id: &str,
    job: &Map<String, Value>,
    publishing: &Publishing,
    found: &mut Vec<String>,
) {
    if job.get("environment") != Some(&Value::from(publishing.environment)) {
        found.push(format!(
            "the job `{id}` runs in the environment {}, where it runs in `{}` alone",
            shown(job.get("environment")),
            publishing.environment
        ));
    }
    if job.get("if") != Some(&Value::from(publishing.condition)) {
        found.push(format!(
            "the job `{id}` runs on the condition {}, where it runs on `{}` alone",
            shown(job.get("if")),
            publishing.condition
        ));
    }
    let concurrency = serde_json::from_str::<Value>(publishing.concurrency).ok();
    if job.get("concurrency") != concurrency.as_ref() {
        found.push(format!(
            "the job `{id}` waits in the concurrency {}, where it waits in `{}` alone",
            shown(job.get("concurrency")),
            publishing.concurrency
        ));
    }
}

/// What one step of the job `id` admits: its keys, its action, its
/// condition, its `env`, and the tripwire over its script; in the job that
/// publishes, `publishing`, its own actions and variables too, and no
/// tripwire.
fn step(
    id: &str,
    step: &Value,
    lists: &Lists,
    publishing: Option<&Publishing>,
    found: &mut Vec<String>,
) {
    let own = |of: fn(&Publishing) -> &'static [&'static str]| publishing.map_or(&[][..], of);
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
                Some(known)
                    if lists.actions.contains(&known)
                        || own(|publishing| publishing.actions).contains(&known) =>
                {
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
        && !condition.as_str().is_some_and(|condition| {
            lists.conditions.contains(&condition)
                || own(|publishing| publishing.conditions).contains(&condition)
        })
    {
        found.push(format!(
            "a step of `{id}` runs on the condition {}, which is none of the list",
            shown(Some(condition))
        ));
    }
    let keys: Vec<&str> = lists
        .env_keys
        .iter()
        .chain(own(|publishing| publishing.env_keys))
        .copied()
        .collect();
    environment(&format!("a step of `{id}`"), step.get("env"), &keys, found);
    if publishing.is_some() {
        return;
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

/// Returns each expression that `text` holds, from its `${{` to its `}}`,
/// or to the text's end where none closes it.
fn spans(text: &str) -> Vec<String> {
    let mut spans = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("${{") {
        let after = rest.get(start..).unwrap_or_default();
        let Some(end) = after.find("}}") else {
            spans.push(after.to_owned());
            break;
        };
        spans.push(after.get(..end + 2).unwrap_or_default().to_owned());
        rest = after.get(end + 2..).unwrap_or_default();
    }
    spans
}

/// Every expression of the workflow is one of the lists', byte for byte:
/// in its text, and in each text of its parsed document, where an escape of
/// YAML can spell `${{` otherwise. An expression of the job that publishes
/// stands in that job alone: its text may hold it, and of its parsed
/// document, the values under that job.
fn expressions(text: &str, document: &Value, lists: &Lists, found: &mut Vec<String>) {
    let shared = lists.expressions;
    let own: Vec<&str> = lists.publishing.as_ref().map_or_default(|publishing| {
        publishing
            .expressions
            .iter()
            .chain(publishing.conditions)
            .copied()
            .chain([publishing.condition])
            .collect()
    });
    let under = lists
        .publishing
        .as_ref()
        .map(|publishing| (publishing.job, format!("jobs.{}.", publishing.job)));
    let mut sentences = BTreeSet::new();
    let mut judge = |expression: String, inside: bool| {
        if shared.contains(&expression.as_str()) || (inside && own.contains(&expression.as_str())) {
            return;
        }
        let sentence = match &under {
            Some((job, _)) if own.contains(&expression.as_str()) => format!(
                "the workflow holds the expression `{expression}` outside the job `{job}`, the one job that may hold it"
            ),
            Some(_) | None => format!(
                "the workflow holds the expression `{expression}`, which is none of the list"
            ),
        };
        sentences.insert(sentence);
    };
    for expression in spans(text) {
        judge(expression, true);
    }
    let mut values = Vec::new();
    flat("", document, &mut values);
    for (key, value) in values {
        let inside = under
            .as_ref()
            .is_some_and(|(_, prefix)| key.starts_with(prefix.as_str()));
        for expression in spans(&value) {
            judge(expression, inside);
        }
    }
    found.extend(sentences);
}
