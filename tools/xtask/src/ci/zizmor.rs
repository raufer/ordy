// SPDX-License-Identifier: MIT OR Apache-2.0
//! The workflows' own lint, the stage `zizmor` of `verify`, over everything
//! under `.github/`.
//!
//! It runs `zizmor --offline --no-config --no-ignores --strict-collection
//! --no-exit-codes --no-progress --color never --format json-v1 .github`, at
//! the version pinned in this crate's manifest, and needs no network.
//!
//! It holds what a reading of the workflow's own forms cannot: an action
//! that is not pinned by a commit, permissions wider than a job uses, an
//! expression of the event's text inside a script, and every other audit of
//! the program's default level. Each finding that it reports is a finding
//! under its own code, `zizmor::<audit>`, at the line that the program
//! names first.
//!
//! Nothing in the tree can switch a finding off. The program is given no
//! configuration (`--no-config`): given none of its own accord, it reads
//! `zizmor.yml` or `.github/zizmor.yml` of the folder it is run in, in
//! silence, and a change that added one and disabled an audit would pass.
//! Its comments that ignore a finding are not honoured (`--no-ignores`): a
//! finding that such a comment names is reported like any other. A finding
//! that is wrong of a workflow is switched off here, in a change of this
//! file that says why.
//!
//! A workflow that the program cannot read stops it (`--strict-collection`):
//! given no such word it passes over that file, and reports the rest. With
//! `--no-exit-codes` it exits 0 whatever it found and otherwise failed, so
//! that findings are told from its failure. What it prints is read as JSON,
//! and a report that cannot be read is its failure, never a clean run.

use serde_json::Value;

use crate::context::Context;
use crate::doctor::Pinned;
use crate::finding::{Finding, Outcome, ToolFailure};
use crate::stage::{Decision, Kind, Stage};
use crate::stages::Tool;
use crate::system::{Invocation, System};

/// The program, and the pin's name.
pub const PROGRAM: &str = "zizmor";

/// What the program judges, from the root: the folder that holds the
/// workflows and what configures the service's own tools.
pub const JUDGED: &str = ".github";

/// What the program is asked, before the folder it judges.
pub const ASKED: [&str; 10] = [
    "--offline",
    "--no-config",
    "--no-ignores",
    "--strict-collection",
    "--no-exit-codes",
    "--no-progress",
    "--color",
    "never",
    "--format",
    "json-v1",
];

/// The workflows' own lint.
#[derive(Clone, Copy, Debug)]
pub struct Zizmor;

impl Stage for Zizmor {
    fn name(&self) -> &'static str {
        PROGRAM
    }

    fn kind(&self) -> Kind {
        Kind::Lint
    }

    fn decide(&self, context: &Context) -> Decision {
        if context.change.touches(".github/") {
            Decision::Run
        } else {
            Decision::Skip(context.change.untouched("nothing under `.github/`"))
        }
    }

    fn run(&self, context: &Context, system: &dyn System) -> Outcome {
        let pin = context.pin(PROGRAM).unwrap_or("<its pin>");
        let tool = Tool::new(PROGRAM, &Pinned::Zizmor.install(pin));
        let mut args = ASKED.to_vec();
        args.push(JUDGED);
        let invocation = Invocation::new(PROGRAM, &args, &context.root);
        let output = match tool.launch(system, &invocation) {
            Ok(output) => output,
            Err(failed) => return failed,
        };
        if !output.succeeded() {
            return tool.judge(&invocation, &output, Vec::new());
        }
        match findings(&output.stdout) {
            Ok(found) => Outcome::found(found),
            Err(why) => Outcome::failed(ToolFailure::new(
                PROGRAM,
                &format!(
                    "`{}` printed a report that cannot be read. {why}",
                    invocation.short()
                ),
                &format!(
                    "Run `{}` alone to read what it prints, and correct what stops it.",
                    invocation.shown()
                ),
            )),
        }
    }
}

/// Reads the program's report, `--format json-v1`: a list of findings, each
/// with its audit, what it says, where to read of it, and its places. A
/// finding is placed at its primary place, else at its first.
///
/// # Errors
///
/// Returns why, as a sentence, when the text is not such a report: a report
/// that cannot be read whole is never read in part.
pub fn findings(report: &str) -> Result<Vec<Finding>, String> {
    let value: Value =
        serde_json::from_str(report).map_err(|error| format!("It is not JSON: {error}"))?;
    let listed = value.as_array().ok_or("It is no list of findings.")?;
    let mut found = Vec::new();
    for finding in listed {
        let text = |key: &str| {
            finding
                .get(key)
                .and_then(Value::as_str)
                .ok_or_else(|| format!("A finding states no `{key}`."))
        };
        let (audit, said, read) = (text("ident")?, text("desc")?, text("url")?);
        let places: &[Value] = finding
            .get("locations")
            .and_then(Value::as_array)
            .map_or(&[], Vec::as_slice);
        let place = places
            .iter()
            .find(|place| {
                place.pointer("/symbolic/kind").and_then(Value::as_str) == Some("Primary")
            })
            .or_else(|| places.first())
            .ok_or_else(|| format!("The finding `{audit}` names no place."))?;
        let path = place
            .pointer("/symbolic/key/Local/verbatim_path")
            .and_then(Value::as_str)
            .ok_or_else(|| format!("The finding `{audit}` names no file of the tree."))?;
        let row = place
            .pointer("/concrete/location/start_point/row")
            .and_then(Value::as_u64)
            .ok_or_else(|| format!("The finding `{audit}` names no line."))?;
        let noted = place
            .pointer("/symbolic/annotation")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let what = if noted.is_empty() {
            said.to_owned()
        } else {
            format!("{said}: {noted}")
        };
        found.push(Finding::new(
            &format!("{PROGRAM}::{audit}"),
            path,
            u32::try_from(row + 1).unwrap_or(u32::MAX),
            &what,
            &format!(
                "Mend the workflow as {read} says. No comment and no file of the tree switches this finding off."
            ),
        ));
    }
    found.sort();
    Ok(found)
}

#[cfg(test)]
mod tests;
