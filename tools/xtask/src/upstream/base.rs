// SPDX-License-Identifier: MIT OR Apache-2.0
//! Holds the ledger and the copies to the base of a change: what the base
//! holds of `upstream/`, what the change touches of a copy, and which rows
//! it adds or takes back.
//!
//! The base's ledger and the base's pin of each copy are read from git, at
//! the commit that the change is measured from. A base with no ledger, or
//! with one that does not read, holds no row; a base with no pin for a copy,
//! or with one that does not read, holds no pin for it. What a change may do
//! to a copy follows from the two pins, as `crate::upstream::moved` says.

use std::collections::BTreeMap;
use std::path::Path;

use crate::changed::Changed;
use crate::finding::{Finding, ToolFailure};
use crate::system::{Invocation, Output, System};
use crate::upstream::ledger::{self, LINT, Row, State};
use crate::upstream::moved::Leave;
use crate::upstream::pin::{self, Pin};

/// Returns the copy that `path` is a file of, with the file's path in it:
/// a path under a folder of `upstream/`.
#[must_use]
pub fn of_copy(path: &str) -> Option<(&str, &str)> {
    path.strip_prefix("upstream/")?
        .split_once('/')
        .filter(|(copy, file)| !copy.is_empty() && !file.is_empty())
}

/// Returns the path of the pin of the copy `copy`, from the root.
#[must_use]
pub fn pin_of(copy: &str) -> String {
    format!("upstream/{copy}/{}", pin::FILE)
}

/// Returns a finding for each file of a copy that the change against `base`
/// touches and that the copy's leave does not admit. `leaves` holds what the
/// change may do to each copy, by its name; a copy that is not there may not
/// change.
#[must_use]
pub fn unpinned(base: &str, paths: &[Changed], leaves: &BTreeMap<String, Leave>) -> Vec<Finding> {
    paths
        .iter()
        .filter_map(|changed| of_copy(&changed.path).map(|(copy, file)| (changed, copy, file)))
        .filter(|(changed, copy, file)| {
            let admitted = leaves.get(*copy).is_some_and(|leave| {
                if changed.deleted {
                    leave.lets_leave(file)
                } else {
                    leave.lets_come(file)
                }
            });
            *file != pin::FILE && !admitted
        })
        .map(|(changed, copy, _)| {
            Finding::new(
                LINT,
                &changed.path,
                1,
                &format!(
                    "The change against `{base}` touches this file of the copy `{copy}`, and does not move the copy's pin, `{}`, to another commit.",
                    pin_of(copy)
                ),
                "Restore the file as the commit of the pin holds it; a copy changes only in the change that moves its pin to another commit, but for a file that the pin's `omitted` gains or loses.",
            )
        })
        .collect()
}

/// Holds what the base of a change holds of `upstream/`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Was {
    /// The rows of its ledger.
    pub rows: Vec<Row>,
    /// The pin of each copy for which it holds one that reads, by the copy's
    /// name.
    pub pins: BTreeMap<String, Pin>,
}

/// Returns what the commit `from` holds of `upstream/`: the rows of its
/// ledger, and the pin of each of `copies`. It holds nothing when `from`
/// names no commit, as in a repository without one.
///
/// # Errors
///
/// Returns a failure of `git` when it cannot run or fails.
pub fn read_at(
    system: &dyn System,
    root: &Path,
    from: &str,
    copies: &[String],
) -> Result<Was, ToolFailure> {
    let commit = format!("{from}^{{commit}}");
    let named = system
        .run(&Invocation::new(
            "git",
            &["rev-parse", "--verify", "--quiet", &commit],
            root,
        ))
        .map_err(|_| failed("rev-parse", None))?;
    if !named.succeeded() {
        return Ok(Was::default());
    }
    let pins: Vec<(&String, String)> = copies.iter().map(|copy| (copy, pin_of(copy))).collect();
    let mut asked = vec!["ls-tree", "-z", "--name-only", from, "--", ledger::PATH];
    asked.extend(pins.iter().map(|(_, path)| path.as_str()));
    let listed = git(system, root, &asked)?;
    let holds = |path: &str| listed.stdout.split('\0').any(|name| name == path);
    let shown = |path: &str| {
        git(system, root, &["show", &format!("{from}:./{path}")]).map(|output| output.stdout)
    };
    let mut was = Was::default();
    if holds(ledger::PATH) {
        was.rows = ledger::read(&shown(ledger::PATH)?).unwrap_or_default();
    }
    for (copy, path) in pins {
        if !holds(&path) {
            continue;
        }
        if let Ok(pin) = pin::read(&path, &shown(&path)?) {
            was.pins.insert(copy.clone(), pin);
        }
    }
    Ok(was)
}

fn git(system: &dyn System, root: &Path, args: &[&str]) -> Result<Output, ToolFailure> {
    let command = args.first().copied().unwrap_or_default();
    let output = system
        .run(&Invocation::new("git", args, root))
        .map_err(|_| failed(command, None))?;
    if output.succeeded() {
        Ok(output)
    } else {
        Err(failed(command, Some(&output)))
    }
}

fn failed(command: &str, output: Option<&Output>) -> ToolFailure {
    let said = output.map_or_else(String::new, |output| {
        format!(" It printed: {}", output.last_words())
    });
    ToolFailure::new(
        "git",
        &format!("`git {command}` failed while the base of the change was read.{said}"),
        &format!(
            "Run `git {command}` in the repository to read its error, and correct what stops it."
        ),
    )
}

/// Returns a finding for each row that went back to `not yet covered`
/// against `base`, and for each row that the change adds as `not yet
/// covered` while the row's copy did not move: so the rows of a copy that
/// are not yet covered rise only in the change that moves its pin to another
/// commit. `was` holds the rows at the base, `rows` those of the change, and
/// `moved` the copies that the change moves.
#[must_use]
pub fn regressions(base: &str, was: &[Row], rows: &[Row], moved: &[String]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for row in rows.iter().filter(|row| row.state == State::NotYetCovered) {
        match was.iter().find(|before| before.names(row)) {
            Some(before) if before.state != State::NotYetCovered => findings.push(ledger::at(
                row.line,
                &format!(
                    "The row `{}` went back to `{}`: at `{base}` it was `{}`.",
                    row.test,
                    row.state.word(),
                    before.state.word()
                ),
                "Restore the state that the row had; a row never goes back to `not yet covered`.",
            )),
            None if !moved.contains(&row.copy) => findings.push(ledger::at(
                row.line,
                &format!(
                    "The change against `{base}` adds the row `{}` as `{}`, and does not move `{}` to another commit.",
                    row.test,
                    row.state.word(),
                    pin_of(&row.copy)
                ),
                "Add the row as `covered` or as `does not apply`; the rows of a copy that are not yet covered rise only in the change that moves its pin to another commit.",
            )),
            Some(_) | None => {}
        }
    }
    findings
}

#[cfg(test)]
mod tests;
