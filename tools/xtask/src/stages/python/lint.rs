// SPDX-License-Identifier: MIT OR Apache-2.0
//! The member's lints: `ruff check`, read back from the JSON it prints, with
//! one finding for each diagnostic, under ruff's own code.

use serde_json::Value;

use crate::context::Context;
use crate::finding::{Finding, Outcome};
use crate::stage::{Decision, Kind, Stage};
use crate::stages::python::{
    MEMBER, PROJECT, Said, decision, from_root, judged, others, starter, uv_run, without_member,
};
use crate::system::System;

/// The stage's name, and the id of a diagnostic that ruff gives no code.
pub const NAME: &str = "ruff";

/// The member's lints.
#[derive(Debug, Default)]
pub struct Lint {
    /// What the stage adds to its note, once it has run.
    said: Said,
}

impl Stage for Lint {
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
                "check",
                "--config",
                PROJECT,
                "--cache-dir",
                &cache.to_string_lossy(),
                "--output-format",
                "json",
            ],
        );
        match starter(context).launch(system, &invocation) {
            Ok(output) => {
                let mut findings = findings(&output.stdout, context);
                findings.extend(others(context, system, NAME));
                judged(NAME, &invocation, &output, findings)
            }
            Err(failed) => failed,
        }
    }
}

/// Returns one finding for each diagnostic of the JSON that `ruff check`
/// printed: at its file and row, under its code, with the fix that ruff
/// names when it has one. Text that is no such JSON holds no finding, and
/// ruff's exit decides.
#[must_use]
pub fn findings(stdout: &str, context: &Context) -> Vec<Finding> {
    // Text that is not JSON holds no finding, and ruff's exit decides.
    let Ok(Value::Array(diagnostics)) = serde_json::from_str::<Value>(stdout) else {
        return Vec::new();
    };
    diagnostics
        .iter()
        .filter_map(|diagnostic| {
            let path = diagnostic.get("filename")?.as_str()?;
            let message = diagnostic.get("message")?.as_str()?;
            let row = diagnostic
                .get("location")
                .and_then(|location| location.get("row"))
                .and_then(Value::as_u64)
                .and_then(|row| u32::try_from(row).ok())
                .unwrap_or(1);
            let code = diagnostic.get("code").and_then(Value::as_str);
            let named = diagnostic
                .get("fix")
                .and_then(|fix| fix.get("message"))
                .and_then(Value::as_str);
            let fix = match (named, code) {
                (Some(named), _) => named.to_owned(),
                (None, Some(code)) => format!(
                    "Correct the code as the message says; `uv run ruff rule {code}` in `{MEMBER}` explains it"
                ),
                (None, None) => "Correct the code as the message says".to_owned(),
            };
            Some(Finding::new(
                code.unwrap_or(NAME),
                &from_root(path, context),
                row,
                message,
                &fix,
            ))
        })
        .collect()
}
