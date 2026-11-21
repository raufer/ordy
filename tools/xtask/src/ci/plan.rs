// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a run of the workflow is due: `cargo xtask plan --stage pr|main`.
//!
//! | Job | On a pull request | On `main` |
//! |---|---|---|
//! | `plan` | always: it is this decision | always |
//! | `verify` | always | always |
//! | `listed` | when the change holds a path of [`BUILT`] | never |
//! | `scan` | always | always |
//!
//! `verify` runs every stage over the whole workspace on both, so it is due
//! whatever changed. On a pull request the change is judged against the
//! pull request's base; on `main` there is no change to judge, since it was
//! judged on its pull request ([`against`]). `listed` compares the tests
//! that the runner lists at the base and in the change (`crate::ci::listed`),
//! so it is due when the change holds a path that a test is built from, and
//! on `main`, where there is no base to compare with, never. `scan` looks
//! for a secret in the commits that the run judges, whatever paths they
//! hold, so it is due on both.
//!
//! The plan fails closed. A job that is due only when the change holds
//! certain paths ([`Due::Touching`]) is due as well when the plan cannot say
//! that the change leaves it alone: the changed set cannot be read, it is
//! empty, or it holds a path of [`PLANNERS`], what decides and runs the plan.
//! A plan that cannot be made prints nothing, and a run with no plan is red
//! (`crate::ci::verdict`).
//!
//! A pull request can widen the plan and never narrow it. On a pull request
//! the workflow builds the planner of the base as well and asks it about the
//! same change, from the base's own tree; the plan is what either names
//! ([`union`]). The planner reads the paths of the change from git and
//! nothing of the workspace, so nothing that a change holds can silence the
//! planner of its base.
//!
//! A base that gives no plan, because its tool does not build on the runner,
//! or printed none, or holds no `plan` at all, owes every job that the table
//! names, whatever its row says, and the run says so ([`unasked`]): a silent
//! base is the base's own fault or the runner's, and the pull request that
//! mends it must be able to pass. While the base cannot be asked, nothing
//! holds that a change drops no job, except that dropping one edits the
//! workflow and its table in the same change, which is read before it
//! merges.

use crate::changed::{Base, Change};

/// Names what a run is on, as `--stage` spells it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum On {
    /// A pull request: `--stage pr`.
    PullRequest,
    /// A push to `main`: `--stage main`.
    Main,
}

impl On {
    /// Returns what `--stage` names, or `None` for any other word.
    #[must_use]
    pub fn named(word: &str) -> Option<Self> {
        match word {
            "pr" => Some(Self::PullRequest),
            "main" => Some(Self::Main),
            _ => None,
        }
    }
}

/// Names when a job is due.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Due {
    /// On every run.
    Always,
    /// On no run.
    Never,
    /// When the change holds a path that opens with one of these, and when
    /// the plan fails closed.
    Touching(&'static [&'static str]),
}

/// Holds one job of the workflow that a plan can owe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Job {
    /// The job's id in the workflow, which is the name GitHub lists it by.
    pub name: &'static str,
    /// When a run on a pull request is due it.
    pub pull_request: Due,
    /// When a run on `main` is due it.
    pub main: Due,
}

impl Job {
    /// Returns when a run on `on` is due the job.
    #[must_use]
    pub const fn when(&self, on: On) -> Due {
        match on {
            On::PullRequest => self.pull_request,
            On::Main => self.main,
        }
    }
}

/// The job that plans, which every run is due.
pub const PLAN: &str = "plan";

/// Every job that a plan can owe, in the workflow's order.
pub const JOBS: [Job; 4] = [
    Job {
        name: PLAN,
        pull_request: Due::Always,
        main: Due::Always,
    },
    Job {
        name: "verify",
        pull_request: Due::Always,
        main: Due::Always,
    },
    Job {
        name: "listed",
        pull_request: Due::Touching(&BUILT),
        main: Due::Never,
    },
    Job {
        name: "scan",
        pull_request: Due::Always,
        main: Due::Always,
    },
];

/// What a test is built from: the crates, the tools, and every file outside
/// them that every crate's build or tests read
/// (`crate::affected::WORKSPACE_FILES`). A change that holds a path under
/// any of them may change the tests that the runner lists.
pub const BUILT: [&str; 21] = [
    "crates/",
    "tools/",
    "Cargo.toml",
    "Cargo.lock",
    ".cargo/config.toml",
    ".cargo/config",
    "rust-toolchain.toml",
    "rust-toolchain",
    "clippy.toml",
    ".clippy.toml",
    "rustfmt.toml",
    ".rustfmt.toml",
    ".config/nextest.toml",
    "LICENSE-APACHE",
    "LICENSE-MIT",
    "NOTICE",
    "python/LICENSE-APACHE",
    "python/LICENSE-MIT",
    "python/NOTICE",
    "pyproject.toml",
    "python/pyproject.toml",
];

/// What decides and runs the plan, and what every build reads: a change that
/// holds a path under any of them owes everything, since it may change what
/// is owed.
pub const PLANNERS: [&str; 4] = [
    ".github/",
    "tools/xtask/src/ci/",
    "Cargo.lock",
    "rust-toolchain.toml",
];

/// The base that `verify` is given on `main`: the pushed commit itself, so
/// that the change it judges is empty.
pub const MERGED: &str = "HEAD";

/// Returns the jobs of `jobs` that a run on `on` is due for `change`, in
/// their order.
#[must_use]
pub fn due(on: On, change: &Change, jobs: &[Job]) -> Vec<&'static str> {
    jobs.iter()
        .filter(|job| match job.when(on) {
            Due::Always => true,
            Due::Never => false,
            Due::Touching(watched) => everything(change) || touches(change, watched),
        })
        .map(|job| job.name)
        .collect()
}

/// Returns the plan of a pull request: the jobs that this planner names,
/// `heads`, and those that the planner of the base names, in `mains`, what
/// was kept of its answer. A job that only the base names follows the rest,
/// by name. With no line `due=` in `mains`, or one that names no job, the
/// base gave no plan, and the plan is every job that `jobs` names, whatever
/// its row says: the table is the change's own, and with no word from the
/// base its rows are not taken for what the change owes.
#[must_use]
pub fn union(heads: &[&str], mains: &str, jobs: &[Job]) -> Vec<String> {
    let named = answered(mains);
    let mut plan: Vec<String> = if named.is_empty() {
        jobs.iter().map(|job| job.name).collect()
    } else {
        heads.to_vec()
    }
    .into_iter()
    .map(str::to_owned)
    .collect();
    let mut widened: Vec<String> = named
        .into_iter()
        .filter(|name| !plan.iter().any(|planned| planned == name))
        .map(str::to_owned)
        .collect();
    widened.sort();
    widened.dedup();
    plan.extend(widened);
    plan
}

/// How many characters of what the base said the run repeats.
pub const SAID: usize = 200;

/// Returns what a run says when the base gave no plan in `mains`, what was
/// kept of its answer: that the base could not be asked, what the run owes
/// for it, and the first line that the base said in place of a plan, cut to
/// [`SAID`] characters. None when `mains` holds a plan.
#[must_use]
pub fn unasked(mains: &str) -> Option<String> {
    if !answered(mains).is_empty() {
        return None;
    }
    let said = match mains.lines().map(str::trim).find(|line| !line.is_empty()) {
        Some(line) => format!(
            "In place of a plan the base said: {}",
            line.chars().take(SAID).collect::<String>()
        ),
        None => "The base said nothing in place of a plan.".to_owned(),
    };
    Some(format!(
        "the planner of the base could not be asked, so this run owes every job that the plan's table names, whatever the change holds. {said}"
    ))
}

/// Returns the plan of a run on `on` for `change`, over `jobs`, and the notes
/// that say what the planner of the base did to it. On `main` every job that
/// `main` can owe is due, whatever changed. On a pull request, `mains` is
/// what was kept of the answer of the planner of the base for the same
/// change, and the plan is what either planner names ([`union`]); with no
/// `mains`, this planner answers alone, as the planner of the base is asked.
#[must_use]
pub fn answer(
    on: On,
    change: &Change,
    mains: Option<&str>,
    jobs: &[Job],
) -> (Vec<String>, Vec<String>) {
    let owned = |names: Vec<&str>| names.into_iter().map(str::to_owned).collect();
    match (on, mains) {
        (On::Main, _) => {
            let whole = Change::Unknown("On `main` every job is due.".to_owned());
            (owned(due(On::Main, &whole, jobs)), Vec::new())
        }
        (On::PullRequest, None) => (owned(due(On::PullRequest, change, jobs)), Vec::new()),
        (On::PullRequest, Some(mains)) => {
            let heads = due(On::PullRequest, change, jobs);
            let plan = union(&heads, mains, jobs);
            let added: Vec<&String> = plan
                .iter()
                .filter(|name| !heads.contains(&name.as_str()))
                .collect();
            let notes = if let Some(silent) = unasked(mains) {
                vec![silent]
            } else if added.is_empty() {
                Vec::new()
            } else {
                vec![format!(
                    "the planner of the base adds {} to the plan.",
                    crate::stages::quoted(&added)
                )]
            };
            (plan, notes)
        }
    }
}

/// Returns the jobs that a planner named in `printed`, the text it printed:
/// those of its first line `due=`. None when it printed no such line, or one
/// that names no job: the planner did not answer.
#[must_use]
pub fn answered(printed: &str) -> Vec<&str> {
    printed
        .lines()
        .find_map(|line| line.strip_prefix("due="))
        .map_or_default(|names| names.split_whitespace().collect())
}

/// Returns the base that `verify` judges the run's change against: on a pull
/// request the base it was planned against, and [`MERGED`] on `main`.
///
/// # Errors
///
/// Returns why, as a sentence, when a pull request's run is given no base,
/// so that its change is never judged against a guessed one.
pub fn against(on: On, base: &Base) -> Result<String, String> {
    match (on, base) {
        (On::PullRequest, Base::Given(base)) => Ok(base.clone()),
        (On::PullRequest, Base::Default) => Err(
            "`plan --stage pr` is given no `--base`, so the change cannot be judged against the commit it merges into."
                .to_owned(),
        ),
        (On::Main, Base::Given(_) | Base::Default) => Ok(MERGED.to_owned()),
    }
}

/// Returns whether the change owes everything: it is empty, or it holds a
/// path of [`PLANNERS`]. A changed set that cannot be read holds every path.
fn everything(change: &Change) -> bool {
    change.is_empty() || touches(change, &PLANNERS)
}

/// Returns whether the change holds a path that opens with one of `watched`;
/// a changed set that cannot be read holds every path.
fn touches(change: &Change, watched: &[&str]) -> bool {
    watched.iter().any(|prefix| change.touches(prefix))
}

#[cfg(test)]
mod tests;
