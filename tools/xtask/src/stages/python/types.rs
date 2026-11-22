// SPDX-License-Identifier: MIT OR Apache-2.0
//! The member's types: pyright in strict mode, read back from the JSON it
//! prints, with one finding for each error and each warning, under the name
//! of pyright's own rule.
//!
//! The package `pyright` of the member's lock brings pyright itself and the
//! Node runtime it runs on, so both are pinned by the lock. Pyright is
//! started without the variables of [`UNSET`], each of which would take one
//! of the two from somewhere else.

use serde_json::Value;

use crate::context::Context;
use crate::finding::{Finding, Outcome};
use crate::stage::{Decision, Kind, Stage};
use crate::stages::python::{
    MEMBER, PROJECT, Said, decision, from_root, judged, others, starter, uv_run, without_member,
};
use crate::system::System;

/// The stage's name, and the id of a diagnostic that names no rule.
pub const NAME: &str = "pyright";

/// The variables that would make the package run another version of
/// pyright, or a pyright or a Node runtime that the lock does not hold.
pub const UNSET: [&str; 4] = [
    "PYRIGHT_PYTHON_FORCE_VERSION",
    "PYRIGHT_PYTHON_PYLANCE_VERSION",
    "PYRIGHT_PYTHON_USE_BUNDLED_PYRIGHT",
    "PYRIGHT_PYTHON_NODEJS_WHEEL",
];

/// The member's types.
#[derive(Debug, Default)]
pub struct Types {
    /// What the stage adds to its note, once it has run.
    said: Said,
}

impl Stage for Types {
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
        let invocation = UNSET.iter().fold(
            uv_run(context, &["pyright", "--project", PROJECT, "--outputjson"]),
            |invocation, name| invocation.without_env(name),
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

/// Returns one finding for each error and each warning of the JSON that
/// pyright printed: at its file and line, under its rule. Pyright counts
/// lines from 0. Text that is no such JSON holds no finding, and pyright's
/// exit decides.
#[must_use]
pub fn findings(stdout: &str, context: &Context) -> Vec<Finding> {
    // Text that is not JSON holds no finding, and pyright's exit decides.
    let Ok(report) = serde_json::from_str::<Value>(stdout) else {
        return Vec::new();
    };
    let Some(diagnostics) = report.get("generalDiagnostics").and_then(Value::as_array) else {
        return Vec::new();
    };
    diagnostics
        .iter()
        .filter_map(|diagnostic| {
            let severity = diagnostic.get("severity")?.as_str()?;
            if severity != "error" && severity != "warning" {
                return None;
            }
            let path = diagnostic.get("file")?.as_str()?;
            let message = diagnostic.get("message")?.as_str()?;
            let line = diagnostic
                .get("range")
                .and_then(|range| range.get("start"))
                .and_then(|start| start.get("line"))
                .and_then(Value::as_u64)
                .and_then(|line| u32::try_from(line).ok())
                .map_or(1, |line| line.saturating_add(1));
            let rule = diagnostic.get("rule").and_then(Value::as_str);
            Some(Finding::new(
                rule.unwrap_or(NAME),
                &from_root(path, context),
                line,
                message,
                &format!(
                    "Correct the code as the message says; `uv run pyright` in `{MEMBER}` prints the whole of it"
                ),
            ))
        })
        .collect()
}
