// SPDX-License-Identifier: MIT OR Apache-2.0
//! `CHANGE-003`: each entry under `releases/` has its form, and
//! `CHANGELOG.md` is what the entries give.
//!
//! The page is written by `cargo xtask release` from the entries, and
//! nobody edits it. So with one entry or more, the committed page is the
//! text that [`page`] gives for them, to the byte; and with no entry there
//! is no page: one that exists is a finding. An entry that does not read is
//! a finding of its own, and the page is then held to nothing, since what
//! it should say is not known.
//!
//! What is under `releases/` and opens with `.` is a file that a system or
//! an editor leaves in a folder, and is no entry.

use std::path::Path;

use crate::changelog::release::entry::{self, Entry};
use crate::changelog::release::page::page;
use crate::changelog::release::{FOLDER, PAGE};
use crate::finding::Finding;
use crate::system::System;

/// The id of a release's data that does not agree.
pub const LINT: &str = "CHANGE-003";

/// What mends a release's data: nobody writes it by hand.
const FIX: &str = "Restore `CHANGELOG.md` and the entries under `releases/` as `cargo xtask release` wrote them: the command alone writes them, and nobody edits either.";

/// Reads every entry under `releases/` of the repository at `root`, and
/// returns the entries with one finding for each file there that is no
/// entry.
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
        let read = system
            .read(&file)
            .map_err(|_| entry::Fault {
                line: 1,
                why: format!("`{path}` is not a file of UTF-8 text, so it is no release's entry."),
            })
            .and_then(|text| entry::read(&name, &text));
        match read {
            Ok(entry) => entries.push(entry),
            Err(fault) => findings.push(Finding::new(LINT, &path, fault.line, &fault.why, FIX)),
        }
    }
    (entries, findings)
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
                "Remove `{PAGE}`: `cargo xtask release` writes it at the first release, from that release's entry."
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
            FIX,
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
        FIX,
    )]
}

#[cfg(test)]
mod tests;
