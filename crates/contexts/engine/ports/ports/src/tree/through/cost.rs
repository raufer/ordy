// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a reading costs, counted by the reading itself where its tests
//! are built and nowhere else: its steps, and the most bytes that its
//! walk holds at once.
//!
//! A step is one byte that the reading takes from the listing or writes
//! into a path, and one more for each comparison of a name and each look
//! at the open folders. The listing hands an entry's path out only as a
//! [`Path`], which counts each byte that is taken of it, so that a walk
//! that takes a whole path where a name would do is counted as what it
//! is. What the walk holds is counted where it steps: the path that it
//! writes, a few words for each folder that it reads at once, and the
//! targets that it reads at once. The sorts are not counted: of the
//! entries by their paths, of a folder's names, and of the answer's
//! lists. A build that is no test's holds no counter and counts nothing.

use crate::tree::path::TreePath;

/// What the readings of one thread cost.
#[cfg(test)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::tree) struct Cost {
    /// The steps taken.
    pub(in crate::tree) steps: usize,
    /// The most bytes that a walk held at once, beside the listing and
    /// the answer.
    pub(in crate::tree) held: usize,
}

#[cfg(test)]
thread_local! {
    /// What the readings on this thread cost since it was last asked.
    static SPENT: std::cell::Cell<Cost> = const { std::cell::Cell::new(Cost { steps: 0, held: 0 }) };
}

/// Counts `steps` more steps of the reading on this thread.
#[cfg(test)]
pub(super) fn step(steps: usize) {
    SPENT.with(|spent| {
        let mut cost = spent.get();
        cost.steps += steps;
        spent.set(cost);
    });
}

/// Counts that a walk on this thread holds `bytes` now.
#[cfg(test)]
pub(super) fn hold(bytes: usize) {
    SPENT.with(|spent| {
        let mut cost = spent.get();
        cost.held = cost.held.max(bytes);
        spent.set(cost);
    });
}

/// Returns what the readings on this thread cost since the last call.
#[cfg(test)]
pub(in crate::tree) fn spent() -> Cost {
    SPENT.with(std::cell::Cell::take)
}

/// One entry's path as a reading takes it: each taking counts the bytes
/// that it hands out.
#[derive(Clone, Copy)]
pub(super) struct Path<'tree>(&'tree TreePath);

impl<'tree> Path<'tree> {
    /// Returns the path of an entry, none of its bytes taken.
    pub(super) fn of(path: &'tree TreePath) -> Self {
        Self(path)
    }

    /// Returns the whole path's bytes, each counted.
    pub(super) fn as_bytes(self) -> &'tree [u8] {
        self.after(0)
    }

    /// Returns the path's bytes after its first `skip`, each counted: the
    /// names of an entry under a folder whose own name and `/` are that
    /// long.
    pub(super) fn after(self, skip: usize) -> &'tree [u8] {
        let rest = self.0.as_bytes().get(skip..).unwrap_or_default();
        #[cfg(test)]
        step(rest.len());
        rest
    }

    /// Returns the path itself, of which no byte is taken: what an answer
    /// borrows or copies whole.
    pub(super) fn listed(self) -> &'tree TreePath {
        self.0
    }
}
