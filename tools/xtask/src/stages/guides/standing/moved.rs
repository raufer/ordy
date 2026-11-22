// SPDX-License-Identifier: MIT OR Apache-2.0
//! `GUIDE-011`: a change that removes or moves a file brings the hub
//! nearest above it, or a commit of the branch says why not, so that a hub
//! does not go on describing a part as it was.
//!
//! The change is the one measured against the base ([`Context::against`]).
//! A file that it
//! removes owes the hub nearest above its place: the hub of its folder, or
//! of the first folder above that holds one. Git is asked which removed file
//! is another one's old place (`git diff --name-status -z -M`, its own
//! pairing by likeness), and a file moved so owes the hub nearest above its
//! new place too. A hub is answered for when it is in the change and is not
//! removed by it, or when a commit of the branch carries the trailer
//! `Guides-Ack: <hub's path>, <reason>`, read by the one reader of a
//! branch's trailers ([`branch`]); one trailer answers for every file under
//! its hub.
//!
//! Three kinds of file are not held, each because another lint holds it: a
//! file under a folder named `tests`, or named `tests.rs`, whose tests are
//! `TEST-016`'s, with a trailer of their own; a file under `upstream/`,
//! which `UPSTREAM-001` holds against its pin; and a file under `changes/`,
//! which waits there for a release, and whose leaving `CHANGE-002` holds.
//! Not held either: a public
//! name that a change renames in a file that stays, which needs the reader
//! of syntax; a file that git does not pair, which is a removal alone; and
//! anything outside git, or in a repository with no commit, where no change
//! is measured.

use std::collections::{BTreeMap, BTreeSet};

use crate::changed::{Change, git};
use crate::changelog::form;
use crate::context::Context;
use crate::finding::{Finding, ToolFailure};
use crate::known::branch::{self, Named, Spelling};
use crate::stages::guides::NO_COMMIT;
use crate::stages::guides::tree::{Tree, hub_path, of_tests};
use crate::system::System;
use crate::upstream;

/// The lint's id.
pub const LINT: &str = "GUIDE-011";

/// The trailer that answers for a hub that a change does not bring.
pub const ACK: &str = "Guides-Ack";

/// What this file reads from git, as a failure of git names it.
const READING: &str = "what the change moves";

/// Returns whether `GUIDE-011` holds a file at `path`, from the top: any
/// file but one of a part's tests, one under `upstream/` and one under
/// `changes/`.
#[must_use]
pub fn held(path: &str) -> bool {
    let under = |folder: &str| {
        path.strip_prefix(folder)
            .is_some_and(|rest| rest.starts_with('/'))
    };
    !of_tests(path) && !under(upstream::FOLDER) && !under(form::FOLDER)
}

/// Returns `GUIDE-011`'s findings for the change that `context` holds
/// against its base.
///
/// # Errors
///
/// Returns git's failure when the moved files or the branch's trailers
/// cannot be read.
pub fn findings(
    tree: &Tree,
    context: &Context,
    system: &dyn System,
) -> Result<Vec<Finding>, ToolFailure> {
    let Change::Known { from, paths, .. } = context.against() else {
        return Ok(Vec::new());
    };
    let gone: Vec<&str> = paths
        .iter()
        .filter(|changed| changed.deleted && held(&changed.path))
        .map(|changed| changed.path.as_str())
        .collect();
    if from == NO_COMMIT || gone.is_empty() {
        return Ok(Vec::new());
    }
    let listing = git(
        system,
        &context.root,
        &["diff", "--name-status", "-z", "-M", "--relative", from],
        READING,
    )?;
    let moves = moves(&listing.stdout);
    let mut owed: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for path in gone {
        let (what, places) = match moves.get(path) {
            Some(to) if held(to) => (format!("moves `{path}` to `{to}`"), vec![path, to.as_str()]),
            Some(to) => (format!("moves `{path}` to `{to}`"), vec![path]),
            None => (format!("removes `{path}`"), vec![path]),
        };
        for hub in places
            .into_iter()
            .filter_map(|place| hub_above(tree, place))
        {
            owed.entry(hub).or_default().insert(what.clone());
        }
    }
    let brought: BTreeSet<&str> = paths
        .iter()
        .filter(|changed| !changed.deleted)
        .map(|changed| changed.path.as_str())
        .collect();
    owed.retain(|hub, _| !brought.contains(hub_path(hub).as_str()));
    if owed.is_empty() {
        return Ok(Vec::new());
    }
    let trailers = branch::trailers_of(system, &context.root, from, &[ACK])?;
    Ok(owed
        .iter()
        .filter_map(|(hub, what)| {
            let path = hub_path(hub);
            let name = format!("{path},");
            match branch::named(&trailers, ACK, &name, Spelling::Exact) {
                Named::WithReason => None,
                Named::WithoutReason => Some(Finding::new(
                    LINT,
                    &path,
                    1,
                    &format!("A `{ACK}` trailer of the branch names this hub and gives no reason, and the change {}", told(what)),
                    &format!("Say after the comma why the hub needs no change: `{ACK}: {path}, <reason>`"),
                )),
                Named::No => Some(Finding::new(
                    LINT,
                    &path,
                    1,
                    &format!("The change {}, and this hub, the nearest above, is not in the change: what it says of its part may no longer hold", told(what)),
                    &format!("Read the hub against the change and commit what it must say now; or, where it says nothing that the change makes false, add the trailer `{ACK}: {path}, <reason>` to a commit of the branch"),
                )),
            }
        })
        .collect())
}

/// What the change did under one hub, as a finding says it: the first of
/// `what`, and how many more.
fn told(what: &BTreeSet<String>) -> String {
    let first = what.first().map_or("", String::as_str);
    match what.len().saturating_sub(1) {
        0 => first.to_owned(),
        more => format!("{first}, and removes or moves {more} more file(s) under this hub"),
    }
}

/// The folder of the hub nearest above the file at `path`: of its folder,
/// or of the first folder above that holds a hub.
fn hub_above(tree: &Tree, path: &str) -> Option<String> {
    let mut folder = path.rsplit_once('/').map_or("", |(folder, _)| folder);
    loop {
        if tree.hubs.contains_key(folder) {
            return Some(folder.to_owned());
        }
        if folder.is_empty() {
            return None;
        }
        folder = folder.rsplit_once('/').map_or("", |(above, _)| above);
    }
}

/// Reads what `git diff --name-status -z -M` printed: each old path that
/// git pairs with a new one, a rename, with its new path. A copy leaves its
/// source where it was, and is none.
fn moves(listing: &str) -> BTreeMap<String, String> {
    let mut fields = listing.split('\0').filter(|field| !field.is_empty());
    let mut found = BTreeMap::new();
    while let Some(status) = fields.next() {
        let paired = status.starts_with(['R', 'C']);
        let Some(first) = fields.next() else {
            break;
        };
        if !paired {
            continue;
        }
        let Some(second) = fields.next() else {
            break;
        };
        if status.starts_with('R') {
            found.insert(first.to_owned(), second.to_owned());
        }
    }
    found
}

#[cfg(test)]
mod tests;
