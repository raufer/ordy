// SPDX-License-Identifier: MIT OR Apache-2.0
//! The far side: one run of `perch scan` over a view, within a time limit,
//! and what it answered.
//!
//! perch is started from its install ([`super::install`]), which fetches
//! nothing. The scan is started through Node, which ends it past
//! [`LIMIT_MS`], since perch sets no limit of its own on a request to the
//! endpoint that `PERCH_BASE_URL` names; the launcher ends a group of
//! processes, so the limit holds on POSIX systems alone. It is asked with
//! `--min 0`, so that perch gives every unit's probability and the floor is
//! applied here, and with `--filter type=lint`, so that it asks the rules of
//! the view and no question of its own.
//!
//! What is no answer ([`Asked::Unanswered`]): the scan ran past the limit;
//! perch could not connect (`fetch failed`); the endpoint answered `429` or
//! a `5xx` four times. Anything else that is not a whole report is a failed
//! tool: a refused key, a request the endpoint rejects, a report this reader
//! cannot read.

use std::path::Path;

use serde_json::Value;

use crate::finding::ToolFailure;
use crate::semantic::install::Installed;
use crate::system::{Invocation, Output, RunError, System};

/// The tool's name, as its pin spells it.
pub const TOOL: &str = "perch";

/// The package, as the npm registry and its lock name it.
pub const PACKAGE: &str = "@lakeday/perch";

/// The longest that one scan may run, in milliseconds.
pub const LIMIT_MS: u32 = 150_000;

/// The exit of the launcher when it ended the scan at the limit.
pub const TIMED_OUT: i32 = 124;

/// The program that Node runs: it starts the command after the limit, ends
/// the command and everything it started once the limit is past, and exits
/// as the command did, or with [`TIMED_OUT`].
const BOUNDED: &str = "const{spawn}=require('node:child_process');const[ms,cmd,...args]=process.argv.slice(1);const child=spawn(cmd,args,{stdio:'inherit',detached:true});const timer=setTimeout(()=>{try{process.kill(-child.pid,'SIGKILL')}catch{}process.exit(124)},Number(ms));child.on('exit',code=>{clearTimeout(timer);process.exit(code??1)});child.on('error',()=>process.exit(127));";

/// What to do when Node cannot start.
const INSTALL: &str = "Put `node` on `PATH`, at the version that `cargo xtask doctor` holds it to.";

/// Holds one unit's answer under one rule.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Answer {
    /// The unit's name in its file; the file's path for a file.
    pub unit: String,
    /// The unit's line, counted from 1.
    pub line: u32,
    /// How sure the model is that the unit breaks the rule, in hundredths
    /// of a percent.
    pub sure: u32,
}

/// Holds what one scan answered for one rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ruled {
    /// The rule's id.
    pub rule: String,
    /// How many units perch read under the rule.
    pub read: u32,
    /// The answer of each unit whose probability is above zero.
    pub answers: Vec<Answer>,
}

/// Holds what one scan answered, and what it cost.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scan {
    /// What each rule of the view was answered, in the report's order.
    pub rules: Vec<Ruled>,
    /// The requests that perch sent.
    pub requests: u64,
    /// What the endpoint charged for them, in dollars.
    pub cost: f64,
}

/// Names how one scan ended.
#[derive(Clone, Debug, PartialEq)]
pub enum Asked {
    /// perch answered every unit.
    Answered(Scan),
    /// The far side did not answer; the text says how, as a sentence.
    Unanswered(String),
    /// perch could not do its work.
    Failed(ToolFailure),
}

/// Returns the command that scans the repository at `view` with the perch
/// that is `installed`, for the one file at `path`.
#[must_use]
pub fn asks(view: &Path, installed: &Installed, path: &str) -> Invocation {
    let scan = Invocation::new(
        "node",
        &[
            "-e",
            BOUNDED,
            &LIMIT_MS.to_string(),
            &installed.program().to_string_lossy(),
            "scan",
            path,
            "--filter",
            "type=lint",
            "--min",
            "0",
            "--all",
            "--json",
        ],
        view,
    );
    installed.sealed(scan)
}

/// Scans the repository at `view` and reads the answers for the file at
/// `path`.
#[must_use]
pub fn scan(system: &dyn System, view: &Path, installed: &Installed, path: &str) -> Asked {
    let invocation = crate::semantic::view::confined(asks(view, installed, path), view);
    match system.run(&invocation) {
        Err(RunError::NotFound) => Asked::Failed(ToolFailure::new(
            TOOL,
            "The program `node` was not found on `PATH`.",
            INSTALL,
        )),
        Err(RunError::Refused(why)) => Asked::Failed(ToolFailure::new(
            TOOL,
            &format!("The program `node` could not start: {why}"),
            INSTALL,
        )),
        Ok(output) => judged(&output, path),
    }
}

/// What a scan that ran gave: its report, or how it failed.
fn judged(output: &Output, path: &str) -> Asked {
    if output.code == Some(TIMED_OUT) {
        return Asked::Unanswered(format!(
            "The scan of `{path}` was ended after {} s without an answer.",
            LIMIT_MS / 1000
        ));
    }
    let said = output.last_words();
    if !output.succeeded() {
        if outage(&said) {
            return Asked::Unanswered(format!("perch said of `{path}`: {said}"));
        }
        return Asked::Failed(failure(&format!(
            "The scan of `{path}` ended with exit {}. It printed: {said}",
            output
                .code
                .map_or_else(|| "by a signal".to_owned(), |code| code.to_string())
        )));
    }
    match read(&output.stdout, path) {
        Ok(scan) => Asked::Answered(scan),
        Err(Unread::Unanswered(errors)) if errors.iter().all(|error| outage(error)) => {
            Asked::Unanswered(format!(
                "perch left {} unit(s) of `{path}` unread: {}",
                errors.len(),
                errors.last().map_or("", String::as_str)
            ))
        }
        Err(Unread::Unanswered(errors)) => Asked::Failed(failure(&format!(
            "perch left {} unit(s) of `{path}` unread: {}",
            errors.len(),
            errors.last().map_or("", String::as_str)
        ))),
        Err(Unread::Unreadable(why)) => Asked::Failed(failure(&format!(
            "The report of the scan of `{path}` cannot be read: {why}"
        ))),
    }
}

/// The failure of perch that `message` states.
fn failure(message: &str) -> ToolFailure {
    ToolFailure::new(
        TOOL,
        message,
        "Run `cargo xtask doctor`, and see that `PERCH_BASE_URL` names the endpoint and `PERCH_API_KEY` holds its key; then run the command again.",
    )
}

/// Returns whether perch's own words say that the far side did not answer:
/// no connection, or a `429` or a `5xx` after its four attempts.
#[must_use]
pub fn outage(said: &str) -> bool {
    if said.contains("fetch failed") {
        return true;
    }
    said.split("request failed with HTTP ").skip(1).any(|rest| {
        let status: String = rest.chars().take_while(char::is_ascii_digit).collect();
        let after = rest.get(status.len()..).unwrap_or_default();
        (status == "429" || (status.len() == 3 && status.starts_with('5')))
            && after.starts_with(" after four attempts")
    })
}

/// Names why a report gives no scan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unread {
    /// perch left units unread; each text is its error for one.
    Unanswered(Vec<String>),
    /// The report is not one this reader reads; the text says what is wrong.
    Unreadable(String),
}

/// Reads the report that `perch scan --json` printed, keeping the answers
/// for the file at `path`.
///
/// # Errors
///
/// Returns [`Unread`] when the report is not a whole one.
pub fn read(stdout: &str, path: &str) -> Result<Scan, Unread> {
    let unreadable = |why: &str| Unread::Unreadable(why.to_owned());
    let report: Value =
        serde_json::from_str(stdout).map_err(|error| unreadable(&format!("no JSON: {error}")))?;
    let run = report.get("run").ok_or_else(|| unreadable("no `run`"))?;
    let unread: Vec<String> = listed(run, "failed")?
        .iter()
        .chain(listed(run, "incomplete")?)
        .map(|entry| {
            let error = entry.get("error").and_then(Value::as_str);
            error.unwrap_or("no error given").to_owned()
        })
        .collect();
    if !unread.is_empty() {
        return Err(Unread::Unanswered(unread));
    }
    if run.get("status").and_then(Value::as_str) != Some("complete") {
        return Err(unreadable("`run.status` is not `complete`"));
    }
    let mut rules: Vec<Ruled> = Vec::new();
    for entry in listed(run, "coverage")? {
        let (Some(rule), Some(read)) = (
            entry.get("name").and_then(Value::as_str),
            entry.get("units").and_then(Value::as_u64),
        ) else {
            return Err(unreadable(
                "an entry of `run.coverage` has no `name` or no `units`",
            ));
        };
        if entry.get("from").and_then(Value::as_str) != Some("builtin") {
            rules.push(Ruled {
                rule: rule.to_owned(),
                read: u32::try_from(read).unwrap_or(u32::MAX),
                answers: Vec::new(),
            });
        }
    }
    for entry in listed(run, "broken")? {
        let (rule, at, answer) = answered(entry).ok_or_else(|| {
            unreadable("an entry of `run.broken` has no `rule`, `path`, `name`, `line` or `broken`")
        })?;
        let Some(held) = rules.iter_mut().find(|held| held.rule == rule) else {
            return Err(unreadable(&format!(
                "`run.broken` names `{rule}`, which `run.coverage` does not"
            )));
        };
        if at == path {
            held.answers.push(answer);
        }
    }
    for held in &mut rules {
        held.answers.sort();
    }
    let (requests, cost) = usage(&report);
    Ok(Scan {
        rules,
        requests,
        cost,
    })
}

/// The list at `key` of a report's `run`.
fn listed<'r>(run: &'r Value, key: &str) -> Result<&'r Vec<Value>, Unread> {
    run.get(key)
        .and_then(Value::as_array)
        .ok_or_else(|| Unread::Unreadable(format!("no list `run.{key}`")))
}

/// The rule, the file and the answer that one entry of `run.broken` states.
fn answered(entry: &Value) -> Option<(&str, &str, Answer)> {
    let text = |key: &str| entry.get(key).and_then(Value::as_str);
    let line = entry.get("line").and_then(Value::as_u64)?;
    let sure = entry.get("broken").and_then(Value::as_f64)?;
    let answer = Answer {
        unit: text("name")?.to_owned(),
        line: u32::try_from(line).unwrap_or(u32::MAX),
        sure: hundredths(sure)?,
    };
    Some((text("rule")?, text("path")?, answer))
}

/// The requests and the cost that a report states, over every model.
fn usage(report: &Value) -> (u64, f64) {
    let models = report.get("usage").and_then(Value::as_object);
    let number = |model: &Value, key: &str| model.get(key).cloned().unwrap_or(Value::Null);
    models
        .into_iter()
        .flatten()
        .fold((0, 0.0), |(sent, cost), (_, model)| {
            (
                sent + number(model, "requests").as_u64().unwrap_or(0),
                cost + number(model, "cost").as_f64().unwrap_or(0.0),
            )
        })
}

/// A probability from 0 to 1 as hundredths of a percent; none outside it.
fn hundredths(probability: f64) -> Option<u32> {
    if !(0.0..=1.0).contains(&probability) {
        return None;
    }
    format!("{:.0}", probability * 10_000.0).parse().ok()
}

/// Returns hundredths of a percent as a whole percentage, rounded.
#[must_use]
pub const fn percent(sure: u32) -> u32 {
    (sure + 50) / 100
}

#[cfg(test)]
mod tests;
