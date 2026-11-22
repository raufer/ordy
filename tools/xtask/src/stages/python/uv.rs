// SPDX-License-Identifier: MIT OR Apache-2.0
//! A tool of the member's lock, started through `uv run --locked` in the
//! member's folder, and what its run is read as.

use crate::context::Context;
use crate::finding::{Finding, Outcome, relative};
use crate::stages::python::{MEMBER, PROJECT};
use crate::stages::{Tool, at_file};
use crate::system::{Invocation, Output};

/// What uv prints when the lock file no longer matches the project.
const STALE_LOCK: &str = "needs to be updated";

/// Returns the invocation that runs a tool of the member's lock with `args`,
/// in the member's folder, its environment kept under the target directory.
#[must_use]
pub fn uv_run(context: &Context, args: &[&str]) -> Invocation {
    let environment = context.scratch("venv").join(MEMBER);
    let mut words = vec!["run", "--locked"];
    words.extend_from_slice(args);
    Invocation::new("uv", &words, &context.root.join(MEMBER))
        .with_env("UV_PROJECT_ENVIRONMENT", &environment.to_string_lossy())
        .with_env("PYTHONDONTWRITEBYTECODE", "1")
}

/// Returns `uv`, which starts every tool of the member, with how to install
/// it at its pin.
#[must_use]
pub fn starter(context: &Context) -> Tool {
    let version = context.pin("uv").unwrap_or("its pinned version");
    Tool::new(
        "uv",
        &format!("Install `uv` {version}, and put it on `PATH`."),
    )
}

/// Returns the outcome of a run of `tool` over the member: its findings and
/// a lock file that uv refused, else clean when it exited 0, and else the
/// tool's failure.
#[must_use]
pub fn judged(
    tool: &str,
    invocation: &Invocation,
    output: &Output,
    mut findings: Vec<Finding>,
) -> Outcome {
    if output.stderr.contains(STALE_LOCK) {
        findings.push(at_file(
            "uv",
            &format!("{MEMBER}/uv.lock"),
            &format!("The lock file does not match `{MEMBER}/{PROJECT}`, so `uv run --locked` started no tool."),
            &format!("Run `uv lock` in `{MEMBER}`, and keep the lock file in the change."),
        ));
    }
    Tool::new(tool, "").judge(invocation, output, findings)
}

/// Returns a path that a tool printed, from the repository's root: a path
/// under the root as it lies there, and any other as a path from the
/// member's folder, where the tool ran.
#[must_use]
pub fn from_root(path: &str, context: &Context) -> String {
    if std::path::Path::new(path).is_absolute() {
        relative(path, &context.root)
    } else {
        format!("{MEMBER}/{}", path.trim_start_matches("./"))
    }
}
