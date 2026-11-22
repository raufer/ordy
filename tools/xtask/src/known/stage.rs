// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stage `known`: it judges the list's form, and the change against its
//! base for `KNOWN-001` and `TEST-016`.

use crate::changed::{Change, Changed};
use crate::context::Context;
use crate::finding::Outcome;
use crate::known::list::{self, List, PATH, Producer};
use crate::known::{branch, growth, weakened};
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
