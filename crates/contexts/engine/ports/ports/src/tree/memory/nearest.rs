// SPDX-License-Identifier: MIT OR Apache-2.0
//! The order in which the revisions in memory offer the branches of a
//! remote that has no default branch: the nearest to `HEAD` first.

use super::MemoryRevisions;
use crate::tree::port::Revisions;

impl MemoryRevisions {
    /// Returns `branches`, the nearest to `HEAD` first, as
    /// [`DefaultBase::Absent`](crate::tree::port::DefaultBase::Absent) orders them: by the fewest commits that
    /// `HEAD` reaches and a merge base of the branch and `HEAD` does not; a
    /// branch with no merge base, or each where `HEAD` names no commit,
    /// last; and those as near as each other in their order.
    pub(super) fn nearest_first(&self, mut branches: Vec<String>) -> Vec<String> {
        let head = self.commit("HEAD").map(|head| self.reached(&head)).ok();
        let distance = |branch: &String| {
            let head = head.as_ref()?;
            let bases = self.merge_bases(branch, "HEAD").ok()?;
            bases
                .iter()
                .map(|base| head.difference(&self.reached(base)).count())
                .min()
        };
        branches.sort_by_cached_key(|branch| distance(branch).unwrap_or(usize::MAX));
        branches
    }
}
