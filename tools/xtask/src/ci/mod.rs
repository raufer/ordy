// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the workflows under `.github/workflows/` ask of the tool, so that
//! each of their decisions is code with tests and no YAML.
//!
//! - `cargo xtask plan --stage pr --base REF [--head REF] [--main PLAN]
//!   [--summary FILE]` and `cargo xtask plan --stage main` print
//!   `due=<jobs>`, the jobs that the run is due, and `against=<base>`, what
//!   `verify` judges the change against ([`plan`]). It reads the paths of
//!   the change from git and nothing of the workspace: with `--head`, the
//!   paths that differ between where the two commits part and the head,
//!   whatever the folder it is run in holds; without it, the change of the
//!   working tree. `--main` gives what was kept of the answer of the planner
//!   of the base for the same change, and the plan is then what either
//!   names: a pull request can widen the plan and never narrow it. A base
//!   that gave no plan owes every job, and the run says so: in a note, and
//!   with `--summary`, in the run's summary, which is that file, and as an
//!   annotation. Without `--main`, this planner answers alone, as the
//!   planner of the base is asked.
//! - `cargo xtask listed --base REF --base-tree DIR --before FILE --after
//!   FILE` compares the tests that the runner lists at the base, whose
//!   checkout is `DIR`, and in the change, and finds each that the base runs
//!   and the change does not ([`listed`]).
//! - `cargo xtask drift --expected FILE --answer FILE [--summary FILE]`
//!   holds the rules that GitHub answers for `main` to what the repository
//!   expects ([`drift`]), for the second workflow, which asks each day.
//! - [`zizmor`] is the stage of `verify` that runs the workflows' own lint
//!   over everything under `.github/`.
//! - `cargo xtask scanned --stream FILE [--report FILE] [--plain FILE]
//!   [--summary FILE]`
//!   says where each thing that the secret scanner reported stands in the
//!   commits that the job `scan` gave it ([`scanned`]): its commit, its file
//!   and its line, and never the text; and whether the change adds it. The
//!   job asks the tool of the base, never the change's own.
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
pub mod drift;
pub mod listed;
pub mod plan;
pub mod scanned;
pub mod shape;
pub mod verdict;
pub mod zizmor;

use std::path::{Path, PathBuf};

use crate::args::refused;
use crate::changed::{self, Base, Change};
use crate::context::Context;
use crate::finding::{Outcome, ToolFailure, sentence};
use crate::render;
use crate::system::System;

use self::plan::On;

/// The workflow that judges every change, whose jobs `plan`, `listed` and
/// `verdict` serve, from the repository's root.
pub const WORKFLOW: &str = ".github/workflows/ci.yml";

/// The folder that GitHub reads workflows from, from the repository's root.
pub const WORKFLOWS: &str = ".github/workflows";

/// Every workflow of the repository, by its file's name in [`WORKFLOWS`], in
/// the order of the names. A workflow enters this list in the change that
/// adds its file, with what holds it: a file that is not listed could report
/// `ci-ok` from a job that judges nothing.
pub const LISTED: [&str; 3] = ["ci.yml", "release.yml", "rules.yml"];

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
        /// The commit that holds the change. `None` reads the change of the
        /// working tree.
        head: Option<String>,
        /// What was kept of the answer of the planner of the base for the
        /// same change. `None` asks this planner alone: on `main`, where it
        /// is the base's, and where the workflow asks the planner of the
        /// base itself.
        mains: Option<String>,
        /// The file that holds the run's summary, where the service that
        /// runs the workflow gives one.
        summary: Option<PathBuf>,
    },
    /// Compare the tests that the runner lists at the base and in the
    /// change.
    Listed {
        /// What the change is measured against, for the branch's trailers.
        base: Base,
        /// Where the two lists are, and the base's checkout.
        lists: listed::Lists,
    },
    /// Hold the rules that GitHub answers for `main` to the expectation.
    Drift(drift::Files),
    /// Place what the secret scanner reported of a range of commits.
    Scanned(scanned::Asked),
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
            Self::Listed { .. } => true,
            Self::Plan { .. } | Self::Drift(_) | Self::Scanned(_) | Self::Verdict { .. } => false,
        }
    }
}

/// The instruction that every refused command line of these gets.
const USAGE: &str = "Run `cargo xtask plan --stage pr --base REF [--head REF] [--main PLAN] [--summary FILE]`, `cargo xtask plan --stage main`, `cargo xtask listed --base REF --base-tree DIR --before FILE --after FILE`, `cargo xtask verdict --due JOBS --jobs FILE`, `cargo xtask drift --expected FILE --answer FILE [--summary FILE]` or `cargo xtask scanned --stream FILE [--report FILE] [--plain FILE] [--summary FILE]`.";

/// Reads the arguments that follow `cargo xtask plan`, `cargo xtask listed`,
/// `cargo xtask verdict`, `cargo xtask drift` or `cargo xtask scanned`,
/// where `what` is the command.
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
            (
                "plan",
                "--stage" | "--base" | "--head" | "--main" | "--summary"
            ) | ("listed", "--base" | "--base-tree" | "--before" | "--after")
                | ("verdict", "--due" | "--jobs")
                | ("drift", "--expected" | "--answer" | "--summary")
                | ("scanned", "--stream" | "--report" | "--plain" | "--summary")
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
    if what == "drift" {
        return Ok(Ask::Drift(drift::Files {
            expected: PathBuf::from(needed("--expected")?),
            answer: PathBuf::from(needed("--answer")?),
            summary: value("--summary").map(PathBuf::from),
        }));
    }
    if what == "scanned" {
        return Ok(Ask::Scanned(scanned::Asked {
            stream: PathBuf::from(needed("--stream")?),
            report: value("--report").map(PathBuf::from),
            plain: value("--plain").map(PathBuf::from),
            summary: value("--summary").map(PathBuf::from),
        }));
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
    let stage = needed("--stage")?;
    let beside = Given {
        base: value("--base"),
        head: value("--head"),
        mains: value("--main"),
        summary: value("--summary"),
    };
    staged(&stage, beside)
}

/// Holds what a command line of `plan` gives beside its stage.
struct Given {
    base: Option<String>,
    head: Option<String>,
    mains: Option<String>,
    summary: Option<String>,
}

/// The plan that `--stage` asks for, with what the command line gives.
fn staged(stage: &str, given: Given) -> Result<Ask, ToolFailure> {
    match (On::named(stage), given) {
        (
            Some(On::PullRequest),
            Given {
                base: Some(base),
                head,
                mains,
                summary,
            },
        ) => Ok(Ask::Plan {
            on: On::PullRequest,
            base: Base::Given(base),
            head,
            mains,
            summary: summary.map(PathBuf::from),
        }),
        (Some(On::PullRequest), Given { base: None, .. }) => {
            Err(refused("`plan` needs `--base`.", USAGE))
        }
        (
            Some(On::Main),
            Given {
                base: None,
                head: None,
                mains: None,
                summary: None,
            },
        ) => Ok(Ask::Plan {
            on: On::Main,
            base: Base::Default,
            head: None,
            mains: None,
            summary: None,
        }),
        (Some(On::Main), _) => Err(refused(
            "`plan --stage main` takes no `--base`, no `--head`, no `--main` and no `--summary`: on `main` there is no change to judge, and no other planner.",
            USAGE,
        )),
        (None, _) => Err(refused(
            &format!("`--stage {stage}` names no stage."),
            USAGE,
        )),
    }
}

/// Holds what a command of the workflow prints.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Printed {
    /// Its lines, on standard output.
    pub lines: Vec<String>,
    /// Its notes, on standard error, each after `note: `.
    pub notes: Vec<String>,
    /// What it tells the service that runs the workflow, on standard error,
    /// each a line of its own.
    pub commands: Vec<String>,
}

/// What these commands read from git, as a failure of git names it.
const READING: &str = "the change's paths";

/// The top of the repository that the current directory is in, as git names
/// it.
fn top(system: &dyn System) -> Result<PathBuf, ToolFailure> {
    let named = changed::git(
        system,
        Path::new("."),
        &["rev-parse", "--show-toplevel"],
        READING,
    )?;
    Ok(PathBuf::from(named.stdout.trim()))
}

/// The commit that `name`, the value of `flag`, names.
fn commit(system: &dyn System, top: &Path, flag: &str, name: &str) -> Result<String, ToolFailure> {
    let asked = format!("{name}^{{commit}}");
    changed::git(
        system,
        top,
        &["rev-parse", "--verify", "--quiet", &asked],
        READING,
    )
    .map(|found| found.stdout.trim().to_owned())
    .map_err(|_| {
        ToolFailure::new(
            "git",
            &format!("`{flag} {name}` names no commit."),
            "Name a branch, a tag or a commit that `git rev-parse` knows.",
        )
    })
}

/// Reads the change between two commits from git alone: every path that
/// differs between where `base` and `head` part and `head`. No file of the
/// folder it is run in is read.
fn between(system: &dyn System, top: &Path, base: &str, head: &str) -> Result<Change, ToolFailure> {
    let from = commit(system, top, "--base", base)?;
    let to = commit(system, top, "--head", head)?;
    let parted = changed::git(system, top, &["merge-base", &from, &to], READING)?;
    let from = parted.stdout.trim();
    let differs = changed::git(
        system,
        top,
        &[
            "diff",
            "--name-status",
            "-z",
            "--no-renames",
            from,
            &to,
            "--",
        ],
        READING,
    )?;
    let mut paths = changed::name_status(&differs.stdout);
    paths.sort();
    paths.dedup();
    Ok(Change::Known {
        base: base.to_owned(),
        from: from.chars().take(12).collect(),
        paths,
    })
}

/// The plan of a run, as `cargo xtask plan` prints it, with what it says of
/// a base that gave no plan.
fn planned(ask: &Ask, system: &dyn System) -> Result<Printed, ToolFailure> {
    let Ask::Plan {
        on,
        base,
        head,
        mains,
        summary,
    } = ask
    else {
        return Ok(Printed::default());
    };
    let against = plan::against(*on, base).map_err(|why| refused(&why, USAGE))?;
    // On `main` no change is read: every job is due, whatever changed.
    let change = match (on, base, head) {
        (On::Main, _, _) => Change::Unknown("On `main` every job is due.".to_owned()),
        (On::PullRequest, Base::Given(base), Some(head)) => {
            between(system, &top(system)?, base, head)?
        }
        (On::PullRequest, _, _) => changed::read(system, &top(system)?, base)?,
    };
    let (due, notes) = plan::answer(*on, &change, mains.as_deref(), &plan::JOBS);
    let mut commands = Vec::new();
    let silent = mains.as_deref().and_then(plan::unasked);
    if let (Some(silent), Some(summary)) = (silent, summary) {
        let loud = sentence(&silent);
        let already = system.read(summary).unwrap_or_default();
        system
            .write(summary, &format!("{already}{loud}\n"))
            .map_err(|why| {
                ToolFailure::new(
                    "xtask",
                    &format!(
                        "The run's summary, `{}`, cannot be written: {why}",
                        summary.display()
                    ),
                    "Give `--summary` the file that the service names for the step's summary, or leave it out.",
                )
            })?;
        commands.push(render::warning(plan::PLAN, &loud));
    }
    Ok(Printed {
        lines: vec![
            format!("due={}", due.join(" ")),
            format!("against={against}"),
        ],
        notes,
        commands,
    })
}

/// Runs a command that reads no workspace, from the current directory, and
/// returns what it prints.
///
/// # Errors
///
/// Returns the outcome to print instead: the verdict's findings, or nothing
/// for a run that is green, and the failure that stopped a plan.
pub fn answer(ask: &Ask, system: &dyn System) -> Result<Printed, Outcome> {
    match ask {
        Ask::Verdict { due, jobs } => {
            // The workflow only places a finding; with none to read, each
            // falls on line 1.
            let workflow = system.read(Path::new(WORKFLOW)).unwrap_or_default();
            Err(match system.read(jobs) {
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
            })
        }
        Ask::Plan { .. } => planned(ask, system).map_err(Outcome::failed),
        Ask::Drift(files) => Ok(Printed {
            notes: vec![drift::judge(system, files)?],
            ..Printed::default()
        }),
        Ask::Scanned(asked) => {
            // A match that is no finding is still told to the run, where
            // the run has a summary: beside it, as a warning.
            let notes = scanned::judge(system, asked)?;
            let told = notes.iter().filter(|_| asked.summary.is_some());
            Ok(Printed {
                commands: told
                    .map(|note| render::warning(scanned::JOB, &sentence(note)))
                    .collect(),
                notes,
                ..Printed::default()
            })
        }
        Ask::Listed { .. } => Err(Outcome::failed(refused(
            "`listed` reads the workspace.",
            USAGE,
        ))),
    }
}

/// Runs a command that reads the workspace, and returns what it prints.
///
/// # Errors
///
/// Returns the outcome to print instead: the findings, or the failure that
/// stopped it.
pub fn lines(ask: &Ask, context: &Context, system: &dyn System) -> Result<Printed, Outcome> {
    match ask {
        Ask::Listed { base, lists } => Ok(Printed {
            notes: vec![listed::judge(context, system, base, lists)?],
            ..Printed::default()
        }),
        Ask::Plan { .. } | Ask::Drift(_) | Ask::Scanned(_) | Ask::Verdict { .. } => {
            answer(ask, system)
        }
    }
}
