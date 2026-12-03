// SPDX-License-Identifier: MIT OR Apache-2.0
//! Keeps each set of paths that a builder's edges go to once, under a number.

use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;

/// The sets of paths given so far, each once, by its paths' numbers in
/// rising order, numbered in the order in which each first arrived. The
/// table is only ever looked up, never walked, so no answer depends on its
/// order.
#[derive(Clone, Default)]
pub(super) struct Sets {
    /// The number of each set.
    numbers: HashMap<Arc<[u32]>, u32>,
    /// The sets, each at its number, shared with the table.
    sets: Vec<Arc<[u32]>>,
}

/// Prints the sets in the order in which each first arrived, and never
/// the table that numbers them, whose order differs from one builder to
/// the next.
impl fmt::Debug for Sets {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_list().entries(&self.sets).finish()
    }
}

impl Sets {
    /// Returns the number of the set of `paths`, given in any order and
    /// any path twice; none where as many sets are kept already as
    /// numbers of 4 bytes count, below the one that stands for none.
    pub(super) fn number(&mut self, mut paths: Vec<u32>) -> Option<u32> {
        paths.sort_unstable();
        paths.dedup();
        if let Some(number) = self.numbers.get(paths.as_slice()) {
            return Some(*number);
        }
        let number = u32::try_from(self.sets.len())
            .ok()
            .filter(|number| *number != u32::MAX)?;
        let set: Arc<[u32]> = paths.into();
        self.numbers.insert(Arc::clone(&set), number);
        self.sets.push(set);
        Some(number)
    }

    /// Returns how many sets are kept.
    #[cfg(test)]
    pub(super) const fn len(&self) -> usize {
        self.sets.len()
    }

    /// Returns the paths of the set `number`, rising; none for a number
    /// that names no set.
    pub(super) fn paths(&self, number: u32) -> &[u32] {
        let at = usize::try_from(number).ok();
        at.and_then(|at| self.sets.get(at)).map_or(&[], |set| set)
    }
}
