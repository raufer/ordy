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
//! a `5xx` four times. Each is known by perch's own message, at its place
//! in perch's line, and never by words that the far side's answer holds
//! ([`outage`]). Anything else that is not a whole report is a failed tool:
//! a refused key, a request the endpoint rejects, a report that
//! [`report`] cannot read.
//!
//! perch reads no file under a folder of certain names, and says nothing of
//! it; [`skips`] holds those names for the pinned version, and
//! [`super::view`] lifts what a view can lift.

pub mod report;
pub mod skips;

use std::path::Path;

use crate::finding::ToolFailure;
use crate::semantic::install::Installed;
use crate::semantic::perch::report::Unread;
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
    /// The far side did not answer.
    Unanswered {
        /// How, as a sentence.
        why: String,
        /// What it had answered before it stopped, for each rule.
        partial: Vec<Ruled>,
    },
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
        return Asked::Unanswered {
            why: format!(
                "The scan of `{path}` was ended after {} s without an answer.",
                LIMIT_MS / 1000
            ),
            partial: Vec::new(),
        };
    }
    let said = output.last_words();
    if !output.succeeded() {
        if outage(&said) {
            return Asked::Unanswered {
                why: format!("perch said of `{path}`: {said}"),
                partial: Vec::new(),
            };
        }
        return Asked::Failed(failure(&format!(
            "The scan of `{path}` ended with exit {}. It printed: {said}",
            output
                .code
                .map_or_else(|| "by a signal".to_owned(), |code| code.to_string())
        )));
    }
    match report::read(&output.stdout, path) {
        Ok(scan) => Asked::Answered(scan),
        Err(Unread::Unanswered { errors, partial }) => {
            let why = format!(
                "The scan of `{path}` left {} unit(s) unread: {}",
                errors.len(),
                errors.last().map_or("", String::as_str)
            );
            // One error that is no silence of the far side makes the whole
            // a failure: an outage never hides a refused key beside it.
            if errors.iter().all(|error| silent(error)) {
                Asked::Unanswered { why, partial }
            } else {
                Asked::Failed(failure(&why))
            }
        }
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

/// What perch puts before the error of the last unit it could not read.
const LAST: &str = "; last error: ";

/// Returns whether perch's own last line says that the far side did not
/// answer. The line is `perch: ` and an error, or `perch: `, how many units
/// could not be read, and the last one's error; the error is read at that
/// place, so that words in what the far side sent back never count.
#[must_use]
pub fn outage(said: &str) -> bool {
    let message = said.strip_prefix("perch: ").unwrap_or(said);
    let counted = |head: &str| {
        let digits = head.trim_start_matches(|c: char| c.is_ascii_digit());
        digits.len() < head.len()
            && [" failed", " methods in a row could not be read"].contains(&digits)
    };
    let error = match message.split_once(LAST) {
        Some((head, error))
            if counted(head.strip_prefix("nothing could be read: ").unwrap_or(head)) =>
        {
            error
        }
        Some(_) | None => message,
    };
    silent(error)
}

/// Returns whether one error of perch, whole, is the far side's silence:
/// no connection, or a `429` or a `5xx` after its four attempts.
#[must_use]
pub fn silent(error: &str) -> bool {
    if error == "fetch failed" {
        return true;
    }
    let Some((_, rest)) = error.split_once(" request failed with HTTP ") else {
        return false;
    };
    let Some(status) = rest.strip_suffix(" after four attempts") else {
        return false;
    };
    status == "429"
        || (status.len() == 3
            && status.starts_with('5')
            && status.chars().all(|c| c.is_ascii_digit()))
}

/// Returns hundredths of a percent as a whole percentage, rounded.
#[must_use]
pub const fn percent(sure: u32) -> u32 {
    (sure + 50) / 100
}

#[cfg(test)]
mod tests;
