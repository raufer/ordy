// SPDX-License-Identifier: MIT OR Apache-2.0
//! Known findings, and the two trailers: a finding that already exists may be
//! recorded in `known.toml`, so that the list only shrinks, and a change that
//! adds to the list, or removes, skips or loosens a test, needs a trailer
//! that names what it admits.
//!
//! | Id | Lint |
//! |---|---|
//! | `[known]` | the list reads, holds only lints whose entries a stage can judge, and each entry still produces its finding |
//! | `KNOWN-001` | an entry the base lacks, or a size raised above the base's, has a `Known-Finding` trailer that names it |
//! | `TEST-016` | a test the change removes, skips or loosens has a `Test-Change` trailer that names it |
//!
//! Three things keep the list shrinking. A listed key is not reported, and a
//! listed key that no longer produces its finding is itself a finding: both
//! are held inside the stage that produces the lint ([`listed::listed`]). An
//! added key, or a raised size, is `KNOWN-001` ([`growth`]). Both trailers
//! are read by git's own parser over the commits of the branch ([`branch`]).
//!
//! The stage judges a change against its base, so it reads the change through
//! [`Context::against`]: under `verify --all` that is still the change read
//! against the base, and the stage judges it as on any other run. Whether it
//! runs is decided by the changed set itself: a run over the whole workspace
//! always judges the list's form.
//!
//! What the stage cannot know, it says in its note. Outside a git repository,
//! where the changed set is unknown, it judges the list's form alone: no entry
//! is compared with a base, and no test. On a base of `HEAD` the branch holds
//! no commit of its own, so the change is the uncommitted work, and no trailer
//! is read. In a repository with no commit every entry counts as added, and
//! no trailer can admit one. A shallow history is read as git holds it: a
//! commit cut from it is not read, so its trailers admit nothing.

pub mod branch;
pub mod declared;
pub mod facts;
pub mod growth;
pub mod list;
pub mod listed;
pub mod reader;
pub mod rules;
pub mod weakened;

use crate::changed::{Change, Changed};
use crate::context::Context;
use crate::finding::Outcome;
use crate::known::list::{List, PATH, Producer};
use crate::stage::{Decision, Kind, Stage};
use crate::system::System;

/// What the changed set says it is measured from in a repository with no
/// commit.
const NO_COMMIT: &str = "no commit";

/// The stage that judges the list's form, `KNOWN-001` and `TEST-016`.
#[derive(Clone, Copy, Debug)]
pub struct Known {
    roster: &'static [Producer],
}

impl Known {
    /// Returns the stage, with the stages of `roster` as those whose
    /// findings the list may hold.
    #[must_use]
    pub const fn new(roster: &'static [Producer]) -> Self {
        Self { roster }
    }
}

impl Stage for Known {
    fn name(&self) -> &'static str {
        "known"
    }

    fn kind(&self) -> Kind {
        Kind::Lint
    }

    fn decide(&self, context: &Context) -> Decision {
        // What runs is chosen by the changed set, which is unknown on a run
        // over the whole workspace; what is judged is `change(context)`.
        let chosen_by = &context.change;
        match chosen_by {
            Change::Unknown(_) => Decision::Run,
            Change::Known { paths, .. } if paths.iter().any(watched) => Decision::Run,
            Change::Known { .. } => Decision::Skip(
                chosen_by.untouched("neither `known.toml` nor a file that holds tests"),
            ),
        }
    }

    fn run(&self, context: &Context, system: &dyn System) -> Outcome {
        let head = list::load(system, &context.root, self.roster);
        let mut outcome = Outcome::found(head.faults.clone());
        let Change::Known { from, paths, .. } = change(context) else {
            return outcome;
        };
        let from = (from != NO_COMMIT).then_some(from.as_str());
        let trailers = match from {
            Some(from) => match branch::trailers(system, &context.root, from) {
                Ok(trailers) => trailers,
                Err(failed) => {
                    outcome.failures.push(failed);
                    return outcome;
                }
            },
            None => Vec::new(),
        };
        if paths.iter().any(|changed| changed.path == PATH) {
            match self.base_list(system, context, from) {
                Ok(base) => outcome
                    .findings
                    .extend(growth::findings(&head, &base, &trailers)),
                Err(failed) => outcome.absorb(failed),
            }
        }
        let tests: Vec<&Changed> = paths
            .iter()
            .filter(|changed| weakened::holds_tests(&changed.path))
            .collect();
        if !tests.is_empty() {
            outcome.absorb(weakened::judge(context, system, from, &tests, &trailers));
        }
        outcome
    }

    fn detail(&self, context: &Context) -> Option<String> {
        match change(context) {
            Change::Unknown(_) => Some(
                "The changed set is unknown, so it judged the form of `known.toml` alone: no entry was compared with a base, and no test."
                    .to_owned(),
            ),
            Change::Known { from, .. } if from == NO_COMMIT => Some(
                "The repository holds no commit, so every entry counts as added, and no trailer can admit one."
                    .to_owned(),
            ),
            Change::Known { base, .. } if base == "HEAD" => Some(
                "The base is `HEAD`, so the branch holds no commit of its own and no trailer was read."
                    .to_owned(),
            ),
            Change::Known { .. } => None,
        }
    }
}

impl Known {
    /// The list as the base holds it; none in a repository with no commit.
    fn base_list(
        &self,
        system: &dyn System,
        context: &Context,
        from: Option<&str>,
    ) -> Result<List, Outcome> {
        let Some(from) = from else {
            return Ok(List::default());
        };
        match branch::at_base(system, &context.root, from, &[PATH]) {
            Ok(texts) => Ok(texts
                .first()
                .map_or_else(List::default, |(_, text)| list::read(text, self.roster))),
            Err(failed) => Err(Outcome::failed(failed)),
        }
    }
}

/// The change that the stage judges against its base: the one place where
/// it is taken from the context.
fn change(context: &Context) -> &Change {
    context.against()
}

/// Returns whether a change to this path concerns the stage.
fn watched(changed: &Changed) -> bool {
    changed.path == PATH || weakened::holds_tests(&changed.path)
}
