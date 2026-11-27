// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stage `guides`: what it reads of the tree and of the base, and the
//! findings of every lint on the guides that a change's scope judges.

use std::collections::BTreeSet;

use crate::base;
use crate::changed::Change;
use crate::context::Context;
use crate::finding::Finding;
use crate::finding::{Outcome, ToolFailure};
use crate::stage::{Decision, Kind, Stage};
use crate::stages::guides::roster::Guide;
use crate::stages::guides::standing::{moved, prose, tiers};
use crate::stages::guides::tree::{Tree, hub_path};
use crate::stages::guides::{
    NO_COMMIT, Scope, allowance, beside, claims, roster, shape, skills, watched, words,
};
use crate::system::System;

/// What the stage reads of the base, as a failure of git names it.
const READING: &str = "the hubs' text at the base, which tells which hub the change grew,";

/// The stage that holds every hub true, in its form and inside its allowance.
#[derive(Clone, Copy, Debug)]
pub struct Guides;

impl Stage for Guides {
    fn name(&self) -> &'static str {
        "guides"
    }

    fn kind(&self) -> Kind {
        Kind::Lint
    }

    fn decide(&self, context: &Context) -> Decision {
        match &context.change {
            Change::Unknown(_) => Decision::Run,
            Change::Known { paths, .. }
                if paths.iter().any(watched) =>
            {
                Decision::Run
            }
            Change::Known { .. } => Decision::Skip(context.change.untouched(
                "no hub, no `CLAUDE.md`, no skill, pattern or rule card, no skill or command file of a harness, no file at the top that `GUIDE-001` reads, not `crates/map.toml`, no manifest, no Rust file and no Python source of the member, and deletes nothing",
            )),
        }
    }

    fn run(&self, context: &Context, system: &dyn System) -> Outcome {
        let tree = match Tree::read(context, system) {
            Ok(tree) => tree,
            Err(failed) => return Outcome::failed(failed),
        };
        let others = match roster::read(&tree, context, system) {
            Ok(others) => others,
            Err(failed) => return Outcome::failed(failed),
        };
        let named = match roster::top_files(&tree, context, system) {
            Ok(top) => [others.clone(), top].concat(),
            Err(failed) => return Outcome::failed(failed),
        };
        let mut outcome = Outcome::default();
        let grown = grown(&tree, context, system).unwrap_or_else(|failed| {
            outcome.failures.push(failed);
            BTreeSet::new()
        });
        let scope = Scope::of(&context.change);
        outcome
            .findings
            .extend(claims::findings(&tree, &scope, &named, context, system));
        outcome
            .findings
            .extend(allowance::findings(&tree, &scope, &grown));
        outcome.findings.extend(shape::findings(&tree, &scope));
        outcome.findings.extend(beside::findings(&tree, &scope));
        outcome
            .findings
            .extend(skills::form::findings(&tree, &others));
        outcome
            .findings
            .extend(skills::reserved::findings(&tree, context, system));
        outcome.findings.extend(skills::loaded::findings(&others));
        outcome.findings.extend(said(&tree, &scope, &others));
        match moved::findings(&tree, context, system) {
            Ok(found) => outcome.findings.extend(found),
            Err(failed) => outcome.failures.push(failed),
        }
        outcome
            .findings
            .extend(words::owner::findings(&tree, &scope));
        outcome
            .findings
            .extend(words::names::findings(&tree, &scope, context, system));
        outcome
    }

    fn detail(&self, context: &Context) -> Option<String> {
        Some(match &context.change {
            Change::Unknown(_) => "The changed set is unknown, so it judged every hub.".to_owned(),
            Change::Known { from, .. } if from == NO_COMMIT => {
                "The repository holds no commit, so it judged every hub.".to_owned()
            }
            Change::Known { .. } if claims::held::touches_code(&context.change) => {
                "It judged the hubs above each changed path, and the hubs owed there; and, since the change touches a Rust or Python file, what every hub names as holding a rule.".to_owned()
            }
            Change::Known { .. } => {
                "It judged the hubs above each changed path, and the hubs owed there.".to_owned()
            }
        })
    }
}

/// The findings of what a guide's text says, whatever the guide: a date, a
/// to-do mark or a promise in its prose, and a command that the guard
/// refuses among those it prescribes; over the hubs that `scope` judges and
/// each of `others`.
pub(super) fn said(tree: &Tree, scope: &Scope, others: &[Guide]) -> Vec<Finding> {
    let hubs = tree
        .hubs
        .iter()
        .filter(|(folder, _)| scope.covers(folder))
        .map(|(folder, text)| Guide::hub(&hub_path(folder), text));
    hubs.chain(others.iter().cloned())
        .flat_map(|guide| {
            let mut found = prose::findings(&guide);
            found.extend(tiers::findings(&guide));
            found
        })
        .collect()
}

/// The folders of the hubs that the change grew: more characters than at
/// the base, or none there. None when the change is unknown. Under `--all`
/// the change is the one measured against the base.
///
/// # Errors
///
/// Returns git's failure when the base cannot be read.
fn grown(
    tree: &Tree,
    context: &Context,
    system: &dyn System,
) -> Result<BTreeSet<String>, ToolFailure> {
    let Change::Known { from, paths, .. } = context.against() else {
        return Ok(BTreeSet::new());
    };
    let changed: Vec<(&str, String)> = tree
        .hubs
        .keys()
        .map(|folder| (folder.as_str(), hub_path(folder)))
        .filter(|(_, path)| paths.iter().any(|changed| changed.path == *path))
        .collect();
    if from == NO_COMMIT {
        return Ok(changed
            .iter()
            .map(|(folder, _)| (*folder).to_owned())
            .collect());
    }
    let wanted: Vec<&str> = changed.iter().map(|(_, path)| path.as_str()).collect();
    let before = base::texts(system, &context.root, from, &wanted, READING)?;
    Ok(changed
        .iter()
        .filter(|(folder, path)| {
            let now = tree
                .hubs
                .get(*folder)
                .map_or(0, |text| text.chars().count());
            before
                .iter()
                .find(|(old, _)| old == path)
                .is_none_or(|(_, text)| now > text.chars().count())
        })
        .map(|(folder, _)| (*folder).to_owned())
        .collect())
}
