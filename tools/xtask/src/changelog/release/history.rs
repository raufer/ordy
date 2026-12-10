// SPDX-License-Identifier: MIT OR Apache-2.0
//! `CHANGE-004`: a released entry is history.
//!
//! Against its base, a change leaves every entry that the base holds as it
//! is: it alters none and removes none, so that what a release recorded
//! stays what it recorded. It adds one entry at most, the entry of its own
//! release, and that entry's version is above every entry that it leaves.
//! No file of `changes/` waits where it adds one: a release gathers every
//! waiting file, so a file that waits there landed after the release was
//! prepared, with a merge of the base, and would ship unsaid.
//!
//! The lint reads the changed set alone: a path under `releases/` that the
//! base holds and that is in the changed set was altered or removed, since
//! the changed set is what differs from the base. The one alteration that
//! `docs/versioning.md` foresees, the mark of a release that was yanked, is
//! not built.

use std::collections::BTreeSet;

use crate::changed::Changed;
use crate::changelog::release::FOLDER;
use crate::changelog::release::entry::Entry;
use crate::finding::Finding;

/// The id of a change that rewrites a release.
pub const LINT: &str = "CHANGE-004";

/// What mends a change that adds an entry while a file waits beside it.
const WAITING: &str = "Prepare the release again from the current `main`: `cargo xtask release` gathers every file that waits there, those that landed since the release was prepared among them.";

/// What mends a change that alters, removes or misplaces an entry.
const FIX: &str = "Restore each entry as the base holds it, and add none but the entry of the change's own release, which `cargo xtask release` writes above every release before it.";

/// Returns whether `path`, from the root, is where an entry lies: directly
/// under `releases/`, with a name that does not open with `.`.
#[must_use]
pub fn is_entry(path: &str) -> bool {
    path.strip_prefix(FOLDER)
        .and_then(|rest| rest.strip_prefix('/'))
        .is_some_and(|name| !name.is_empty() && !name.contains('/') && !name.starts_with('.'))
}

/// Returns each entry's path that the change adds: one of `paths` that the
/// base does not hold, by `holds`, and that the tree does.
#[must_use]
pub fn added<'a>(paths: &'a [Changed], holds: &BTreeSet<String>) -> Vec<&'a str> {
    paths
        .iter()
        .filter(|changed| {
            is_entry(&changed.path) && !changed.deleted && !holds.contains(&changed.path)
        })
        .map(|changed| changed.path.as_str())
        .collect()
}

/// Returns the findings of the change against `base`: one for each entry
/// of the base that it alters or removes, one for each entry that it adds
/// beyond the first, and one for an added entry that is not above every
/// other. `paths` is the changed set, `holds` the changed paths that the
/// base holds, and `entries` the entries that the tree holds.
#[must_use]
pub fn findings(
    base: &str,
    paths: &[Changed],
    holds: &BTreeSet<String>,
    entries: &[Entry],
) -> Vec<Finding> {
    let mut found: Vec<Finding> = paths
        .iter()
        .filter(|changed| is_entry(&changed.path) && holds.contains(&changed.path))
        .map(|changed| {
            let did = if changed.deleted { "removes" } else { "alters" };
            Finding::new(
                LINT,
                &changed.path,
                1,
                &format!(
                    "The change against `{base}` {did} this entry, which the base holds: a released entry is history."
                ),
                FIX,
            )
        })
        .collect();
    let added = added(paths, holds);
    let Some(first) = added.first() else {
        return found;
    };
    found.extend(added.iter().skip(1).map(|path| {
        Finding::new(
            LINT,
            path,
            1,
            &format!(
                "The change against `{base}` adds this entry and `{first}`: a change adds the entry of one release at most."
            ),
            FIX,
        )
    }));
    let path = |entry: &Entry| format!("{FOLDER}/{}.toml", entry.version);
    let kept = entries
        .iter()
        .filter(|entry| !added.contains(&path(entry).as_str()))
        .max_by_key(|entry| entry.version);
    if let (Some(kept), [only]) = (kept, added.as_slice())
        && let Some(release) = entries.iter().find(|entry| path(entry) == *only)
        && release.version <= kept.version
    {
        found.push(Finding::new(
            LINT,
            only,
            1,
            &format!(
                "The change against `{base}` adds the entry of `{}`, and the tree holds the entry of `{}`: a release is numbered above every release before it.",
                release.version, kept.version
            ),
            FIX,
        ));
    }
    found
}

/// Returns the finding of each entry that the change against `base` adds,
/// of the paths `added`, while files of `changes/` wait at its head, the
/// paths `waiting`: the release would ship their changes while its entry
/// and `CHANGELOG.md` leave them out.
#[must_use]
pub fn waiting(base: &str, added: &[&str], waiting: &[&str]) -> Vec<Finding> {
    if waiting.is_empty() {
        return Vec::new();
    }
    let named: Vec<String> = waiting.iter().map(|path| format!("`{path}`")).collect();
    added
        .iter()
        .map(|path| {
            Finding::new(
                LINT,
                path,
                1,
                &format!(
                    "The change against `{base}` adds this entry while files of `changes/` still wait beside it, {}: a release gathers every waiting file, so these landed after it was prepared, and it would ship their changes while its entry and `CHANGELOG.md` leave them out.",
                    named.join(", ")
                ),
                WAITING,
            )
        })
        .collect()
}

#[cfg(test)]
mod tests;
