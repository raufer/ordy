// SPDX-License-Identifier: MIT OR Apache-2.0
//! Holds the edge rows and the target sets of a snapshot to what a reader will trust: each target set's files, the target sets' order, each edge row's target set, manner and line, the edge rows' order, every target set used, and no edge in two edge rows.
//!
//! One list is allocated: one bit for each target set or each file, whichever
//! are more, so bounded by the bytes, since a target set takes 4 bytes of
//! [`Section::TargetOffsets`] and a file a byte of [`Section::Kinds`]. The bits
//! first mark the target sets that edge rows go to, and then, cleared, the
//! files that one file's edge rows of one mechanism and one hop word go to.
//!
//! The time is linear in the bytes and in the edges of those runs of more than
//! one edge row: a target set is kept once, and a target set that several such
//! runs go to is read once for each. So the bytes alone do not bound it; the
//! graph's edges do, as they bound one reach.

use std::cmp::Ordering;

use zerocopy::byteorder::little_endian::U32;

use super::check::{Counts, refused};
use super::error::{Fault, OpenError};
use super::layout::Section;
use super::read::{Sections, between, place};
use crate::edge::{Manner, identity};

#[cfg(test)]
thread_local! {
    /// How many files of target sets were marked on this thread while edge rows
    /// were held to keeping each edge once.
    static MARKED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// How many bytes of bits were allocated on this thread to hold edge rows.
    static ALLOCATED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Returns how many files of target sets were marked on this thread while edge
/// rows were held to keeping each edge once, and how many bytes of bits were
/// allocated to hold them; and starts both counts again.
#[cfg(test)]
pub(super) fn counted() -> (usize, usize) {
    (
        MARKED.with(std::cell::Cell::take),
        ALLOCATED.with(std::cell::Cell::take),
    )
}

/// One bit for each target set or each file.
struct Bits(Vec<u64>);

impl Bits {
    /// Returns bits for `count` items, none set.
    fn of(count: usize) -> Self {
        let words = count.div_ceil(64);
        #[cfg(test)]
        ALLOCATED.with(|bytes| bytes.set(bytes.get() + words * 8));
        Self(vec![0; words])
    }

    /// Sets the bit of `item`; returns whether it was set already, or is
    /// past the bits.
    fn set(&mut self, item: usize) -> bool {
        let Some(word) = self.0.get_mut(item / 64) else {
            return true;
        };
        let bit = 1 << (item % 64);
        let was = *word & bit != 0;
        *word |= bit;
        was
    }

    /// Clears the bit of `item`.
    fn unset(&mut self, item: usize) {
        if let Some(word) = self.0.get_mut(item / 64) {
            *word &= !(1 << (item % 64));
        }
    }

    /// Returns whether the bit of `item` is set.
    fn holds(&self, item: usize) -> bool {
        self.0
            .get(item / 64)
            .is_some_and(|word| word & (1 << (item % 64)) != 0)
    }
}

/// Holds the target sets and the edge rows of `sections`, of `counts`.
///
/// # Errors
///
/// Returns [`OpenError::Malformed`] with the first section, in the order
/// of the checks, that holds what the layout does not admit.
pub(super) fn checked(sections: &Sections<'_>, counts: &Counts) -> Result<(), OpenError> {
    target_sets(sections, counts)?;
    let mut bits = Bits::of(counts.sets.max(counts.files));
    edge_rows(sections, counts, &mut bits)?;
    bits.0.fill(0);
    once(sections, counts, &mut bits)
}

/// Returns the files of the target set at `set`; none past the target sets.
fn files_of<'bytes>(sections: &Sections<'bytes>, set: usize) -> &'bytes [U32] {
    between(sections.numbers(Section::TargetOffsets), set)
        .and_then(|range| sections.numbers(Section::TargetFiles).get(range))
        .unwrap_or_default()
}

/// Holds the target sets: each holds one file or more, each a file of the
/// snapshot, rising; and the target sets stand in the order of their files, as
/// lists of numbers compare, so that no target set is there twice.
fn target_sets(sections: &Sections<'_>, counts: &Counts) -> Result<(), OpenError> {
    let mut before: Option<&[U32]> = None;
    for set in 0..counts.sets {
        let files = files_of(sections, set);
        if files.is_empty() {
            return Err(refused(Section::TargetOffsets, Fault::Empty));
        }
        let mut last = None;
        for file in files {
            if place(file.get()) >= counts.files {
                return Err(refused(Section::TargetFiles, Fault::OutOfRange));
            }
            if last.is_some_and(|last| last >= file.get()) {
                return Err(refused(Section::TargetFiles, Fault::Unsorted));
            }
            last = Some(file.get());
        }
        let rising = |before: &[U32]| {
            before
                .iter()
                .map(|file| file.get())
                .cmp(files.iter().map(|file| file.get()))
                == Ordering::Less
        };
        if !before.is_none_or(rising) {
            return Err(refused(Section::TargetOffsets, Fault::Unsorted));
        }
        before = Some(files);
    }
    Ok(())
}

/// Holds the edge rows: each file's edge rows stand in the order of their
/// manner and then their line, no two of one manner and one line; each edge
/// row's target set is a target set of the snapshot, and its manner one of a
/// label that the snapshot holds; and every target set is an edge row's, which
/// `used` marks.
fn edge_rows(sections: &Sections<'_>, counts: &Counts, used: &mut Bits) -> Result<(), OpenError> {
    let offsets = sections.numbers(Section::RowOffsets);
    let sets = sections.numbers(Section::RowTargets);
    let manners = sections.numbers(Section::RowManners);
    let lines = sections.numbers(Section::RowLines);
    for file in 0..counts.files {
        let range = between(offsets, file).ok_or(refused(Section::RowTargets, Fault::Offsets))?;
        let mut before = None;
        for row in range {
            let (Some(set), Some(word), Some(line)) =
                (sets.get(row), manners.get(row), lines.get(row))
            else {
                return Err(refused(Section::RowTargets, Fault::Offsets));
            };
            if place(set.get()) >= counts.sets {
                return Err(refused(Section::RowTargets, Fault::OutOfRange));
            }
            let Some(manner) = Manner::of(word.get()) else {
                return Err(refused(Section::RowManners, Fault::Unknown));
            };
            if usize::from(manner.mechanism) >= counts.labels {
                return Err(refused(Section::RowManners, Fault::OutOfRange));
            }
            let key = (word.get(), line.get());
            if before.is_some_and(|before| before >= key) {
                return Err(refused(Section::RowManners, Fault::Unsorted));
            }
            before = Some(key);
            used.set(place(set.get()));
        }
    }
    if (0..counts.sets).any(|set| !used.holds(set)) {
        return Err(refused(Section::TargetOffsets, Fault::Unused));
    }
    Ok(())
}

/// Holds the edge rows to keeping each edge once: one file's edge rows of one
/// mechanism and one hop word, which stand together, go into no file twice. A
/// run of one edge row needs no look, since its target set holds each file
/// once; the files of a longer run are marked as they are met, refused at the
/// first met twice, and cleared after it.
fn once(sections: &Sections<'_>, counts: &Counts, marked: &mut Bits) -> Result<(), OpenError> {
    let offsets = sections.numbers(Section::RowOffsets);
    let sets = sections.numbers(Section::RowTargets);
    let manners = sections.numbers(Section::RowManners);
    for file in 0..counts.files {
        let range = between(offsets, file).unwrap_or_default();
        let of_file = sets.get(range.clone()).unwrap_or_default();
        let their_manners = manners.get(range).unwrap_or_default();
        let kinds = their_manners.chunk_by(|one, next| identity(one.get()) == identity(next.get()));
        let mut start = 0;
        for kind in kinds {
            let run = of_file.get(start..start + kind.len()).unwrap_or_default();
            start += kind.len();
            if run.len() > 1 {
                held_once(sections, run, marked)?;
            }
        }
    }
    Ok(())
}

/// Holds the target sets of one run of edge rows, `run`, to holding no file
/// twice, with `marked` clear before and after.
fn held_once(sections: &Sections<'_>, run: &[U32], marked: &mut Bits) -> Result<(), OpenError> {
    for set in run {
        for file in files_of(sections, place(set.get())) {
            #[cfg(test)]
            MARKED.with(|count| count.set(count.get() + 1));
            if marked.set(place(file.get())) {
                return Err(refused(Section::RowTargets, Fault::Twice));
            }
        }
    }
    for set in run {
        for file in files_of(sections, place(set.get())) {
            marked.unset(place(file.get()));
        }
    }
    Ok(())
}
