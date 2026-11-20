// SPDX-License-Identifier: MIT OR Apache-2.0
//! Holds the ledger and the copies to the base of a change: what the change
//! touches of a copy, and what the ledger was at the commit that the change
//! is measured from.
//!
//! A pin moves when its `PIN.toml` is among the changed paths and still
//! there. The ledger at the base is read from git; a base with no ledger, or
//! with a ledger that does not read, holds no row.

use std::path::Path;

use crate::changed::Changed;
use crate::finding::{Finding, ToolFailure};
use crate::system::{Invocation, Output, System};
use crate::upstream::ledger::{self, LINT, Row, State};
use crate::upstream::pin;

/// Returns the copy that `path` is a file of, with the file's path in it:
/// a path under a folder of `upstream/`.
#[must_use]
pub fn of_copy(path: &str) -> Option<(&str, &str)> {
    path.strip_prefix("upstream/")?
        .split_once('/')
        .filter(|(copy, file)| !copy.is_empty() && !file.is_empty())
}

/// Returns the copies whose pin the change moves: those whose `PIN.toml` is
/// among `paths` and is not deleted.
#[must_use]
pub fn moved(paths: &[Changed]) -> Vec<String> {
    paths
        .iter()
        .filter(|changed| !changed.deleted)
        .filter_map(|changed| of_copy(&changed.path))
        .filter(|(_, file)| *file == pin::FILE)
        .map(|(copy, _)| copy.to_owned())
        .collect()
}

/// Returns a finding for each file of a copy that the change against `base`
/// touches while it does not move the copy's pin.
#[must_use]
pub fn unpinned(base: &str, paths: &[Changed]) -> Vec<Finding> {
    let moved = moved(paths);
    paths
        .iter()
        .filter_map(|changed| of_copy(&changed.path).map(|(copy, file)| (changed, copy, file)))
        .filter(|(_, copy, file)| *file != pin::FILE && !moved.iter().any(|moved| moved == copy))
        .map(|(changed, copy, _)| {
            Finding::new(
                LINT,
                &changed.path,
                1,
                &format!(
                    "The change against `{base}` touches this file of the copy `{copy}`, and does not move the copy's pin, `upstream/{copy}/{}`.",
                    pin::FILE
                ),
                "Restore the file as the commit of the pin holds it; a copy changes only in the change that moves its pin.",
            )
        })
        .collect()
}

/// Returns the rows of the ledger at the commit `from`; none when the commit
/// holds no ledger, or one that does not read, or when `from` names no
/// commit, as in a repository without one.
///
/// # Errors
///
/// Returns a failure of `git` when it cannot run or fails.
pub fn rows_at(system: &dyn System, root: &Path, from: &str) -> Result<Vec<Row>, ToolFailure> {
    let commit = format!("{from}^{{commit}}");
    let named = system
        .run(&Invocation::new(
            "git",
            &["rev-parse", "--verify", "--quiet", &commit],
            root,
        ))
        .map_err(|_| failed("rev-parse", None))?;
    if !named.succeeded() {
        return Ok(Vec::new());
    }
    let listed = git(
        system,
        root,
        &["ls-tree", "-z", "--name-only", from, "--", ledger::PATH],
    )?;
    if listed.stdout.trim_matches('\0').trim().is_empty() {
        return Ok(Vec::new());
    }
    let shown = git(
        system,
        root,
        &["show", &format!("{from}:./{}", ledger::PATH)],
    )?;
    Ok(ledger::read(&shown.stdout).unwrap_or_default())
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
        &format!("`git {command}` failed while the ledger at the base was read.{said}"),
        &format!(
            "Run `git {command}` in the repository to read its error, and correct what stops it."
        ),
    )
}

/// Returns a finding for each row that went back to `not yet covered`
/// against `base`, and for each row that the change adds as `not yet
/// covered` while it does not move the pin of the row's copy: so the rows of
/// a copy that are not yet covered rise only in the change that moves its
/// pin. `was` holds the rows at the base, `rows` those of the change, and
/// `moved` the copies whose pin it moves.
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
                    "The change against `{base}` adds the row `{}` as `{}`, and does not move `upstream/{}/{}`.",
                    row.test,
                    row.state.word(),
                    row.copy,
                    pin::FILE
                ),
                "Add the row as `covered` or as `does not apply`; the rows of a copy that are not yet covered rise only in the change that moves its pin.",
            )),
            Some(_) | None => {}
        }
    }
    findings
}

#[cfg(test)]
mod tests;
