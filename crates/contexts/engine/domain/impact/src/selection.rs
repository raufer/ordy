// SPDX-License-Identifier: MIT OR Apache-2.0
//! The selection: what a change owes against each of its bases, joined, with what pulls the tests and what no test reaches.

use std::cmp::Reverse;
use std::collections::BTreeMap;

use graph::{Graph, Head};

use crate::change::{Change, tests};
use crate::owed::{Owed, Reason};
use crate::untested::untested;

/// What a change owes: its tests, each with why, what pulls them, and what
/// no test would notice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selection {
    /// How many test modules the head holds.
    pub suite: usize,
    /// The tests owed, in the order of their paths.
    pub tests: Vec<Owed>,
    /// The files that the tests' chains end at, the one that the most end
    /// at first, then by path.
    pub causes: Vec<Cause>,
    /// The files that the change touches, test modules apart, that no test
    /// reaches on any of the graphs, in the order of their paths.
    pub untested: Vec<String>,
}

/// A file that the chains of some tests end at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cause {
    /// The path of the file.
    pub start: String,
    /// How many tests' chains end at it, a test that the change touches
    /// among them where it is the file itself.
    pub tests: usize,
}

/// Returns what the change of `head` against each of its bases owes,
/// `changes` one for each base: each test that it owes against one of them,
/// with the first of its reasons, and of two that are the same the one
/// against the first base.
#[must_use]
pub fn select(head: &Graph<'_, Head>, changes: &[Change<'_, '_, '_>]) -> Selection {
    let mut owed: BTreeMap<String, (Reason, usize)> = BTreeMap::new();
    for (against, change) in changes.iter().enumerate() {
        for (path, reason) in change.owed() {
            let first = owed
                .entry(path)
                .or_insert_with(|| (reason.clone(), against));
            if reason.rank() < first.0.rank() {
                *first = (reason, against);
            }
        }
    }
    let tests_owed: Vec<Owed> = owed
        .into_iter()
        .map(|(path, (reason, against))| Owed {
            path,
            reason,
            against,
        })
        .collect();
    Selection {
        suite: tests(head).count(),
        causes: causes(&tests_owed),
        tests: tests_owed,
        untested: untested(head, changes),
    }
}

/// Returns the files that the chains of `owed` end at, each with how many.
fn causes(owed: &[Owed]) -> Vec<Cause> {
    let mut pulled: BTreeMap<&str, usize> = BTreeMap::new();
    for test in owed {
        let start = match &test.reason {
            Reason::Changed => test.path.as_str(),
            Reason::Reached { start, .. } => start.path(),
        };
        *pulled.entry(start).or_default() += 1;
    }
    let mut causes: Vec<Cause> = pulled
        .into_iter()
        .map(|(start, tests)| Cause {
            start: start.to_owned(),
            tests,
        })
        .collect();
    // The sort keeps the order of the paths between two of one count.
    causes.sort_by_key(|cause| Reverse(cause.tests));
    causes
}
