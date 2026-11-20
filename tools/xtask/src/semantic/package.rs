// SPDX-License-Identifier: MIT OR Apache-2.0
//! The row of perch in `[package.metadata.packages]` of this crate's
//! manifest, beside its pin, and what `cargo xtask doctor` holds it to.
//!
//! perch is a package that `npx` fetches from the npm registry each time it
//! runs, so its pin is more than a version. Its row states the `version`,
//! which is the pin; the `integrity` that the registry gives that version;
//! and `node`, the oldest major version of Node that runs it. [`held`]
//! holds three things: the row to the pin, the registry's integrity for the
//! pinned version to the row's, and the Node in use to `node`. A finding is
//! of `PIN-001`, at the row's line.
//!
//! Not judged: a key of the row that the tool does not read, and the
//! packages that perch itself depends on, which `npx` resolves on its own.

use crate::context::Context;
use crate::doctor::{LINT, entry, line_of, version};
use crate::finding::{Finding, Outcome, ToolFailure};
use crate::semantic::perch::{TOOL, package};
use crate::system::{Invocation, RunError, System};

/// The table of the manifest that holds the row.
pub const TABLE: &str = "[package.metadata.packages.perch]";

/// What a registry's integrity opens with: the one hash that is read.
const HASH: &str = "sha512-";

/// How long a SHA-512 is in base64, as the registry writes it.
const HASH_LENGTH: usize = 88;

/// Returns what is not as the row of perch states it: the row against
/// `pin`, in `manifest`, the text of the manifest at `path`; the registry's
/// integrity for the pinned version; and the Node in use.
#[must_use]
pub fn held(
    context: &Context,
    system: &dyn System,
    path: &str,
    manifest: &str,
    pin: &str,
) -> Outcome {
    let found = |key: Option<&str>, message: &str, fix: &str| {
        Finding::new(LINT, path, line_of(manifest, TABLE, key), message, fix)
    };
    if !manifest.lines().any(|line| line.trim() == TABLE) {
        return Outcome::found(vec![found(
            None,
            &format!("`npx` fetches `{TOOL}`, and the manifest holds no `{TABLE}`."),
            "Add the table with `version`, `integrity` and `node`: the pin, the integrity that the registry gives it, and the oldest major version of Node that runs it.",
        )]);
    }
    let stated = |key: &str| {
        entry(manifest, TABLE, key)
            .map(|(_, value)| value.trim().trim_matches('"').to_owned())
            .filter(|value| !value.is_empty())
    };
    let mut outcome = Outcome::default();
    for key in ["version", "integrity", "node"] {
        if stated(key).is_none() {
            outcome.findings.push(found(
                None,
                &format!("The row of `{TOOL}` states no `{key}`."),
                &format!("Add `{key} = \"…\"` to the row."),
            ));
        }
    }
    if let Some(row) = stated("version").filter(|row| row != pin) {
        outcome.findings.push(found(
            Some("version"),
            &format!("The row of `{TOOL}` is of version {row}, and the pin is {pin}."),
            "Set the row's `version` and `integrity` to those of the release that the pin names.",
        ));
    }
    if let Some(node) = stated("node") {
        outcome.absorb(node_in_use(context, system, &node, &|message, fix| {
            found(Some("node"), message, fix)
        }));
    }
    if let Some(integrity) = stated("integrity") {
        let digest = integrity.strip_prefix(HASH).unwrap_or_default();
        let base64 = |c: char| c.is_ascii_alphanumeric() || ['+', '/', '='].contains(&c);
        if digest.len() == HASH_LENGTH && digest.chars().all(base64) {
            outcome.absorb(registry(
                context,
                system,
                pin,
                &integrity,
                &|message, fix| found(Some("integrity"), message, fix),
            ));
        } else {
            outcome.findings.push(found(
                Some("integrity"),
                &format!("The `integrity` of `{TOOL}` is not `{HASH}` and a SHA-512 in base64."),
                &format!(
                    "Give it as `npm view {} dist.integrity` prints it.",
                    package(pin)
                ),
            ));
        }
    }
    outcome
}

/// A finding at the row, from what happened and what to do.
type Found<'a> = &'a dyn Fn(&str, &str) -> Finding;

/// Holds the Node in use to `oldest`, the oldest major version that runs
/// perch.
fn node_in_use(context: &Context, system: &dyn System, oldest: &str, found: Found<'_>) -> Outcome {
    let install =
        format!("Install Node {oldest} or a later one, and put `node`, `npm` and `npx` on `PATH`.");
    let asks = Invocation::new("node", &["--version"], &context.root);
    let said = match ran(system, &asks, "node", &install) {
        Ok(said) => said,
        Err(failure) => return Outcome::failed(failure),
    };
    let major = |text: &str| {
        text.split('.')
            .next()
            .and_then(|major| major.parse::<u32>().ok())
    };
    match (version(&said).as_deref().and_then(major), major(oldest)) {
        (Some(in_use), Some(oldest)) if in_use >= oldest => Outcome::default(),
        (Some(_), Some(_)) => Outcome::found(vec![found(
            &format!(
                "`{}` reports {}, and `{TOOL}` runs on Node {oldest} or a later one.",
                asks.shown(),
                version(&said).unwrap_or_default()
            ),
            &install,
        )]),
        (Some(_) | None, None) => Outcome::found(vec![found(
            &format!("The `node` of `{TOOL}` is `{oldest}`, which is no major version."),
            "Set `node` to a whole number, such as `node = \"22\"`.",
        )]),
        (None, Some(_)) => Outcome::failed(ToolFailure::new(
            "node",
            &format!(
                "`{}` reported no version. It printed: {}",
                asks.shown(),
                said.trim()
            ),
            &install,
        )),
    }
}

/// Holds the integrity that the registry gives the pinned version to the
/// row's.
fn registry(
    context: &Context,
    system: &dyn System,
    pin: &str,
    row: &str,
    found: Found<'_>,
) -> Outcome {
    let asks = Invocation::new(
        "npm",
        &["view", &package(pin), "dist.integrity"],
        &context.root,
    );
    let install = format!(
        "Run `{}` alone to read why it gives no answer.",
        asks.shown()
    );
    match ran(system, &asks, "npm", &install) {
        Err(failure) => Outcome::failed(failure),
        Ok(said) if said.trim() == row => Outcome::default(),
        Ok(said) => Outcome::found(vec![found(
            &format!(
                "The registry gives `{}` the integrity `{}`, and the row states `{row}`.",
                package(pin),
                said.trim()
            ),
            "Do not run the package until the two agree: read the release against its source, and set the row to the registry's value only for a release that was read.",
        )]),
    }
}

/// What a program that ran and succeeded printed; else its failure, as the
/// failure of `tool`.
fn ran(
    system: &dyn System,
    asks: &Invocation,
    tool: &str,
    fix: &str,
) -> Result<String, ToolFailure> {
    let failed = |message: String| ToolFailure::new(tool, &message, fix);
    match system.run(asks) {
        Ok(output) if output.succeeded() => Ok(output.stdout),
        Ok(output) => Err(failed(format!(
            "`{}` failed. It printed: {}",
            asks.shown(),
            output.last_words()
        ))),
        Err(RunError::NotFound) => Err(failed(format!(
            "The program `{}` was not found on `PATH`.",
            asks.program
        ))),
        Err(RunError::Refused(why)) => Err(failed(format!(
            "The program `{}` could not start: {why}",
            asks.program
        ))),
    }
}
