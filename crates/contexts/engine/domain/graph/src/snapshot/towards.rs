// SPDX-License-Identifier: MIT OR Apache-2.0
//! The edges of a snapshot by the file that they go to: no section keeps them, so they are derived from the edge rows, once, on the first ask.
//!
//! Three lists find them: for each file the target sets that hold it, for each
//! target set the edge rows that go to it, and for each edge row its file. Each
//! is counted out in one pass over what it lists, so deriving them takes time
//! linear in the edge rows and the target sets' files, and as many numbers of 4
//! bytes.

use super::layout::Section;
use super::read::{Sections, between, place};

#[cfg(test)]
thread_local! {
    /// How many times the edges by their target were derived on this thread.
    static DERIVED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Returns how many times the edges by their target were derived on this
/// thread, and starts the count again.
#[cfg(test)]
pub(super) fn derived() -> usize {
    DERIVED.with(std::cell::Cell::take)
}

/// The edges of one snapshot by the file that they go to.
#[derive(Clone, Debug, Default)]
pub(crate) struct Towards {
    /// For each file, where the target sets that hold it start in `sets`, and
    /// where the last file's end.
    set_offsets: Vec<u32>,
    /// The target sets that hold each file, rising.
    sets: Vec<u32>,
    /// For each target set, where the edge rows that go to it start in `rows`,
    /// and where the last target set's end.
    row_offsets: Vec<u32>,
    /// The edge rows that go to each target set, rising.
    rows: Vec<u32>,
    /// For each edge row, the file that its edges go from.
    sources: Vec<u32>,
}

impl Towards {
    /// Returns the edges of `sections`, a snapshot's that was opened or
    /// frozen, by the file that they go to; none where a list of them is
    /// longer than a number of 4 bytes counts, which no snapshot's is.
    pub(crate) fn of(sections: &Sections<'_>) -> Self {
        #[cfg(test)]
        DERIVED.with(|count| count.set(count.get() + 1));
        Self::derived(sections).unwrap_or_default()
    }

    /// Returns the three lists, each counted out in one pass.
    fn derived(sections: &Sections<'_>) -> Option<Self> {
        let files = sections.bytes(Section::Kinds).len();
        let set_starts = sections.numbers(Section::TargetOffsets);
        let set_files = sections.numbers(Section::TargetFiles);
        let row_starts = sections.numbers(Section::RowOffsets);
        let row_sets = sections.numbers(Section::RowTargets);
        let sets = set_starts.len().saturating_sub(1);
        let by_file = (0..sets).flat_map(|set| {
            let range = between(set_starts, set).unwrap_or_default();
            let members = set_files.get(range).unwrap_or_default();
            members.iter().map(move |file| (place(file.get()), set))
        });
        let (set_offsets, held) = counted(files, set_files.len(), by_file)?;
        let by_set = row_sets
            .iter()
            .enumerate()
            .map(|(row, set)| (place(set.get()), row));
        let (row_offsets, rows) = counted(sets, row_sets.len(), by_set)?;
        let mut sources = Vec::with_capacity(row_sets.len());
        for file in 0..files {
            let range = between(row_starts, file)?;
            let file = u32::try_from(file).ok()?;
            sources.extend(range.map(|_| file));
        }
        Some(Self {
            set_offsets,
            sets: held,
            row_offsets,
            rows,
            sources,
        })
    }

    /// Returns the target sets that hold `file`, rising.
    pub(crate) fn sets_of(&self, file: usize) -> &[u32] {
        span(&self.set_offsets, &self.sets, file)
    }

    /// Returns the edge rows that go to `set`, rising.
    pub(crate) fn rows_of(&self, set: usize) -> &[u32] {
        span(&self.row_offsets, &self.rows, set)
    }

    /// Returns the file that the edges of `row` go from.
    pub(crate) fn source(&self, row: usize) -> Option<u32> {
        self.sources.get(row).copied()
    }
}

/// Returns the items of `items` that `offsets` bound at `at`.
fn span<'list>(offsets: &[u32], items: &'list [u32], at: usize) -> &'list [u32] {
    let start = offsets.get(at).map(|start| place(*start));
    let end = offsets.get(at.saturating_add(1)).map(|end| place(*end));
    match (start, end) {
        (Some(start), Some(end)) => items.get(start..end).unwrap_or_default(),
        _ => &[],
    }
}

/// Returns `pairs`, each a key below `keys` and an item, `total` of them,
/// counted out by their key: for each key where its items start, and where
/// the last key's end; then the items, those of one key in the order of
/// `pairs`. None where a number is past what 4 bytes count.
fn counted(
    keys: usize,
    total: usize,
    pairs: impl Iterator<Item = (usize, usize)> + Clone,
) -> Option<(Vec<u32>, Vec<u32>)> {
    let mut offsets = vec![0_u32; keys.checked_add(1)?];
    for (key, _) in pairs.clone() {
        let count = offsets.get_mut(key.checked_add(1)?)?;
        *count = count.checked_add(1)?;
    }
    let mut sum = 0_u32;
    for offset in &mut offsets {
        sum = sum.checked_add(*offset)?;
        *offset = sum;
    }
    let mut next = offsets.clone();
    let mut items = vec![0_u32; total];
    for (key, item) in pairs {
        let slot = next.get_mut(key)?;
        *items.get_mut(place(*slot))? = u32::try_from(item).ok()?;
        *slot = slot.checked_add(1)?;
    }
    Some((offsets, items))
}
