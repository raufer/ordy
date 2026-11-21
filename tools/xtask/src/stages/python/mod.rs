// SPDX-License-Identifier: MIT OR Apache-2.0
//! The Python member, `python/`: the five stages that judge it, and what
//! they share.
//!
//! Each stage runs one tool through `uv run --locked` in the member's
//! folder, so that the member's lock file is the tool's pin and `uv` alone
//! is installed. The environment that uv builds is kept under the target
//! directory, so that a run writes nothing into the tree.
//!
//! Each tool is given the member's `pyproject.toml` as its one
//! configuration. A file beside it that would configure the tool is never
//! read, and is a finding all the same ([`others`]), since a run by hand
//! there would judge by other rules.
//!
//! A stage runs when the change touches a file under the member's folder,
//! and when the changed set is unknown. The tests run against the wheel of
//! the package, which holds the extension module ([`wheel`]), so their stage
//! also runs when the change touches what that module is built from. In a
//! repository that holds no `python/`, a stage that runs starts no tool,
//! finds nothing and says so in its note ([`without_member`]).

pub mod boundaries;
pub mod format;
pub mod held;
pub mod lint;
pub mod pytest;
pub mod selection;
pub mod types;
pub mod wheel;

use std::sync::OnceLock;

use crate::context::Context;
use crate::finding::{Finding, Outcome, relative};
use crate::stage::Decision;
use crate::stages::{Tool, at_file};
use crate::system::{Invocation, Output, System};

/// The member's folder, from the root.
pub const MEMBER: &str = "python";

/// The member's one configuration, from its folder.
pub const PROJECT: &str = "pyproject.toml";

/// What a stage of the member adds to its note where there is no member.
pub const ABSENT: &str = "It judged nothing: the repository holds no `python/`.";

/// What uv prints when the lock file no longer matches the project.
const STALE_LOCK: &str = "needs to be updated";

/// The files beside `pyproject.toml` that would configure one of the
/// member's tools: the tool, the file, and the heading that marks the tool's
/// own section, or none when the whole file is the tool's.
pub const OTHERS: [(&str, &str, Option<&str>); 11] = [
    ("ruff", "ruff.toml", None),
    ("ruff", ".ruff.toml", None),
    ("pyright", "pyrightconfig.json", None),
    ("import-linter", ".importlinter", None),
    ("import-linter", "setup.cfg", Some("[importlinter]")),
    ("pytest", "pytest.ini", None),
    ("pytest", ".pytest.ini", None),
    ("pytest", "pytest.toml", None),
    ("pytest", ".pytest.toml", None),
    ("pytest", "tox.ini", Some("[pytest]")),
    ("pytest", "setup.cfg", Some("[tool:pytest]")),
];

/// Holds what a stage of the member adds to its note, once it has run.
#[derive(Debug, Default)]
pub struct Said(OnceLock<String>);

impl Said {
    /// Keeps `text` as what the stage adds to its note; the first text stays.
    pub fn say(&self, text: &str) {
        self.0.get_or_init(|| text.to_owned());
    }

    /// Returns what the stage adds to its note, if it said anything.
    #[must_use]
    pub fn said(&self) -> Option<String> {
        self.0.get().cloned()
    }
}

/// Returns what a stage of the member finds where it can start no tool, or
/// `None` when the member has its `pyproject.toml`. A repository with no
/// `python/` holds nothing to judge: the stage is clean, and `said` says
/// why. A folder that holds files and no project is a finding.
#[must_use]
pub fn without_member(context: &Context, system: &dyn System, said: &Said) -> Option<Outcome> {
    let folder = context.root.join(MEMBER);
    if system.read(&folder.join(PROJECT)).is_ok() {
        return None;
    }
    if system.list(&folder).is_empty() {
        said.say(ABSENT);
        return Some(Outcome::default());
    }
    Some(Outcome::found(vec![at_file(
        "uv",
        &format!("{MEMBER}/{PROJECT}"),
        &format!(
            "The folder `{MEMBER}/` holds files and no `{PROJECT}`, so no tool of the member was started."
        ),
        &format!("Restore `{MEMBER}/{PROJECT}`, or remove the folder."),
    )]))
}

/// Returns whether the change touches the member, the decision of each of
/// its stages.
#[must_use]
pub fn decision(context: &Context) -> Decision {
    if context.change.touches(&format!("{MEMBER}/")) {
        Decision::Run
    } else {
        Decision::Skip(
            context
                .change
                .untouched(&format!("nothing under `{MEMBER}/`")),
        )
    }
}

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

/// Returns a finding for each file of [`OTHERS`] in the member's folder that
/// configures `tool`.
#[must_use]
pub fn others(context: &Context, system: &dyn System, tool: &str) -> Vec<Finding> {
    OTHERS
        .iter()
        .filter(|(owner, _, _)| *owner == tool)
        .filter_map(|(_, name, section)| {
            let text = system.read(&context.root.join(MEMBER).join(name)).ok()?;
            let line = match section {
                None => 1,
                Some(heading) => {
                    let at = text.lines().position(|line| line.trim() == *heading)?;
                    u32::try_from(at + 1).unwrap_or(u32::MAX)
                }
            };
            Some(Finding::new(
                tool,
                &format!("{MEMBER}/{name}"),
                line,
                &format!(
                    "`{name}` configures `{tool}` beside `{PROJECT}`, which is the one configuration that `verify` gives it, so a run by hand here judges by other rules"
                ),
                &format!("Remove it, and set the options of `{tool}` in `{MEMBER}/{PROJECT}`"),
            ))
        })
        .collect()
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

#[cfg(test)]
mod tests;
