// SPDX-License-Identifier: MIT OR Apache-2.0
//! The edges into each external package: no section keeps them by their package, so they are derived from the edges by their file, once, on the first ask.
//!
//! Two lists find them: for each package where its edges start, and the
//! edges, each by its place among the edges by their file. They are
//! counted out in one pass over the edges, so deriving them takes time
//! linear in the edges and in the packages, and as many numbers of 4
//! bytes.

use super::layout::Section;
use super::read::{Sections, place};

#[cfg(test)]
thread_local! {
    /// How many times the edges into each package were derived on this thread.
    static DERIVED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Returns how many times the edges into each package were derived on
/// this thread, and starts the count again.
#[cfg(test)]
pub(super) fn derived() -> usize {
    DERIVED.with(std::cell::Cell::take)
}

/// The edges of one snapshot into each external package.
#[derive(Clone, Debug, Default)]
pub(crate) struct Entering {
    /// For each package, where its edges start in `edges`, and where the
    /// last package's end.
    offsets: Vec<u32>,
    /// The edges into each package, each by its place among the edges by
    /// their file, rising: so by their file, then their hop word.
    edges: Vec<u32>,
}

impl Entering {
    /// Returns the edges of `sections`, a snapshot's that was opened or
    /// frozen, into each external package; none where a list of them is
    /// longer than a number of 4 bytes counts, which no snapshot's is.
    pub(crate) fn of(sections: &Sections<'_>) -> Self {
        #[cfg(test)]
        DERIVED.with(|count| count.set(count.get() + 1));
        Self::derived(sections).unwrap_or_default()
    }

    /// Returns the two lists, counted out in one pass.
    fn derived(sections: &Sections<'_>) -> Option<Self> {
        let packages = sections
            .numbers(Section::ExternalNameOffsets)
            .len()
            .saturating_sub(1);
        let targets = sections.numbers(Section::ExternalTargets);
        let mut offsets = vec![0_u32; packages.checked_add(1)?];
        for package in targets {
            let count = offsets.get_mut(place(package.get()).checked_add(1)?)?;
            *count = count.checked_add(1)?;
        }
        let mut sum = 0_u32;
        for offset in &mut offsets {
            sum = sum.checked_add(*offset)?;
            *offset = sum;
        }
        let mut next = offsets.clone();
        let mut edges = vec![0_u32; targets.len()];
        for (edge, package) in targets.iter().enumerate() {
            let slot = next.get_mut(place(package.get()))?;
            *edges.get_mut(place(*slot))? = u32::try_from(edge).ok()?;
            *slot = slot.checked_add(1)?;
        }
        Some(Self { offsets, edges })
    }

    /// Returns the edges into `package`, each by its place among the edges
    /// by their file, rising.
    pub(crate) fn edges_into(&self, package: usize) -> &[u32] {
        let start = self.offsets.get(package).map(|start| place(*start));
        let end = self
            .offsets
            .get(package.saturating_add(1))
            .map(|end| place(*end));
        match (start, end) {
            (Some(start), Some(end)) => self.edges.get(start..end).unwrap_or_default(),
            _ => &[],
        }
    }
}
