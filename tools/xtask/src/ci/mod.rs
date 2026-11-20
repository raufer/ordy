// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the workflow `.github/workflows/ci.yml` asks of the tool, so that
//! each of its decisions is code with tests and no YAML.
//!
//! - `cargo xtask plan --stage pr --base REF [--main PLAN]` and `cargo xtask
//!   plan --stage main` print `due=<jobs>`, the jobs that the run is due, and
//!   `against=<base>`, what `verify` judges the change against ([`plan`]).
//!   `--main` gives what the planner of the base printed for the same
//!   change, empty when it did not answer, and the plan is then what either
//!   names: a pull request can widen the plan and never narrow it. Without
//!   it, this planner answers alone, as the planner of the base is asked.
//! - `cargo xtask verdict --due JOBS --jobs FILE` reads the run's own list
//!   of jobs, as GitHub's API gives it, and answers once for the job `ci-ok`
//!   ([`verdict`]). It reads no manifest, so the job that runs it needs no
//!   toolchain.
//! - [`shape`] holds the workflow to the structure that the verdict relies
//!   on, on the workflow's parsed document; the tool's tests call it, and
//!   also hold the committed workflow whole, by equality with a table.
//! - [`archives`] holds the table that the workflow installs the pinned
//!   tools from to the pins.
//! - [`LISTED`] names every workflow of the repository; the tool's tests
//!   hold the folder of workflows to it.

pub mod archives;
pub mod plan;
pub mod shape;
pub mod verdict;

use std::path::{Path, PathBuf};

use crate::args::refused;
use crate::changed::{Base, Change};
use crate::context::Context;
use crate::finding::{Outcome, ToolFailure};
use crate::system::System;

use self::plan::On;

/// The workflow whose jobs these commands serve, from the repository's root.
pub const WORKFLOW: &str = ".github/workflows/ci.yml";

/// The folder that GitHub reads workflows from, from the repository's root.
pub const WORKFLOWS: &str = ".github/workflows";

/// Every workflow of the repository, by its file's name in [`WORKFLOWS`]. A
/// workflow enters this list in the change that adds its file, with what
/// holds it: a file that is not listed could report `ci-ok` from a job that
/// judges nothing.
pub const LISTED: [&str; 1] = ["ci.yml"];

/// The one job that a required status asks for, which answers for the run.
pub const REQUIRED: &str = "ci-ok";

/// Names what the workflow asks of the tool.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ask {
    /// Print the jobs that the run is due.
    Plan {
        /// What the run is on.
        on: On,
        /// What a pull request's change is measured against.
        base: Base,
        /// What the planner of the base printed for the same change. `None`
        /// asks this planner alone: on `main`, where it is the base's, and
        /// where the workflow asks the planner of the base itself.
        mains: Option<String>,
    },
    /// Answer for the run from its list of jobs.
    Verdict {
        /// The jobs that the plan named, by name.
        due: Vec<String>,
        /// The file that holds the run's list of jobs.
        jobs: PathBuf,
    },
}

impl Ask {
    /// Returns whether the command reads the workspace, which needs `cargo`.
    #[must_use]
    pub const fn reads_workspace(&self) -> bool {
        match self {
            Self::Plan { .. } => true,
            Self::Verdict { .. } => false,
        }
    }
}

/// The instruction that every refused command line of these gets.
const USAGE: &str = "Run `cargo xtask plan --stage pr --base REF [--main PLAN]`, `cargo xtask plan --stage main` or `cargo xtask verdict --due JOBS --jobs FILE`.";

/// Reads the arguments that follow `cargo xtask plan` or `cargo xtask
/// verdict`, where `what` is the command.
///
/// # Errors
///
/// Returns a [`ToolFailure`] of `xtask` that names what it cannot read.
pub fn parse(what: &str, rest: &[String]) -> Result<Ask, ToolFailure> {
    let mut given: Vec<(&str, &str)> = Vec::new();
    let mut words = rest.iter();
    while let Some(word) = words.next() {
        let known = matches!(
            (what, word.as_str()),
            ("plan", "--stage" | "--base" | "--main") | ("verdict", "--due" | "--jobs")
        );
        if !known {
            return Err(refused(
                &format!("`{what}` takes no argument `{word}`."),
                USAGE,
            ));
        }
        let value = match words.next() {
            Some(value) if !value.starts_with("--") => value.as_str(),
            Some(_) | None => return Err(refused(&format!("`{word}` is given no value."), USAGE)),
        };
        if given.iter().any(|(already, _)| already == word) {
            return Err(refused(&format!("`{word}` is given twice."), USAGE));
        }
        given.push((word.as_str(), value));
    }
    let value = |name: &str| {
        given
            .iter()
            .find(|(word, _)| *word == name)
            .map(|(_, value)| (*value).to_owned())
    };
    let needed = |name: &str| {
        value(name).ok_or_else(|| refused(&format!("`{what}` needs `{name}`."), USAGE))
    };
    if what == "verdict" {
        return Ok(Ask::Verdict {
            due: needed("--due")?
                .split_whitespace()
                .map(str::to_owned)
                .collect(),
            jobs: PathBuf::from(needed("--jobs")?),
        });
    }
    let stage = needed("--stage")?;
    match On::named(&stage) {
        Some(On::PullRequest) => Ok(Ask::Plan {
            on: On::PullRequest,
            base: Base::Given(needed("--base")?),
            mains: value("--main"),
        }),
        Some(On::Main) => match (value("--base"), value("--main")) {
            (None, None) => Ok(Ask::Plan {
                on: On::Main,
                base: Base::Default,
                mains: None,
            }),
            (Some(_), _) | (None, Some(_)) => Err(refused(
                "`plan --stage main` takes no `--base` and no `--main`: on `main` there is no change to judge, and no other planner.",
                USAGE,
            )),
        },
        None => Err(refused(
            &format!("`--stage {stage}` names no stage."),
            USAGE,
        )),
    }
}

/// Runs a command that reads no workspace, from the current directory.
#[must_use]
pub fn answer(ask: &Ask, system: &dyn System) -> Outcome {
    match ask {
        Ask::Verdict { due, jobs } => {
            // The workflow only places a finding; with none to read, each
            // falls on line 1.
            let workflow = system.read(Path::new(WORKFLOW)).unwrap_or_default();
            match system.read(jobs) {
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
            }
        }
        Ask::Plan { .. } => Outcome::failed(refused("`plan` reads the workspace.", USAGE)),
    }
}

/// Returns the lines that a command that reads the workspace prints, and the
/// notes it adds on standard error.
///
/// # Errors
///
/// Returns the outcome to print instead: the failure that stopped it.
pub fn lines(
    ask: &Ask,
    context: &Context,
    system: &dyn System,
) -> Result<(Vec<String>, Vec<String>), Outcome> {
    let Ask::Plan { on, base, mains } = ask else {
        return Err(answer(ask, system));
    };
    let against = plan::against(*on, base).map_err(|why| Outcome::failed(refused(&why, USAGE)))?;
    // On `main` no change is read: every job is due, whatever changed.
    let change = match on {
        On::PullRequest => {
            crate::changed::read(system, &context.root, base).map_err(Outcome::failed)?
        }
        On::Main => Change::Unknown("On `main` every job is due.".to_owned()),
    };
    let (due, notes) = plan::answer(*on, &change, mains.as_deref(), &plan::JOBS);
    Ok((
        vec![
            format!("due={}", due.join(" ")),
            format!("against={against}"),
        ],
        notes,
    ))
}
