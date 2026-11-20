// SPDX-License-Identifier: MIT OR Apache-2.0
//! The licence stage: `reuse lint`, at the version pinned in this crate's
//! manifest, run through `uvx` so that nothing is installed.

use std::path::Path;

use crate::context::Context;
use crate::finding::{Finding, Outcome, ToolFailure, relative};
use crate::stage::{Kind, Stage};
use crate::stages::{Tool, at_file};
use crate::system::{Invocation, System};

/// The licence stage.
#[derive(Clone, Copy, Debug)]
pub struct Reuse;

/// Returns the requirement that `uvx` runs `reuse` from, at `version`. The extra
/// spares the tool the system library `libmagic`, which it asks for otherwise.
#[must_use]
pub fn package(version: &str) -> String {
    format!("reuse[charset-normalizer]=={version}")
}

impl Stage for Reuse {
    fn name(&self) -> &'static str {
        "reuse"
    }

    fn kind(&self) -> Kind {
        Kind::Lint
    }

    fn run(&self, context: &Context, system: &dyn System) -> Outcome {
        let Some(version) = context.pin("reuse") else {
            return Outcome::failed(ToolFailure::new(
                "reuse",
                "The tool `reuse` has no pin, so its version is unknown.",
                &format!(
                    "Add `reuse = \"<version>\"` under `[package.metadata.pins]` in `{}`.",
                    context.manifest()
                ),
            ));
        };
        let uv = context.pin("uv").unwrap_or("its pinned version");
        let starter = Tool::new(
            "uv",
            &format!("Install `uv` {uv}, which brings `uvx`, and put it on `PATH`."),
        );
        let package = package(version);
        let invocation = Invocation::new(
            "uvx",
            &["--from", &package, "reuse", "lint", "--lines"],
            &context.root,
        );
        let output = match starter.launch(system, &invocation) {
            Ok(output) => output,
            Err(failed) => return failed,
        };
        let findings = findings(&output.stdout, &context.root);
        Tool::new("reuse", "").judge(&invocation, &output, findings)
    }
}

/// The fix for a file with no licence. The tag is written in two parts, as
/// `reuse` reads the whole tag anywhere in a file as that file's own licence.
const LICENCE_FIX: &str = concat!(
    "Put `SPDX-",
    "License-Identifier: MIT OR Apache-2.0` in a comment on the file's first line, or license the file in `REUSE.toml`."
);

/// The fix for a file with no copyright, its tag split for the same reason.
const COPYRIGHT_FIX: &str = concat!(
    "Cover the file in `REUSE.toml`, which gives every path its `SPDX-",
    "FileCopyrightText`."
);

/// Returns a finding for each line of `reuse lint --lines`: `path: reason`.
#[must_use]
pub fn findings(stdout: &str, root: &Path) -> Vec<Finding> {
    stdout
        .lines()
        .filter_map(|line| line.split_once(": "))
        .map(|(path, reason)| {
            let fix = if reason.contains("license") {
                LICENCE_FIX
            } else if reason.contains("copyright") {
                COPYRIGHT_FIX
            } else {
                "Run `reuse lint` to read its whole report, and follow its advice."
            };
            at_file(
                "reuse",
                &relative(path, root),
                &format!("`reuse lint` reports: {reason}"),
                fix,
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{findings, package};
    use std::path::Path;

    /// Each line of the report is a finding.
    ///
    /// Scenario: findings are read, for the root `/r`, from two lines of `reuse lint --lines`: `/r/crates/a.rs` with no licence identifier, and `/r/x.md` with no copyright notice.
    ///
    /// Expected behavior:
    /// - the findings are exactly the two lines below, each `[reuse]` at line 1 of its file, shown from the root, with what `reuse lint` reports as its message;
    /// - the first's fix is to put the licence tag on the file's first line, or to license the file in `REUSE.toml`;
    /// - the second's fix is to cover the file in `REUSE.toml`, which gives every path its copyright tag;
    /// - the first line holds the licence tag whole, in backticks, with `MIT OR Apache-2.0`.
    #[test]
    fn each_line_of_the_report_is_a_finding() {
        let stdout = "/r/crates/a.rs: no license identifier\n/r/x.md: no copyright notice\n";

        let lines: Vec<String> = findings(stdout, Path::new("/r"))
            .iter()
            .map(ToString::to_string)
            .collect();

        // Each tag is written in two parts here too, as in the stage: `reuse`
        // reads a whole tag anywhere in a file as that file's own.
        assert_eq!(
            lines,
            [
                concat!(
                    "[reuse] crates/a.rs:1: `reuse lint` reports: no license identifier. — fix: Put `SPDX-",
                    "License-Identifier: MIT OR Apache-2.0` in a comment on the file's first line, or license the file in `REUSE.toml`."
                ),
                concat!(
                    "[reuse] x.md:1: `reuse lint` reports: no copyright notice. — fix: Cover the file in `REUSE.toml`, which gives every path its `SPDX-",
                    "FileCopyrightText`."
                ),
            ]
        );
        assert!(lines[0].contains(concat!("`SPDX-", "License-Identifier: MIT OR Apache-2.0`")));
    }

    /// The requirement names the pinned version.
    ///
    /// Scenario: the requirement that `uvx` runs `reuse` from is asked at the version `6.3.0`.
    ///
    /// Expected behavior:
    /// - it is `reuse[charset-normalizer]==6.3.0`.
    #[test]
    fn the_requirement_names_the_pinned_version() {
        assert_eq!(package("6.3.0"), "reuse[charset-normalizer]==6.3.0");
    }
}
