// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a change may do to a copy, from the copy's pin as the base of the
//! change holds it and as the change holds it.
//!
//! A copy **moved** when the `commit` of its pin differs from the base's, or
//! when the base holds no pin for it that reads: its files and its rows then
//! change as its commit brings them. A change that touches a pin and leaves
//! its `commit` as it was moves nothing.
//!
//! While the `commit` **stands**, the copy is as its base holds it, but for
//! the files that the pin's `omitted` names: an entry added lets its one file
//! leave the copy, and an entry taken away lets that one file come. Nothing
//! else of a standing pin changes: its `repository`, its `tag`, and the
//! `bytes` and the `sha256` of an entry each stand with the commit.
//!
//! A `commit` moves with its `tag`. A pin moves from one release to another,
//! so a commit that moves under a tag that stands is either a mistake or a
//! release that upstream gave another commit, and a person should see both.
//!
//! A copy with no pin that reads may not change at all: its pin's faults are
//! findings of their own.

use crate::finding::Finding;
use crate::upstream::ledger::LINT;
use crate::upstream::pin::Pin;

/// Names what a change may do to the files and the rows of one copy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Leave {
    /// The copy moved: its files and its rows change as its commit brings
    /// them.
    Moved,
    /// The pin's `commit` stands, or the copy has no pin that reads.
    Stands {
        /// The files that the change may take out of the copy: each path
        /// that the pin's `omitted` gained.
        may_leave: Vec<String>,
        /// The files that the change may bring to the copy: each path that
        /// the pin's `omitted` lost.
        may_come: Vec<String>,
    },
}

impl Leave {
    /// Returns the leave of a copy of which nothing may change.
    #[must_use]
    pub const fn none() -> Self {
        Self::Stands {
            may_leave: Vec::new(),
            may_come: Vec::new(),
        }
    }

    /// Returns whether the change may take `file` out of the copy; `file`
    /// is a path from the copy's folder.
    #[must_use]
    pub fn lets_leave(&self, file: &str) -> bool {
        match self {
            Self::Moved => true,
            Self::Stands { may_leave, .. } => may_leave.iter().any(|path| path == file),
        }
    }

    /// Returns whether the change may bring `file` to the copy, or change
    /// it; `file` is a path from the copy's folder.
    #[must_use]
    pub fn lets_come(&self, file: &str) -> bool {
        match self {
            Self::Moved => true,
            Self::Stands { may_come, .. } => may_come.iter().any(|path| path == file),
        }
    }
}

/// Returns what a change may do to a copy whose pin was `was` at the base
/// and is `now` in the change; each is none where no pin reads.
#[must_use]
pub fn leave(was: Option<&Pin>, now: Option<&Pin>) -> Leave {
    match (was, now) {
        (Some(_) | None, None) => Leave::none(),
        (None, Some(_)) => Leave::Moved,
        (Some(was), Some(now)) if was.commit != now.commit => Leave::Moved,
        (Some(was), Some(now)) => {
            let gained = |from: &Pin, to: &Pin| -> Vec<String> {
                to.omitted
                    .iter()
                    .filter(|entry| from.omitted.iter().all(|other| other.path != entry.path))
                    .map(|entry| entry.path.clone())
                    .collect()
            };
            Leave::Stands {
                may_leave: gained(was, now),
                may_come: gained(now, was),
            }
        }
    }
}

/// Returns a finding for each thing that the change against `base` does to
/// the pin at `path` and that its `commit` does not admit: a `commit` moved
/// under a `tag` that stands; and, under a `commit` that stands, a
/// `repository` or a `tag` changed, or the `bytes` or the `sha256` of a file
/// that the pin leaves out.
#[must_use]
pub fn held(base: &str, path: &str, was: &Pin, now: &Pin) -> Vec<Finding> {
    if was.commit != now.commit {
        if was.tag != now.tag {
            return Vec::new();
        }
        return vec![Finding::new(
            LINT,
            path,
            now.lines.commit,
            &format!(
                "The change against `{base}` moves the pin's `commit` and leaves its `tag` at `{}`.",
                now.tag
            ),
            "Move `tag` to the release that the commit is, or restore `commit`; a pin moves from one release to another, and a release's tag names one commit.",
        )];
    }
    let mut findings = Vec::new();
    for (key, before, after, line) in [
        (
            "repository",
            &was.repository,
            &now.repository,
            now.lines.repository,
        ),
        ("tag", &was.tag, &now.tag, now.lines.tag),
    ] {
        if before != after {
            findings.push(Finding::new(
                LINT,
                path,
                line,
                &format!(
                    "The change against `{base}` changes the pin's `{key}` from `{before}` to `{after}`, and its `commit` is as it was."
                ),
                &format!(
                    "Restore `{key}`; while its `commit` is as it was, a pin changes only in the entries of `omitted`."
                ),
            ));
        }
    }
    for entry in &now.omitted {
        let Some(before) = was.omitted.iter().find(|other| other.path == entry.path) else {
            continue;
        };
        let changed = match (before.bytes != entry.bytes, before.sha256 != entry.sha256) {
            (false, false) => continue,
            (true, false) => "`bytes`",
            (false, true) => "`sha256`",
            (true, true) => "`bytes` and the `sha256`",
        };
        findings.push(Finding::new(
            LINT,
            path,
            entry.line,
            &format!(
                "The change against `{base}` changes the {changed} of `{}`, a file that the pin leaves out, and the pin's `commit` is as it was.",
                entry.path
            ),
            "Restore the entry; a file of one commit has one size and one SHA-256.",
        ));
    }
    findings
}

#[cfg(test)]
mod tests;
