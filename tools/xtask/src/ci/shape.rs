// SPDX-License-Identifier: MIT OR Apache-2.0
//! The structure that the workflow keeps so that the answer of `ci-ok` can
//! be relied on, judged on the workflow's parsed document: a reader of lines
//! misses a quoted key and a step switched off with `if: false`. The caller
//! parses the YAML; this crate links no YAML parser, and its tests bring one.
//!
//! | What the workflow keeps | Why |
//! |---|---|
//! | the workflow states `permissions: {}` at its top; each job states its own, which grant `contents: read`, and `actions: read` only where the job fetches an artefact | a job holds the least it uses |
//! | each job states `timeout-minutes` | a job that hangs ends |
//! | no `pull_request_target`; no `paths` or `paths-ignore` under any event; no `branches` or `branches-ignore` under `pull_request` | no job runs a stranger's code with a secret, and `ci-ok` reports on every pull request |
//! | no `continue-on-error`, at any level | a failure is never read as a pass |
//! | every `uses` names an action by a full commit, and a checkout states `persist-credentials: false` | an action cannot change under the workflow, and no later step finds the token |
//! | no job states a `name` | the verdict finds each job of the run by its id |
//! | `ci-ok` runs `if: always()` and needs every other job; each job that a plan can owe is a job of the workflow, and each other job is one that a plan can owe | `ci-ok` answers whatever happened, for every job a plan can owe |
//! | a job other than `ci-ok` runs on no condition, or on the one that the plan names it; a step runs on no condition, on `always()`, or, where it saves the cache, on [`SAVED`] | a job or a step that is switched off is never read as one that passed |
//! | every script opens with `set -euo pipefail` and holds no `${{ … }}` | a failing command stops a script, and a value reaches it only through `env` |
//! | the cache is restored and saved by its two actions, never by the one that does both; its key is [`KEY`], with no other key to fall back on; it is saved only on [`SAVED`] | `main` alone writes the cache, and no run reads one made for another lock file or toolchain |
//! | an artefact is kept for one day, and fetched by `artifact-ids` alone; the first script after the fetch checks it with `sha256sum --check` | nothing that a job wrote into the run's artefacts can stand in for the tool that judges |
//!
//! A limit: a structure cannot read what a script does. `cargo xtask verify
//! || true` in a step keeps all of the above and never fails; the reading of
//! each change to the workflow is what stands against it.

use serde_json::{Map, Value};

use crate::finding::Finding;

use super::REQUIRED;
use super::plan::Job;

/// The id of every finding of the structure.
pub const LINT: &str = "ci";

/// The one condition on which a run keeps its build for later runs: a push
/// to `main` that restored no cache of its key.
pub const SAVED: &str = "${{ github.event_name == 'push' && github.ref == 'refs/heads/main' && steps.cache.outputs.cache-hit != 'true' }}";

/// The key of the cache: the runner's system, the toolchain file and the
/// lock file.
pub const KEY: &str =
    "build-${{ runner.os }}-${{ hashFiles('rust-toolchain.toml', 'Cargo.lock') }}";

/// The condition that runs a job or a step whatever happened before it.
pub const ALWAYS: &str = "${{ always() }}";

/// The first line of every script.
pub const STRICT: &str = "set -euo pipefail";

/// The keys that filter an event, which would keep `ci-ok` from reporting.
const FILTERS: [&str; 4] = ["branches", "branches-ignore", "paths", "paths-ignore"];

/// The findings of the workflow, each at the line its words are on.
struct Found<'f> {
    path: &'f str,
    text: &'f str,
    findings: Vec<Finding>,
}

impl Found<'_> {
    /// A finding at the first line that holds `near`, else at line 1.
    fn at(&mut self, near: &str, what: &str, fix: &str) {
        let line = self
            .text
            .lines()
            .position(|line| !near.is_empty() && line.contains(near))
            .and_then(|index| u32::try_from(index + 1).ok())
            .unwrap_or(1);
        self.findings
            .push(Finding::new(LINT, self.path, line, what, fix));
    }
}

/// Returns the condition on which a job runs when the plan names it.
#[must_use]
pub fn planned(job: &str) -> String {
    format!("${{{{ contains(format(' {{0}} ', needs.plan.outputs.due), ' {job} ') }}}}")
}

/// Returns a finding for each part of the structure that the workflow at
/// `path` does not keep, given
/// its `text`, for the lines, its parsed `document`, and `owed`, the jobs
/// that a plan can owe.
#[must_use]
pub fn findings(path: &str, text: &str, document: &Value, owed: &[Job]) -> Vec<Finding> {
    let mut found = Found {
        path,
        text,
        findings: Vec::new(),
    };
    everywhere(&mut found, document);
    top(&mut found, document);
    match document.get("jobs").and_then(Value::as_object) {
        Some(jobs) => {
            listed(&mut found, jobs, owed);
            for (id, job) in jobs {
                self::job(&mut found, id, job);
            }
        }
        None => found.at("jobs:", "The workflow holds no jobs", "Give it `jobs:`."),
    }
    found.findings.sort();
    found.findings
}

/// What holds at any depth: no `continue-on-error`.
fn everywhere(found: &mut Found<'_>, value: &Value) {
    match value {
        Value::Object(map) => {
            for (key, inner) in map {
                if key == "continue-on-error" {
                    found.at(
                        "continue-on-error",
                        "`continue-on-error` lets a failed step or job read as passed",
                        "Remove it; a job that may fail is not one the run is due.",
                    );
                }
                everywhere(found, inner);
            }
        }
        Value::Array(items) => items.iter().for_each(|item| everywhere(found, item)),
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
}

/// What the workflow keeps as a whole: its permissions and its triggers.
fn top(found: &mut Found<'_>, document: &Value) {
    if document.get("permissions") != Some(&Value::Object(Map::new())) {
        found.at(
            "permissions:",
            "The workflow does not state `permissions: {}` at its top",
            "State `permissions: {}` at the top, and grant each job what it uses in its own `permissions`.",
        );
    }
    let named: Vec<(String, Value)> = match document.get("on").cloned().unwrap_or(Value::Null) {
        Value::String(event) => vec![(event, Value::Null)],
        Value::Array(list) => list
            .into_iter()
            .filter_map(|event| event.as_str().map(|event| (event.to_owned(), Value::Null)))
            .collect(),
        Value::Object(map) => map.into_iter().collect(),
        Value::Null | Value::Bool(_) | Value::Number(_) => Vec::new(),
    };
    if named.is_empty() {
        found.at(
            "on:",
            "The workflow states no event under `on`",
            "State `pull_request` and `push` under `on`.",
        );
    }
    for (event, filters) in named {
        if event == "pull_request_target" {
            found.at(
                "pull_request_target",
                "The workflow runs on `pull_request_target`, which gives a stranger's change the repository's secrets",
                "Run on `pull_request`.",
            );
        }
        for key in FILTERS {
            let held = event == "pull_request" || key.starts_with("paths");
            if held && filters.get(key).is_some() {
                found.at(
                    &format!("{key}:"),
                    &format!("`{event}` is filtered by `{key}`, so on some changes the workflow does not run and `{REQUIRED}` never reports"),
                    "Remove the filter; `cargo xtask plan` decides inside the run what a change is due.",
                );
            }
        }
    }
}

/// What the jobs keep as a list: `ci-ok` is there and needs every other
/// job, and the jobs are those that a plan can owe.
fn listed(found: &mut Found<'_>, jobs: &Map<String, Value>, owed: &[Job]) {
    for job in owed.iter().filter(|job| !jobs.contains_key(job.name)) {
        found.at(
            "jobs:",
            &format!("A plan can owe the job `{}`, and the workflow holds no such job", job.name),
            &format!("Give the workflow the job `{}`, or take it out of the plan's jobs in `tools/xtask/src/ci/plan.rs`.", job.name),
        );
    }
    for id in jobs.keys().filter(|id| *id != REQUIRED) {
        if owed.iter().all(|job| job.name != id) {
            found.at(
                &format!("  {id}:"),
                &format!("The job `{id}` is none that a plan can owe, so no run is due it"),
                &format!("Add `{id}` to the plan's jobs in `tools/xtask/src/ci/plan.rs`, with when a run is due it."),
            );
        }
    }
    let near = format!("  {REQUIRED}:");
    let Some(required) = jobs.get(REQUIRED) else {
        found.at(
            "jobs:",
            &format!(
                "The workflow holds no job `{REQUIRED}`, the one that a required status asks for"
            ),
            &format!("Give it the job `{REQUIRED}`, which judges the run."),
        );
        return;
    };
    let needs: Vec<&str> = match required.get("needs") {
        Some(Value::String(one)) => vec![one.as_str()],
        Some(Value::Array(many)) => many.iter().filter_map(Value::as_str).collect(),
        Some(_) | None => Vec::new(),
    };
    for other in jobs.keys().filter(|other| *other != REQUIRED) {
        if !needs.contains(&other.as_str()) {
            found.at(
                &near,
                &format!("The job `{REQUIRED}` does not need `{other}`, so it can answer before `{other}` ends"),
                &format!("Add `{other}` to its `needs`."),
            );
        }
    }
}

/// What one job keeps: its name, its time limit, its permissions, its
/// condition and its steps.
fn job(found: &mut Found<'_>, id: &str, job: &Value) {
    let near = format!("  {id}:");
    if job.get("name").is_some() {
        found.at(
            &near,
            &format!("The job `{id}` states a `name`, which GitHub lists in place of its id"),
            "Remove the `name`; the verdict finds a job by its id.",
        );
    }
    if job.get("timeout-minutes").is_none() {
        found.at(
            &near,
            &format!("The job `{id}` states no `timeout-minutes`"),
            "Give it `timeout-minutes`, with a comment on what the number covers.",
        );
    }
    let steps: &[Value] = job
        .get("steps")
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice);
    let fetches = steps.iter().any(|step| uses(step, DOWNLOAD));
    match job.get("permissions").and_then(Value::as_object) {
        None => found.at(
            &near,
            &format!("The job `{id}` states no `permissions`"),
            "Give it `permissions`, the least it uses: `contents: read` to read the tree.",
        ),
        Some(granted) => {
            for (scope, level) in granted {
                let read = level.as_str() == Some("read");
                if !(read && (scope == "contents" || (scope == "actions" && fetches))) {
                    found.at(
                        &near,
                        &format!("The job `{id}` is granted `{scope}: {}`, which is more than it uses", level.as_str().unwrap_or("a value that is no word")),
                        "Grant `contents: read`, and `actions: read` only to a job that fetches an artefact.",
                    );
                }
            }
        }
    }
    let condition = job.get("if").map(shown);
    let expected = if id == REQUIRED {
        Some(ALWAYS.to_owned())
    } else {
        condition.as_ref().map(|_| planned(id))
    };
    if condition != expected {
        found.at(
            &near,
            &format!("The job `{id}` runs on the condition `{}`", condition.unwrap_or_else(|| "none".to_owned())),
            &format!("Let `{REQUIRED}` run `if: {ALWAYS}`, and any other job on no condition or `if: {}`.", planned(id)),
        );
    }
    for (index, step) in steps.iter().enumerate() {
        self::step(found, id, step);
        if uses(step, DOWNLOAD) {
            fetched(found, id, step, steps.get(index + 1..).unwrap_or(&[]));
        }
    }
}

/// The action that fetches an artefact of the run.
const DOWNLOAD: &str = "actions/download-artifact@";

/// The action that keeps an artefact of the run.
const UPLOAD: &str = "actions/upload-artifact@";

/// The action that saves the cache.
const SAVE: &str = "actions/cache/save@";

/// The action that restores the cache.
const RESTORE: &str = "actions/cache/restore@";

/// Returns whether a step uses the action that `prefix` names.
fn uses(step: &Value, prefix: &str) -> bool {
    step.get("uses")
        .and_then(Value::as_str)
        .is_some_and(|uses| uses.starts_with(prefix))
}

/// Returns a value as the workflow's reader takes it: a word as it is, and
/// anything else, `false` among them, as its JSON.
fn shown(value: &Value) -> String {
    value
        .as_str()
        .map_or_else(|| value.to_string(), str::to_owned)
}

/// What one step keeps: its action, its condition and its script.
fn step(found: &mut Found<'_>, id: &str, step: &Value) {
    let action = step.get("uses").and_then(Value::as_str).unwrap_or_default();
    if step.get("uses").is_some() {
        if !pinned(action) {
            found.at(
                action,
                &format!("`{action}` is not pinned by a full commit"),
                "Pin it by its 40-character commit, with its version in a comment: `owner/action@<commit> # vX.Y.Z`.",
            );
        }
        let kept = step.pointer("/with/persist-credentials").map(shown);
        if action.starts_with("actions/checkout@") && kept.as_deref() != Some("false") {
            found.at(
                action,
                "The checkout keeps its credentials on disk",
                "Add `persist-credentials: false` under its `with:`.",
            );
        }
        cached(found, id, step, action);
        if action.starts_with(UPLOAD)
            && step.pointer("/with/retention-days") != Some(&Value::from(1))
        {
            found.at(
                action,
                &format!("The job `{id}` keeps an artefact for longer than one day"),
                "State `retention-days: 1` under its `with:`.",
            );
        }
    }
    let condition = step.get("if").map(shown);
    let saves = action.starts_with(SAVE);
    let allowed = match condition.as_deref() {
        None => !saves,
        Some(condition) if saves => condition == SAVED,
        Some(condition) => condition == ALWAYS,
    };
    if !allowed {
        let condition = condition.unwrap_or_else(|| "none".to_owned());
        found.at(
            &format!("if: {condition}"),
            &format!("A step of `{id}` runs on the condition `{condition}`"),
            &format!("Let a step run on no condition or `if: {ALWAYS}`; the step that saves the cache runs `if: {SAVED}`, and on nothing else."),
        );
    }
    if let Some(script) = step.get("run").and_then(Value::as_str) {
        let first = script.lines().next().unwrap_or_default();
        if first != STRICT {
            found.at(
                first.trim(),
                &format!("A script of `{id}` does not open with `{STRICT}`"),
                &format!("Make `{STRICT}` the script's first line."),
            );
        }
        if let Some(line) = script.lines().find(|line| line.contains("${{")) {
            found.at(
                line.trim(),
                "An expression is written inside a `run` script",
                "Pass the value through the step's `env:`, and read it in the script as `\"$NAME\"`.",
            );
        }
    }
}

/// What a step that restores or saves the cache keeps.
fn cached(found: &mut Found<'_>, id: &str, step: &Value, action: &str) {
    if action.starts_with("actions/cache@") {
        found.at(
            action,
            &format!("The job `{id}` uses the action that restores the cache and saves it at the job's end, on any run"),
            "Restore with `actions/cache/restore`, and save with `actions/cache/save` on a push to `main` alone.",
        );
    }
    if !(action.starts_with(RESTORE) || action.starts_with(SAVE)) {
        return;
    }
    if step.pointer("/with/key").and_then(Value::as_str) != Some(KEY) {
        found.at(
            action,
            &format!("A cache of `{id}` is not keyed by the runner's system, the toolchain file and the lock file"),
            &format!("Give it `key: {KEY}`."),
        );
    }
    if step.pointer("/with/restore-keys").is_some() {
        found.at(
            "restore-keys",
            &format!("A cache of `{id}` falls back on another key, so a run can read a build made for another lock file"),
            "Remove `restore-keys`.",
        );
    }
}

/// What a step that fetches an artefact keeps, given the steps after it:
/// by id alone, and checked before anything runs it.
fn fetched(found: &mut Found<'_>, id: &str, download: &Value, after: &[Value]) {
    let with = |key: &str| download.pointer(&format!("/with/{key}"));
    if with("artifact-ids").is_none() || with("name").is_some() || with("pattern").is_some() {
        found.at(
            DOWNLOAD,
            &format!("The job `{id}` fetches an artefact by name, which a job of the run could have written"),
            "Fetch by `artifact-ids` alone, the id that the job that made the artefact gives as an output.",
        );
    }
    let next = after
        .iter()
        .find_map(|step| step.get("run").and_then(Value::as_str));
    if !next.is_some_and(|script| script.contains("sha256sum --check")) {
        found.at(
            DOWNLOAD,
            &format!("The job `{id}` does not check what it fetched in the first script after the fetch"),
            "Check the fetched file with `sha256sum --check` against the SHA-256 that the job that made it gives as an output, before anything runs it.",
        );
    }
}

/// Returns whether a `uses:` value names an action by a full commit.
fn pinned(value: &str) -> bool {
    value.rsplit_once('@').is_some_and(|(action, commit)| {
        !action.is_empty()
            && commit.len() == 40
            && commit
                .chars()
                .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
    })
}

#[cfg(test)]
mod tests {
    use super::{pinned, planned};

    /// An action is pinned by a full commit in small letters, and by nothing
    /// shorter.
    ///
    /// Scenario: an action named by a commit of 40 digits that holds the
    /// first and the last of each range; then by a tag, by 39 digits, by 41,
    /// by a commit with a capital, by one with the character after `f`, by a
    /// folder of the repository, and by a commit with no action before it.
    ///
    /// Expected behavior:
    /// - the first alone is pinned.
    #[test]
    fn an_action_is_pinned_by_a_full_commit_in_small_letters() {
        let commit = "09af09af09af09af09af09af09af09af09af09af";

        assert!(pinned(&format!("actions/checkout@{commit}")));
        for value in [
            "actions/checkout@v7".to_owned(),
            format!(
                "actions/checkout@{}",
                commit.chars().skip(1).collect::<String>()
            ),
            format!("actions/checkout@{commit}0"),
            format!("actions/checkout@{}", commit.replace('a', "A")),
            format!("actions/checkout@{}", commit.replace('f', "g")),
            "./.github/actions/install".to_owned(),
            format!("@{commit}"),
        ] {
            assert!(!pinned(&value), "{value}");
        }
    }

    /// The condition that the plan names a job is spelled for that job.
    ///
    /// Scenario: the condition of the job `verify`.
    ///
    /// Expected behavior:
    /// - it asks whether the plan's jobs, each between spaces, hold
    ///   ` verify `.
    #[test]
    fn the_condition_that_the_plan_names_a_job_is_spelled_for_that_job() {
        assert_eq!(
            planned("verify"),
            "${{ contains(format(' {0} ', needs.plan.outputs.due), ' verify ') }}"
        );
    }
}
