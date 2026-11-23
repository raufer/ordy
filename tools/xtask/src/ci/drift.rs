// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rules that GitHub holds for `main`, held to what the repository
//! expects: `cargo xtask drift`.
//!
//! `cargo xtask drift --expected FILE --answer FILE [--summary FILE]` reads
//! two files. `--answer` is what GitHub answered when it was asked which rules hold the
//! branch (`GET /repos/{owner}/{repo}/rules/branches/main`): a list of rules,
//! each with its `type` and, for some, its `parameters`. `--expected` is a
//! file of the repository, in TOML, which states whether the rules are in
//! force and what they hold when they are. It names nothing outside the
//! repository: where the rules are declared is not said, a key that the
//! comparison does not read is refused, and what a rule says of its own
//! source is not read.
//!
//! | The expectation | GitHub's answer | The run |
//! |---|---|---|
//! | `in-force = false` | no rule | passes, and says that the rules are not in force yet |
//! | `in-force = false` | one rule or more | a finding: the expectation is behind |
//! | `in-force = true` | no rule | a finding: the rules are gone |
//! | `in-force = true` | rules | a finding for each thing held that the rules do not hold, and for each rule that the expectation does not name |
//!
//! What `[held]` states, and the rule that holds each:
//!
//! | Key | Held when |
//! |---|---|
//! | `merge` | a rule `pull_request` is there, and the ways of merging that every such rule allows are these and no other; `[]`: no rule `pull_request` is there |
//! | `code-owners` | a rule `pull_request` asks the code owners' review, or none does, as the key says |
//! | `check`, `check-app` | a rule `required_status_checks` requires that check, reported by that app |
//! | `force-push` | `false`: a rule `non_fast_forward` is there; `true`: it is not |
//! | `deletion` | `false`: a rule `deletion` is there; `true`: it is not |
//! | `linear-history` | `true`: a rule `required_linear_history` is there; `false`: it is not |
//!
//! More than one set of rules can hold a branch, and GitHub then answers
//! with more than one rule of a type; the stricter holds, so the comparison
//! reads them together.
//!
//! A run never passes in silence: it says in a note, and with `--summary` in
//! the run's summary, which of the rows above it met; a run that differs
//! lists its findings there too, each with the change that mends it. An
//! answer that is no list of rules, and an expectation that cannot be read,
//! are failures of the tool, never a pass.
//!
//! What the comparison cannot hold: the endpoint's answer names no one who
//! may bypass a rule, so that nobody bypasses is held where the rules are
//! declared, by who declares them. And a rule that asks the code owners'
//! review asks no one while the tree holds no file of code owners.

use std::path::{Path, PathBuf};

use serde_json::Value;
use toml::Spanned;
use toml::de::{DeTable, DeValue};

use crate::finding::{Finding, Outcome, ToolFailure, sentence};
use crate::json;
use crate::stages::quoted;
use crate::system::System;

/// The id of every finding of the comparison.
pub const OWN: &str = "drift";

/// The keys that the expectation states at its top, and no other.
const TOP: [&str; 2] = ["in-force", "held"];

/// The keys that the expectation states under `[held]`, and no other.
const HELD: [&str; 7] = [
    "merge",
    "code-owners",
    "check",
    "check-app",
    "force-push",
    "deletion",
    "linear-history",
];

/// The ways of merging a pull request, as GitHub names them.
const EVERY_WAY: [&str; 3] = ["merge", "rebase", "squash"];

/// The keys of `[held]` that a rule holds by being there: the key, the rule's
/// type as GitHub names it, and the value of the key that asks for the rule.
pub const PRESENT: [(&str, &str, bool); 3] = [
    ("force-push", "non_fast_forward", false),
    ("deletion", "deletion", false),
    ("linear-history", "required_linear_history", true),
];

/// The rules that the expectation can hold, as GitHub names their types.
const NAMED: [&str; 5] = [
    "pull_request",
    "required_status_checks",
    "non_fast_forward",
    "deletion",
    "required_linear_history",
];

/// Holds where the comparison reads and writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Files {
    /// The expectation, a file of the repository.
    pub expected: PathBuf,
    /// GitHub's answer, as it was written to a file.
    pub answer: PathBuf,
    /// The run's summary, where the service gives one.
    pub summary: Option<PathBuf>,
}

/// Holds what the expectation states.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Expected {
    /// Whether the rules are in force.
    pub in_force: bool,
    /// The ways of merging that a pull request is allowed.
    pub merge: Vec<String>,
    /// Whether the code owners' review is asked.
    pub code_owners: bool,
    /// The required check.
    pub check: String,
    /// The app whose report of the check counts.
    pub check_app: u64,
    /// The rules that must hold the branch by being there, by type: those
    /// of [`PRESENT`] whose key asks for the rule. Each other rule of that
    /// table must not be there.
    pub present: Vec<&'static str>,
    /// The line of each key, by key, for a finding's place.
    lines: Vec<(String, u32)>,
}

impl Expected {
    /// The line that states `key`, or 1.
    fn line(&self, key: &str) -> u32 {
        self.lines
            .iter()
            .find(|(named, _)| named == key)
            .map_or(1, |(_, line)| *line)
    }
}

/// Reads the expectation from the text of its file.
///
/// # Errors
///
/// Returns why, as a sentence, when the text is not TOML, lacks a key, or
/// states a key that the comparison does not read: an expectation that
/// cannot be read whole is never read in part, and states nothing else.
pub fn expected(text: &str) -> Result<Expected, String> {
    let document = DeTable::parse(text).map_err(|error| format!("It is not TOML: {error}"))?;
    let top = document.get_ref();
    let Some(DeValue::Table(held)) = top.get("held").map(Spanned::get_ref) else {
        return Err("It holds no table `[held]`.".to_owned());
    };
    let mut lines = Vec::new();
    let mut at = |table: &DeTable<'_>, key: &str| {
        if let Some((named, _)) = table.get_key_value(key) {
            let before = text.get(..named.span().start).unwrap_or_default();
            let line = 1 + before.bytes().filter(|byte| *byte == b'\n').count();
            lines.push((key.to_owned(), u32::try_from(line).unwrap_or(u32::MAX)));
        }
    };
    at(top, "in-force");
    for key in HELD {
        at(held, key);
    }
    for (table, known) in [(top, &TOP[..]), (held, &HELD[..])] {
        if let Some(key) = table
            .keys()
            .map(|key| key.get_ref().as_ref())
            .find(|key: &&str| !known.contains(key))
        {
            return Err(format!(
                "It states `{key}`, which the comparison does not read."
            ));
        }
    }
    let flag = |table: &DeTable<'_>, key: &str| match table.get(key).map(Spanned::get_ref) {
        Some(DeValue::Boolean(value)) => Ok(*value),
        Some(_) | None => Err(format!("It states no `{key}` as `true` or `false`.")),
    };
    let merge = match held.get("merge").map(Spanned::get_ref) {
        Some(DeValue::Array(ways)) => ways
            .iter()
            .map(|way| match way.get_ref() {
                DeValue::String(way) => Some(way.to_string()),
                DeValue::Integer(_)
                | DeValue::Float(_)
                | DeValue::Boolean(_)
                | DeValue::Datetime(_)
                | DeValue::Array(_)
                | DeValue::Table(_) => None,
            })
            .collect::<Option<Vec<String>>>(),
        Some(_) | None => None,
    }
    .ok_or("It states no `merge` as a list of words.")?;
    let check = match held.get("check").map(Spanned::get_ref) {
        Some(DeValue::String(check)) => check.to_string(),
        Some(_) | None => return Err("It states no `check` as a word.".to_owned()),
    };
    let check_app = match held.get("check-app").map(Spanned::get_ref) {
        Some(DeValue::Integer(app)) => app.as_str().parse::<u64>().ok(),
        Some(_) | None => None,
    }
    .ok_or("It states no `check-app` as a number.")?;
    let mut present = Vec::new();
    for (key, named, asks) in PRESENT {
        if flag(held, key)? == asks {
            present.push(named);
        }
    }
    Ok(Expected {
        in_force: flag(top, "in-force")?,
        merge,
        code_owners: flag(held, "code-owners")?,
        check,
        check_app,
        present,
        lines,
    })
}

/// Reads GitHub's answer: the list of the rules that hold the branch.
///
/// # Errors
///
/// Returns why, as a sentence, when the text is not that list: an error of
/// the API is an object, and is never read as no rule.
pub fn rules(text: &str) -> Result<Vec<Value>, String> {
    let value: Value = json::read(text).map_err(|why| sentence(&why))?;
    let listed = value.as_array().ok_or("It is no list of rules.")?;
    if listed
        .iter()
        .any(|rule| rule.get("type").and_then(Value::as_str).is_none())
    {
        return Err("A rule states no `type`.".to_owned());
    }
    Ok(listed.clone())
}

/// The rules of `rules` whose type is `named`: more than one where more
/// than one set of rules holds the branch.
fn of<'r>(rules: &'r [Value], named: &str) -> Vec<&'r Value> {
    rules
        .iter()
        .filter(|rule| rule.get("type").and_then(Value::as_str) == Some(named))
        .collect()
}

/// What to do about a difference in what the rules hold, as its fix.
fn fix(path: &str) -> String {
    format!(
        "Have the rules for `main` brought back to what `{path}` states; or, where they were changed on purpose, change `{path}` in a change that says why."
    )
}

/// Returns a finding for each difference between `expected`, read from the
/// file at `path`, and `rules`, GitHub's answer. Where two rules of one type
/// hold the branch, the stricter holds: a way of merging is allowed when
/// every rule allows it, and a review or a check is asked when any asks it.
#[must_use]
pub fn findings(path: &str, expected: &Expected, rules: &[Value]) -> Vec<Finding> {
    let at =
        |key: &str, what: &str, fix: &str| Finding::new(OWN, path, expected.line(key), what, fix);
    if !expected.in_force {
        if rules.is_empty() {
            return Vec::new();
        }
        return vec![at(
            "in-force",
            &format!(
                "GitHub holds {} rule(s) for `main`, and `{path}` says that the rules are not in force yet",
                rules.len()
            ),
            &format!(
                "Set `in-force = true` in `{path}`, in the change that follows the rules being switched on; or have them switched off, where they were not meant to be on."
            ),
        )];
    }
    if rules.is_empty() {
        return vec![at(
            "in-force",
            &format!(
                "GitHub holds no rule for `main`, and `{path}` says that the rules are in force"
            ),
            &format!(
                "Have the rules for `main` switched on again; or, where they were switched off on purpose, set `in-force = false` in `{path}`, in a change that says why."
            ),
        )];
    }
    let mut found = Vec::new();
    for (key, named, _) in PRESENT {
        let wanted = expected.present.contains(&named);
        if of(rules, named).is_empty() == wanted {
            let (is, says) = if wanted {
                ("holds no", "asks for one")
            } else {
                ("holds a", "asks for none")
            };
            found.push(at(
                key,
                &format!("GitHub {is} rule `{named}` for `main`, and `{key}` in `{path}` {says}"),
                &fix(path),
            ));
        }
    }
    found.extend(merged(path, expected, rules));
    found.extend(checked(path, expected, rules));
    for rule in rules {
        let named = rule.get("type").and_then(Value::as_str).unwrap_or_default();
        if !NAMED.contains(&named) {
            found.push(at(
                "in-force",
                &format!("GitHub holds a rule `{named}` for `main`, which `{path}` does not name"),
                &format!(
                    "Have the rule taken off; or, where it was added on purpose, state what it holds under `[held]` in `{path}` and teach it to the comparison in `tools/xtask/src/ci/drift.rs`, in one change."
                ),
            ));
        }
    }
    found.sort();
    found.dedup();
    found
}

/// The ways of merging that a rule `pull_request` allows: those it states,
/// or every way where it states none.
fn ways(rule: &Value) -> Vec<&str> {
    rule.pointer("/parameters/allowed_merge_methods")
        .and_then(Value::as_array)
        .map_or_else(
            || EVERY_WAY.to_vec(),
            |ways| ways.iter().filter_map(Value::as_str).collect(),
        )
}

/// What the rules `pull_request` do not hold of the expectation, which
/// holds that none is there where it states no way of merging.
fn merged(path: &str, expected: &Expected, rules: &[Value]) -> Vec<Finding> {
    let at = |key: &str, what: &str| Finding::new(OWN, path, expected.line(key), what, &fix(path));
    let stated = of(rules, "pull_request");
    let mut found = Vec::new();
    match (stated.first(), expected.merge.is_empty()) {
        (None, true) => {}
        (None, false) => {
            return vec![at(
                "merge",
                &format!(
                    "GitHub holds no rule `pull_request` for `main`, and `{path}` holds that a change reaches it through one"
                ),
            )];
        }
        (Some(_), true) => found.push(at(
            "merge",
            &format!(
                "GitHub holds a rule `pull_request` for `main`, and `merge` in `{path}` asks for none"
            ),
        )),
        (Some(first), false) => {
            let mut allowed = ways(first);
            allowed.retain(|way| stated.iter().all(|rule| ways(rule).contains(way)));
            allowed.sort_unstable();
            allowed.dedup();
            let mut wanted: Vec<&str> = expected.merge.iter().map(String::as_str).collect();
            wanted.sort_unstable();
            if allowed != wanted {
                found.push(at(
                    "merge",
                    &format!(
                        "A pull request into `main` may be merged by {}, and `merge` in `{path}` holds {}",
                        quoted(&allowed),
                        quoted(&wanted)
                    ),
                ));
            }
        }
    }
    let asked = stated.iter().any(|rule| {
        rule.pointer("/parameters/require_code_owner_review")
            .and_then(Value::as_bool)
            == Some(true)
    });
    if asked != expected.code_owners {
        let which = if asked { "A rule" } else { "No rule" };
        found.push(at(
            "code-owners",
            &format!(
                "{which} `pull_request` for `main` asks the code owners' review, and `code-owners` in `{path}` is {}",
                expected.code_owners
            ),
        ));
    }
    found
}

/// What the rules `required_status_checks` do not hold of the expectation.
fn checked(path: &str, expected: &Expected, rules: &[Value]) -> Vec<Finding> {
    let required = of(rules, "required_status_checks").iter().any(|rule| {
        rule.pointer("/parameters/required_status_checks")
            .and_then(Value::as_array)
            .is_some_and(|checks| {
                checks.iter().any(|check| {
                    check.get("context").and_then(Value::as_str) == Some(expected.check.as_str())
                        && check.get("integration_id").and_then(Value::as_u64)
                            == Some(expected.check_app)
                })
            })
    });
    if required {
        return Vec::new();
    }
    vec![Finding::new(
        OWN,
        path,
        expected.line("check"),
        &format!(
            "No rule for `main` requires the check `{}` as the app {} reports it, which `{path}` holds",
            expected.check, expected.check_app
        ),
        &fix(path),
    )]
}

/// Returns what the run says of what it met, as one sentence.
#[must_use]
pub fn said(path: &str, expected: &Expected, rules: usize, differences: usize) -> String {
    if differences > 0 {
        format!(
            "The rules for `main` are not as `{path}` states them: {differences} difference(s), each a finding of this run."
        )
    } else if expected.in_force {
        format!(
            "The rules for `main` are in force as `{path}` states them: GitHub holds {rules} rule(s)."
        )
    } else {
        format!(
            "The rules for `main` are not in force yet: GitHub holds none, as `{path}` says. Until they are, nothing but the reading of each change holds what reaches `main`."
        )
    }
}

/// The failure of `xtask` for a file that the comparison cannot read.
fn unread(path: &Path, whose: &str, why: &str) -> ToolFailure {
    ToolFailure::new(
        "xtask",
        &format!(
            "The file `{}`, {whose}, cannot be read. {why}",
            path.display()
        ),
        "Give `--expected` the repository's expectation and `--answer` what GitHub answered for the branch's rules, unchanged.",
    )
}

/// Compares the answer with the expectation, and returns what the run says
/// when they agree. Where a summary is given, the sentence is written to it
/// too, and under it each finding, with its fix.
///
/// # Errors
///
/// Returns the outcome to print instead: the findings, or the failure that
/// stopped the comparison.
pub fn judge(system: &dyn System, files: &Files) -> Result<String, Outcome> {
    let read = |path: &Path, whose: &str| {
        system
            .read(path)
            .map_err(|why| Outcome::failed(unread(path, whose, &format!("{why}."))))
    };
    let path = files.expected.to_string_lossy().replace('\\', "/");
    let stated = read(&files.expected, "the expectation")?;
    let stated = expected(&stated)
        .map_err(|why| Outcome::failed(unread(&files.expected, "the expectation", &why)))?;
    let answered = read(&files.answer, "GitHub's answer")?;
    let answered = rules(&answered)
        .map_err(|why| Outcome::failed(unread(&files.answer, "GitHub's answer", &why)))?;
    let found = findings(&path, &stated, &answered);
    let sentence = said(&path, &stated, answered.len(), found.len());
    if let Some(summary) = &files.summary {
        let already = system.read(summary).unwrap_or_default();
        let mut lines = vec![sentence.clone()];
        lines.extend(found.iter().map(|finding| format!("- {finding}")));
        system
            .write(summary, &format!("{already}{}\n", lines.join("\n")))
            .map_err(|why| {
                Outcome::failed(ToolFailure::new(
                    "xtask",
                    &format!(
                        "The run's summary, `{}`, cannot be written: {why}",
                        summary.display()
                    ),
                    "Give `--summary` the file that the service names for the step's summary, or leave it out.",
                ))
            })?;
    }
    if found.is_empty() {
        Ok(sentence)
    } else {
        Err(Outcome::found(found))
    }
}

#[cfg(test)]
mod tests;
