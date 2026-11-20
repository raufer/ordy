// SPDX-License-Identifier: MIT OR Apache-2.0
//! The member's format: `ruff format`, checked and never rewritten, with one
//! finding for each file that it would change, at the line of its first
//! change.
//!
//! A file that does not parse is one finding at the line ruff gives, never
//! ruff's failure.

use crate::context::Context;
use crate::finding::{Finding, Outcome};
use crate::stage::{Decision, Kind, Stage};
use crate::stages::python::{
    MEMBER, PROJECT, Said, decision, from_root, judged, starter, uv_run, without_member,
};
use crate::system::System;

/// The stage's name, and the id of its findings.
pub const NAME: &str = "ruff-format";

/// How ruff's line opens for a file that does not parse.
const UNPARSED: &str = "error: Failed to parse ";

/// The member's format.
#[derive(Debug, Default)]
pub struct Format {
    /// What the stage adds to its note, once it has run.
    said: Said,
}

impl Stage for Format {
    fn name(&self) -> &'static str {
        NAME
    }

    fn kind(&self) -> Kind {
        Kind::Lint
    }

    fn decide(&self, context: &Context) -> Decision {
        decision(context)
    }

    fn detail(&self, _context: &Context) -> Option<String> {
        self.said.said()
    }

    fn run(&self, context: &Context, system: &dyn System) -> Outcome {
        if let Some(outcome) = without_member(context, system, &self.said) {
            return outcome;
        }
        let cache = context.scratch("ruff");
        let invocation = uv_run(
            context,
            &[
                "ruff",
                "format",
                "--diff",
                "--config",
                PROJECT,
                "--cache-dir",
                &cache.to_string_lossy(),
            ],
        );
        match starter(context).launch(system, &invocation) {
            Ok(output) => {
                let mut findings = findings(&output.stdout, context);
                findings.extend(unparsed(&output.stderr, context));
                judged("ruff", &invocation, &output, findings)
            }
            Err(failed) => failed,
        }
    }
}

/// Returns one finding for each file that `ruff format --diff` shows a
/// change for, at the line of its first change. Each file is shown once: a
/// heading `--- path`, then `+++ path`, then its hunks, each
/// `@@ -start,count …` at the first line of context shown before the change.
#[must_use]
pub fn findings(stdout: &str, context: &Context) -> Vec<Finding> {
    let mut found: Vec<Finding> = Vec::new();
    let mut lines = stdout.lines().peekable();
    while let Some(text) = lines.next() {
        let Some(path) = text.strip_prefix("--- ") else {
            continue;
        };
        if lines.next_if(|next| next.starts_with("+++ ")).is_none() {
            continue;
        }
        let start = lines
            .next_if(|next| next.starts_with("@@ -"))
            .and_then(|hunk| {
                let rest = hunk.strip_prefix("@@ -")?;
                let digits = rest.split([',', ' ']).next()?;
                digits.parse::<u32>().ok()
            });
        let mut shown = 0;
        while lines.next_if(|next| next.starts_with(' ')).is_some() {
            shown += 1;
        }
        found.push(Finding::new(
            NAME,
            &from_root(path.trim(), context),
            start.unwrap_or(1).saturating_add(shown),
            "The file is not laid out as `ruff format` lays it out.",
            &format!("Run `uv run ruff format` in `{MEMBER}`."),
        ));
    }
    found
}

/// Returns one finding for each file that ruff's standard error says it
/// failed to parse: `error: Failed to parse path:line:column: message`.
#[must_use]
pub fn unparsed(stderr: &str, context: &Context) -> Vec<Finding> {
    let mut found: Vec<Finding> = Vec::new();
    for line in stderr.lines() {
        let Some(rest) = line.trim().strip_prefix(UNPARSED) else {
            continue;
        };
        let mut parts = rest.splitn(4, ':');
        let (Some(path), Some(row), Some(_column), Some(message)) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        let Ok(row) = row.parse::<u32>() else {
            continue;
        };
        let path = from_root(path, context);
        if found.iter().all(|finding| finding.path != path) {
            found.push(Finding::new(
                NAME,
                &path,
                row,
                &format!("The file does not parse: {}", message.trim()),
                &format!(
                    "Correct the code at that line as the message says; `uv run ruff format --diff` in `{MEMBER}` prints the whole of it"
                ),
            ));
        }
    }
    found
}
