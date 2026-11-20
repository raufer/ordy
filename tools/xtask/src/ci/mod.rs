// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the workflow `.github/workflows/ci.yml` asks of the tool, so that
//! each of its decisions is code with tests and no YAML.
//!
//! - `cargo xtask plan --stage pr --base REF [--main PLAN]` and `cargo xtask
//!   plan --stage main` print `due=<jobs>`, the jobs that the run is due, and
//!   `against=<base>`, what `verify` judges the change against ([`plan`]).
//!   `--main` gives what the planner of the base printed for the same
//!   change, and the plan is then what either names: a pull request can
//!   widen the plan and never narrow it. An empty one, of a planner that did
//!   not answer, leaves no plan. Without `--main`, this planner answers
//!   alone, as the planner of the base is asked.
//! - `cargo xtask listed --base REF --base-tree DIR --before FILE --after
//!   FILE` compares the tests that the runner lists at the base, whose
//!   checkout is `DIR`, and in the change, and finds each that the base runs
//!   and the change does not ([`listed`]).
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
pub mod listed;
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
    /// Compare the tests that the runner lists at the base and in the
    /// change.
    Listed {
        /// What the change is measured against, for the branch's trailers.
        base: Base,
        /// Where the two lists are, and the base's checkout.
        lists: listed::Lists,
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
            Self::Plan { .. } | Self::Listed { .. } => true,
            Self::Verdict { .. } => false,
        }
    }
}

/// The instruction that every refused command line of these gets.
const USAGE: &str = "Run `cargo xtask plan --stage pr --base REF [--main PLAN]`, `cargo xtask plan --stage main`, `cargo xtask listed --base REF --base-tree DIR --before FILE --after FILE` or `cargo xtask verdict --due JOBS --jobs FILE`.";

/// Reads the arguments that follow `cargo xtask plan`, `cargo xtask listed`
/// or `cargo xtask verdict`, where `what` is the command.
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
            ("plan", "--stage" | "--base" | "--main")
                | ("listed", "--base" | "--base-tree" | "--before" | "--after")
                | ("verdict", "--due" | "--jobs")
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
    if what == "listed" {
        return Ok(Ask::Listed {
            base: Base::Given(needed("--base")?),
            lists: listed::Lists {
                tree: PathBuf::from(needed("--base-tree")?),
                before: PathBuf::from(needed("--before")?),
                after: PathBuf::from(needed("--after")?),
            },
        });
    }
    staged(&needed("--stage")?, value("--base"), value("--main"))
}

/// The plan that `--stage` asks for, with `--base` and `--main` as given.
fn staged(stage: &str, base: Option<String>, mains: Option<String>) -> Result<Ask, ToolFailure> {
    match (On::named(stage), base, mains) {
        (Some(On::PullRequest), Some(base), mains) => Ok(Ask::Plan {
            on: On::PullRequest,
            base: Base::Given(base),
            mains,
        }),
        (Some(On::PullRequest), None, _) => Err(refused("`plan` needs `--base`.", USAGE)),
        (Some(On::Main), None, None) => Ok(Ask::Plan {
            on: On::Main,
            base: Base::Default,
            mains: None,
        }),
        (Some(On::Main), Some(_), _) | (Some(On::Main), None, Some(_)) => Err(refused(
            "`plan --stage main` takes no `--base` and no `--main`: on `main` there is no change to judge, and no other planner.",
            USAGE,
        )),
        (None, _, _) => Err(refused(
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
        Ask::Listed { .. } => Outcome::failed(refused("`listed` reads the workspace.", USAGE)),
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
    let (on, base, mains) = match ask {
        Ask::Plan { on, base, mains } => (on, base, mains),
        Ask::Listed { base, lists } => {
            let note = listed::judge(context, system, base, lists)?;
            return Ok((Vec::new(), vec![note]));
        }
        Ask::Verdict { .. } => return Err(answer(ask, system)),
    };
    let against = plan::against(*on, base).map_err(|why| Outcome::failed(refused(&why, USAGE)))?;
    // On `main` no change is read: every job is due, whatever changed.
    let change = match on {
        On::PullRequest => {
            crate::changed::read(system, &context.root, base).map_err(Outcome::failed)?
        }
        On::Main => Change::Unknown("On `main` every job is due.".to_owned()),
    };
    let (due, notes) = plan::answer(*on, &change, mains.as_deref(), &plan::JOBS)
        .map_err(|(what, fix)| Outcome::failed(ToolFailure::new("xtask", what, fix)))?;
    Ok((
        vec![
            format!("due={}", due.join(" ")),
            format!("against={against}"),
        ],
        notes,
    ))
}
