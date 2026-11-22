// SPDX-License-Identifier: MIT OR Apache-2.0
//! Answers what the workflow asks of the tool: runs the command, from the
//! current directory or over the workspace, and returns what it prints.

use std::path::{Path, PathBuf};

use crate::args::refused;
use crate::changed::{self, Base, Change};
use crate::ci::ask::USAGE;
use crate::ci::plan::On;
use crate::ci::{Ask, WORKFLOW, drift, listed, plan, scanned, verdict};
use crate::context::Context;
use crate::finding::{Outcome, ToolFailure, sentence};
use crate::render;
use crate::system::System;

/// Holds what a command of the workflow prints.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Printed {
    /// Its lines, on standard output.
    pub lines: Vec<String>,
    /// Its notes, on standard error, each after `note: `.
    pub notes: Vec<String>,
    /// What it tells the service that runs the workflow, on standard error,
    /// each a line of its own.
    pub commands: Vec<String>,
}

/// What these commands read from git, as a failure of git names it.
const READING: &str = "the change's paths";

/// The top of the repository that the current directory is in, as git names
/// it.
fn top(system: &dyn System) -> Result<PathBuf, ToolFailure> {
    let named = changed::git(
        system,
        Path::new("."),
        &["rev-parse", "--show-toplevel"],
        READING,
    )?;
    Ok(PathBuf::from(named.stdout.trim()))
}

/// The commit that `name`, the value of `flag`, names.
fn commit(system: &dyn System, top: &Path, flag: &str, name: &str) -> Result<String, ToolFailure> {
    let asked = format!("{name}^{{commit}}");
    changed::git(
        system,
        top,
        &["rev-parse", "--verify", "--quiet", &asked],
        READING,
    )
    .map(|found| found.stdout.trim().to_owned())
    .map_err(|_| {
        ToolFailure::new(
            "git",
            &format!("`{flag} {name}` names no commit."),
            "Name a branch, a tag or a commit that `git rev-parse` knows.",
        )
    })
}

/// Reads the change between two commits from git alone: every path that
/// differs between where `base` and `head` part and `head`. No file of the
/// folder it is run in is read.
fn between(system: &dyn System, top: &Path, base: &str, head: &str) -> Result<Change, ToolFailure> {
    let from = commit(system, top, "--base", base)?;
    let to = commit(system, top, "--head", head)?;
    let parted = changed::git(system, top, &["merge-base", &from, &to], READING)?;
    let from = parted.stdout.trim();
    let differs = changed::git(
        system,
        top,
        &[
            "diff",
            "--name-status",
            "-z",
            "--no-renames",
            from,
            &to,
            "--",
        ],
        READING,
    )?;
    let mut paths = changed::name_status(&differs.stdout);
    paths.sort();
    paths.dedup();
    Ok(Change::Known {
        base: base.to_owned(),
        from: from.chars().take(12).collect(),
        paths,
    })
}

/// The plan of a run, as `cargo xtask plan` prints it, with what it says of
/// a base that gave no plan.
fn planned(ask: &Ask, system: &dyn System) -> Result<Printed, ToolFailure> {
    let Ask::Plan {
        on,
        base,
        head,
        mains,
        summary,
    } = ask
    else {
        return Ok(Printed::default());
    };
    let against = plan::against(*on, base).map_err(|why| refused(&why, USAGE))?;
    // On `main` no change is read: every job is due, whatever changed.
    let change = match (on, base, head) {
        (On::Main, _, _) => Change::Unknown("On `main` every job is due.".to_owned()),
        (On::PullRequest, Base::Given(base), Some(head)) => {
            between(system, &top(system)?, base, head)?
        }
        (On::PullRequest, _, _) => changed::read(system, &top(system)?, base)?,
    };
    let (due, notes) = plan::answer(*on, &change, mains.as_deref(), &plan::JOBS);
    let mut commands = Vec::new();
    let silent = mains.as_deref().and_then(plan::unasked);
    if let (Some(silent), Some(summary)) = (silent, summary) {
        let loud = sentence(&silent);
        let already = system.read(summary).unwrap_or_default();
        system
            .write(summary, &format!("{already}{loud}\n"))
            .map_err(|why| {
                ToolFailure::new(
                    "xtask",
                    &format!(
                        "The run's summary, `{}`, cannot be written: {why}",
                        summary.display()
                    ),
                    "Give `--summary` the file that the service names for the step's summary, or leave it out.",
                )
            })?;
        commands.push(render::warning(plan::PLAN, &loud));
    }
    Ok(Printed {
        lines: vec![
            format!("due={}", due.join(" ")),
            format!("against={against}"),
        ],
        notes,
        commands,
    })
}

/// Runs a command that reads no workspace, from the current directory, and
/// returns what it prints.
///
/// # Errors
///
/// Returns the outcome to print instead: the verdict's findings, or nothing
/// for a run that is green, and the failure that stopped a plan.
pub fn answer(ask: &Ask, system: &dyn System) -> Result<Printed, Outcome> {
    match ask {
        Ask::Verdict { due, jobs } => {
            // The workflow only places a finding; with none to read, each
            // falls on line 1.
            let workflow = system.read(Path::new(WORKFLOW)).unwrap_or_default();
            Err(match system.read(jobs) {
                Ok(listed) => verdict::judge(due, &listed, &workflow),
                Err(why) => Outcome::failed(ToolFailure::new(
                    "xtask",
                    &format!(
                        "The file `{}`, the run's list of jobs, cannot be read: {why}",
                        jobs.display()
                    ),
                    &format!(
                        "Write the run's list of jobs from GitHub's API to that file first, as `{WORKFLOW}` does."
                    ),
                )),
            })
        }
        Ask::Plan { .. } => planned(ask, system).map_err(Outcome::failed),
        Ask::Drift(files) => Ok(Printed {
            notes: vec![drift::judge(system, files)?],
            ..Printed::default()
        }),
        Ask::Scanned(asked) => {
            // A match that is no finding is still told to the run, where
            // the run has a summary: beside it, as a warning.
            let notes = scanned::judge(system, asked)?;
            let told = notes.iter().filter(|_| asked.summary.is_some());
            Ok(Printed {
                commands: told
                    .map(|note| render::warning(scanned::JOB, &sentence(note)))
                    .collect(),
                notes,
                ..Printed::default()
            })
        }
        Ask::Listed { .. } => Err(Outcome::failed(refused(
            "`listed` reads the workspace.",
            USAGE,
        ))),
    }
}

/// Runs a command that reads the workspace, and returns what it prints.
///
/// # Errors
///
/// Returns the outcome to print instead: the findings, or the failure that
/// stopped it.
pub fn lines(ask: &Ask, context: &Context, system: &dyn System) -> Result<Printed, Outcome> {
    match ask {
        Ask::Listed { base, lists } => Ok(Printed {
            notes: vec![listed::judge(context, system, base, lists)?],
            ..Printed::default()
        }),
        Ask::Plan { .. } | Ask::Drift(_) | Ask::Scanned(_) | Ask::Verdict { .. } => {
            answer(ask, system)
        }
    }
}
