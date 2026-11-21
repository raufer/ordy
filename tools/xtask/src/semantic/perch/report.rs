// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads the report that `perch scan --json` prints for a view of one file.
//!
//! The reader trusts nothing that it can hold the report to: every row is
//! of the file that was scanned, a probability lies from 0 to 1, each rule
//! lists as many rows as the report's own count of them says, and the run
//! says of itself that it is complete. A report that states units left
//! unread gives no scan; what it had answered is kept beside the errors,
//! since a run never fails open once a unit fired.

use serde_json::Value;

use crate::semantic::perch::{Answer, Ruled, Scan};

/// Names why a report gives no scan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unread {
    /// perch left units unread.
    Unanswered {
        /// Its error for each of them.
        errors: Vec<String>,
        /// What it answered beside them, for each rule.
        partial: Vec<Ruled>,
    },
    /// The report is not one this reader reads; the text says what is wrong.
    Unreadable(String),
}

/// A report that cannot be read, for the reason `why`.
fn unreadable(why: &str) -> Unread {
    Unread::Unreadable(why.to_owned())
}

/// Reads the report in `stdout`, of a scan of the file at `path`.
///
/// # Errors
///
/// Returns [`Unread`] when the report is not a whole one.
pub fn read(stdout: &str, path: &str) -> Result<Scan, Unread> {
    let report: Value =
        serde_json::from_str(stdout).map_err(|error| unreadable(&format!("no JSON: {error}")))?;
    let run = report.get("run").ok_or_else(|| unreadable("no `run`"))?;
    let mut counted = Vec::new();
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
            counted.push(entry.get("broken").and_then(Value::as_u64));
            rules.push(Ruled {
                rule: rule.to_owned(),
                read: u32::try_from(read).unwrap_or(u32::MAX),
                answers: Vec::new(),
            });
        }
    }
    for entry in listed(run, "broken")? {
        let (rule, at, answer) = answered(entry).ok_or_else(|| {
            unreadable("an entry of `run.broken` has no `rule`, `path`, `name`, `line` or a `broken` from 0 to 1")
        })?;
        if at != path {
            return Err(unreadable(&format!(
                "`run.broken` holds a row of `{at}`, and the scan was of `{path}`"
            )));
        }
        let Some(held) = rules.iter_mut().find(|held| held.rule == rule) else {
            return Err(unreadable(&format!(
                "`run.broken` names `{rule}`, which `run.coverage` does not"
            )));
        };
        held.answers.push(answer);
    }
    for held in &mut rules {
        held.answers.sort();
    }
    let errors: Vec<String> = listed(run, "failed")?
        .iter()
        .chain(listed(run, "incomplete")?)
        .map(|entry| {
            let error = entry.get("error").and_then(Value::as_str);
            error.unwrap_or("no error given").to_owned()
        })
        .collect();
    if !errors.is_empty() {
        return Err(Unread::Unanswered {
            errors,
            partial: rules,
        });
    }
    if run.get("status").and_then(Value::as_str) != Some("complete") {
        return Err(unreadable("`run.status` is not `complete`"));
    }
    for (held, count) in rules.iter().zip(counted) {
        let rows = u64::try_from(held.answers.len()).unwrap_or(u64::MAX);
        if count != Some(rows) {
            return Err(unreadable(&format!(
                "`run.coverage` does not count the {rows} row(s) that `run.broken` lists of `{}`",
                held.rule
            )));
        }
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
        .ok_or_else(|| unreadable(&format!("no list `run.{key}`")))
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
