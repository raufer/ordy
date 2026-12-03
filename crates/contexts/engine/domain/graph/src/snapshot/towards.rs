// SPDX-License-Identifier: MIT OR Apache-2.0
//! The edges of a snapshot by the file that they go to: no section keeps them, so they are derived from the edge rows, once, on the first ask.
//!
//! Three lists find them: for each file the edge rows that go to it alone and
//! the target sets that hold it, and for each target set the edge rows that
//! go to it; each edge row listed with its file and its manner, so that the
//! edges to a file are read in one pass as those from it are. Each list is
//! counted out in one pass over what it lists, so deriving them takes time
//! linear in the edge rows and the target sets' files, and two numbers of 4
//! bytes for each edge row and one for each target set's file.

use super::layout::Section;
use super::read::{Sections, Target, between, place, target};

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

/// An edge row as the edges by their target read it: the file that its
/// edges go from, and its manner as one number.
pub(crate) type RowFrom = (u32, u32);

/// The edges of one snapshot by the file that they go to.
#[derive(Clone, Debug, Default)]
pub(crate) struct Towards {
    /// For each file, where the edge rows that go to it alone start in
    /// `alone`, and where the last file's end.
    alone_offsets: Vec<u32>,
    /// The edge rows that go to each file alone, each its file and its
    /// manner, in the order of the edge rows.
    alone: Vec<RowFrom>,
    /// For each file, where the target sets that hold it start in `sets`, and
    /// where the last file's end.
    set_offsets: Vec<u32>,
    /// The target sets that hold each file, rising.
    sets: Vec<u32>,
    /// For each target set, where the edge rows that go to it start in `rows`,
    /// and where the last target set's end.
    row_offsets: Vec<u32>,
    /// The edge rows that go to each target set, each its file and its
    /// manner, in the order of the edge rows.
    rows: Vec<RowFrom>,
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

    /// Returns the three lists and their offsets, each counted out in one
    /// pass.
    fn derived(sections: &Sections<'_>) -> Option<Self> {
        let files = sections.bytes(Section::Kinds).len();
        let set_starts = sections.numbers(Section::TargetOffsets);
        let set_files = sections.numbers(Section::TargetFiles);
        let row_starts = sections.numbers(Section::RowOffsets);
        let row_targets = sections.numbers(Section::RowTargets);
        let row_manners = sections.numbers(Section::RowManners);
        let sets = set_starts.len().saturating_sub(1);
        let rows = (0..files).flat_map(|file| {
            let range = between(row_starts, file).unwrap_or_default();
            let file = u32::try_from(file).unwrap_or(u32::MAX);
            let targets = row_targets.get(range.clone()).unwrap_or_default();
            let manners = row_manners.get(range).unwrap_or_default();
            let rows = targets.iter().zip(manners);
            rows.map(move |(to, manner)| (target(to.get()), (file, manner.get())))
        });
        let into_file = rows.clone().filter_map(|(to, source)| match to {
            Target::File(file) => Some((file, source)),
            Target::Set(_) => None,
        });
        let (alone_offsets, alone) = counted(files, into_file)?;
        let by_file = (0..sets).flat_map(|set| {
            let range = between(set_starts, set).unwrap_or_default();
            let members = set_files.get(range).unwrap_or_default();
            let set = u32::try_from(set).unwrap_or(u32::MAX);
            members.iter().map(move |file| (place(file.get()), set))
        });
        let (set_offsets, held) = counted(files, by_file)?;
        let by_set = rows.filter_map(|(to, source)| match to {
            Target::Set(set) => Some((set, source)),
            Target::File(_) => None,
        });
        let (row_offsets, rows) = counted(sets, by_set)?;
        Some(Self {
            alone_offsets,
            alone,
            set_offsets,
            sets: held,
            row_offsets,
            rows,
        })
    }

    /// Returns the edge rows that go to `file` alone, each its file and its
    /// manner.
    pub(crate) fn rows_alone(&self, file: usize) -> &[RowFrom] {
        span(&self.alone_offsets, &self.alone, file)
    }

    /// Returns the target sets that hold `file`, rising.
    pub(crate) fn sets_of(&self, file: usize) -> &[u32] {
        span(&self.set_offsets, &self.sets, file)
    }

    /// Returns the edge rows that go to `set`, each its file and its manner.
    pub(crate) fn rows_of(&self, set: usize) -> &[RowFrom] {
        span(&self.row_offsets, &self.rows, set)
    }
}

/// Returns the items of `items` that `offsets` bound at `at`.
fn span<'list, T>(offsets: &[u32], items: &'list [T], at: usize) -> &'list [T] {
    let start = offsets.get(at).map(|start| place(*start));
    let end = offsets.get(at.saturating_add(1)).map(|end| place(*end));
    match (start, end) {
        (Some(start), Some(end)) => items.get(start..end).unwrap_or_default(),
        _ => &[],
    }
}

/// Returns `pairs`, each a key below `keys` and an item, counted out by
/// their key: for each key where its items start, and where the last key's
/// end; then the items, those of one key in the order of `pairs`. None
/// where a number is past what 4 bytes count.
fn counted<T: Copy + Default>(
    keys: usize,
    pairs: impl Iterator<Item = (usize, T)> + Clone,
) -> Option<(Vec<u32>, Vec<T>)> {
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
    let mut items = vec![T::default(); place(*offsets.last()?)];
    for (key, item) in pairs {
        let slot = next.get_mut(key)?;
        *items.get_mut(place(*slot))? = item;
        *slot = slot.checked_add(1)?;
    }
    Some((offsets, items))
}
