// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads what a command line of the workflow asks of the tool: `plan`,
//! `listed`, `verdict`, `drift` or `scanned`, with what each is given.

use std::path::PathBuf;

use crate::args::refused;
use crate::changed::Base;
use crate::ci::plan::On;
use crate::ci::{drift, listed, scanned};
use crate::finding::ToolFailure;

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
pub(super) const USAGE: &str = "Run `cargo xtask plan --stage pr --base REF [--head REF] [--main PLAN] [--summary FILE]`, `cargo xtask plan --stage main`, `cargo xtask listed --base REF --base-tree DIR --before FILE --after FILE`, `cargo xtask verdict --due JOBS --jobs FILE`, `cargo xtask drift --expected FILE --answer FILE [--summary FILE]` or `cargo xtask scanned --stream FILE [--report FILE] [--plain FILE] [--summary FILE]`.";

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
