// SPDX-License-Identifier: MIT OR Apache-2.0
//! `CHANGE-003`: each entry under `releases/` has its form, and what the
//! entries give is what the tree holds: `CHANGELOG.md`, and the program's
//! version.
//!
//! - An entry reads ([`gathered`]). What is under `releases/` and opens
//!   with `.` is a file that a system or an editor leaves in a folder, and
//!   is no entry; a symbolic link there is never read through, and is a
//!   finding.
//! - An entry whose version is a patch above the release before it holds
//!   no change that states `breaks = true` ([`patches`]): what breaks is
//!   released in a minor. An alpha promises nothing beyond its reference
//!   pages, so the release before an entry is the newest one below it that
//!   is no alpha, and a release above its own alphas alone is a patch of
//!   none.
//! - `CHANGELOG.md` is the text that [`page`] gives for the entries, to the
//!   byte, and no symbolic link; with no entry there is no page, and one
//!   that exists is a finding ([`held`]). `cargo xtask gen` writes it, and
//!   nobody edits it.
//! - With an entry, the program's version is the newest entry's
//!   ([`program`]), so that a release which stopped half-way is found.
//!
//! An entry that does not read is a finding of its own, and nothing is then
//! held to the entries, since what they give is not known.

use std::path::Path;

use crate::changelog::release::entry::{self, Entry};
use crate::changelog::release::page::page;
use crate::changelog::release::version::Version;
use crate::changelog::release::{FOLDER, PAGE};
use crate::finding::Finding;
use crate::system::System;

/// The id of a release's data that does not agree.
pub const LINT: &str = "CHANGE-003";

/// What mends an entry that does not read.
const RESTORE: &str = "Restore the entry as its release wrote it: `cargo xtask release` alone writes an entry, and a released one is never edited.";

/// What mends a page that is not what the entries give.
const WRITE: &str =
    "Run `cargo xtask gen`, which writes `CHANGELOG.md` again from the entries; nobody edits it.";

/// Returns the finding for a symbolic link at `path`, where release data
/// lies.
#[must_use]
pub fn linked(path: &str) -> Finding {
    Finding::new(
        LINT,
        path,
        1,
        &format!("`{path}` is a symbolic link, and a release's data is never read through a link."),
        "Put the file itself at this path.",
    )
}

/// Reads every entry under `releases/` of the repository at `root`, and
/// returns the entries with one finding for each thing there that is no
/// entry: a link, what is no file of text, and a file that has not an
/// entry's form.
#[must_use]
pub fn gathered(root: &Path, system: &dyn System) -> (Vec<Entry>, Vec<Finding>) {
    let mut entries = Vec::new();
    let mut findings = Vec::new();
    for file in system.list(&root.join(FOLDER)) {
        let Some(name) = file.file_name().map(|name| name.to_string_lossy()) else {
            continue;
        };
        if name.starts_with('.') {
            continue;
        }
        let path = format!("{FOLDER}/{name}");
        if system.is_link(&file) {
            findings.push(linked(&path));
            continue;
        }
        let read = system
            .read(&file)
            .map_err(|_| entry::Fault {
                line: 1,
                why: format!("`{path}` is not a file of UTF-8 text, so it is no release's entry."),
            })
            .and_then(|text| entry::read(&name, &text));
        match read {
            Ok(entry) => entries.push(entry),
            Err(fault) => findings.push(Finding::new(LINT, &path, fault.line, &fault.why, RESTORE)),
        }
    }
    (entries, findings)
}

/// Returns one finding for each entry that is a patch above the release
/// before it, the newest entry below it that is no alpha, and holds a
/// change that breaks.
#[must_use]
pub fn patches(entries: &[Entry]) -> Vec<Finding> {
    let mut sorted: Vec<&Entry> = entries.iter().collect();
    sorted.sort_by_key(|entry| entry.version);
    sorted
        .iter()
        .enumerate()
        .filter_map(|(at, after)| {
            let before = sorted
                .get(..at)?
                .iter()
                .rev()
                .find(|before| before.version.alpha.is_none())?;
            ((before.version.major, before.version.minor)
                == (after.version.major, after.version.minor))
                .then_some((before, after))
        })
        .filter_map(|(before, after)| {
            let breaking = after.changes.iter().find(|change| change.breaks)?;
            Some(Finding::new(
                LINT,
                &format!("{FOLDER}/{}.toml", after.version),
                1,
                &format!(
                    "The entry of `{}` is a patch above `{}`, and its change `{}` states `breaks = true`.",
                    after.version, before.version, breaking.name
                ),
                "Release what breaks in a minor: `cargo xtask release` numbers one when a waiting file states `breaks = true`. An entry that its release wrote is restored as it was.",
            ))
        })
        .collect()
}

/// Returns the finding for a program whose version, `stated` at the line
/// `at.1` of the manifest `at.0`, is not the newest entry's.
#[must_use]
pub fn program(entries: &[Entry], stated: Version, at: (&str, u32)) -> Option<Finding> {
    let newest = entries.iter().map(|entry| entry.version).max()?;
    (stated != newest).then(|| {
        Finding::new(
            LINT,
            at.0,
            at.1,
            &format!(
                "The program is at `{stated}`, and the newest release's entry is of `{newest}`."
            ),
            &format!(
                "State `{newest}` as the program's version: `cargo xtask release` raises it with the entry, and a run of it that failed says how to restore the tree."
            ),
        )
    })
}

/// Returns the finding for a page that is not what `entries` give, when it
/// is not: `committed` is the page's text, and none when the tree holds no
/// page that reads.
#[must_use]
pub fn held(entries: &[Entry], committed: Option<&str>) -> Vec<Finding> {
    if entries.is_empty() {
        if committed.is_none() {
            return Vec::new();
        }
        return vec![Finding::new(
            LINT,
            PAGE,
            1,
            &format!("`{PAGE}` exists, and no release's entry is under `{FOLDER}/`."),
            &format!(
                "Remove `{PAGE}`: it is written from the releases' entries, and there is none."
            ),
        )];
    }
    let given = page(entries);
    let Some(committed) = committed else {
        return vec![Finding::new(
            LINT,
            PAGE,
            1,
            &format!(
                "`{PAGE}` is missing, or is not UTF-8 text, and the entries under `{FOLDER}/` give one."
            ),
            WRITE,
        )];
    };
    if committed == given {
        return Vec::new();
    }
    let differs = committed
        .lines()
        .zip(given.lines())
        .position(|(has, gives)| has != gives)
        .unwrap_or_else(|| committed.lines().count().min(given.lines().count()));
    vec![Finding::new(
        LINT,
        PAGE,
        u32::try_from(differs + 1).unwrap_or(u32::MAX),
        &format!(
            "`{PAGE}` is not what the entries under `{FOLDER}/` give: it differs from this line on."
        ),
        WRITE,
    )]
}

#[cfg(test)]
mod tests;
