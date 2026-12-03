// SPDX-License-Identifier: MIT OR Apache-2.0
//! Holds the edge rows and the target sets of a snapshot to what a reader will trust: each target set's files, the target sets' order, each edge row's target, manner and line, the edge rows' order, every target set used, and no edge in two edge rows.
//!
//! One list is allocated, the bits of `bits.rs`: one for each target set or
//! each file, whichever are more, so bounded by the bytes, since a target set
//! takes 4 bytes of [`Section::TargetOffsets`] and a file a byte of
//! [`Section::Kinds`]. The bits first mark the target sets that edge rows go
//! to, and then, cleared, the files that one file's edge rows of one mechanism
//! and one hop word go to.
//!
//! The time is linear in the bytes, and in the edges of the runs of more than
//! one edge row, one file's edge rows of one mechanism and one hop word: each
//! file that such a run goes to is marked once, an edge row into one file
//! with one mark and no look at a target set. A target set that many runs go
//! to is read once for each, so the marks are the sum of those runs' edges,
//! which the bytes alone do not bound: `f` files whose runs each go into the
//! same two target sets of `n / 2` files take bytes linear in `f + n`, and
//! `f × n` marks. The graph's edges bound them.

use std::cmp::Ordering;

use zerocopy::byteorder::little_endian::U32;

use super::bits::Bits;
use super::check::{Counts, refused};
use super::error::{Fault, OpenError};
use super::layout::Section;
use super::read::{Sections, Target, between, place, target};
use crate::edge::{Manner, identity};

#[cfg(test)]
thread_local! {
    /// How many files of targets were marked on this thread while edge rows
    /// were held to keeping each edge once.
    static MARKED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Returns how many files of targets were marked on this thread while edge
/// rows were held to keeping each edge once, and how many bytes of bits were
/// allocated to hold them; and starts both counts again.
#[cfg(test)]
pub(super) fn counted() -> (usize, usize) {
    (MARKED.with(std::cell::Cell::take), super::bits::allocated())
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
    bits.clear();
    once(sections, counts, &mut bits)
}

/// Returns the files of the target set at `set`; none past the target sets.
fn files_of<'bytes>(sections: &Sections<'bytes>, set: usize) -> &'bytes [U32] {
    between(sections.numbers(Section::TargetOffsets), set)
        .and_then(|range| sections.numbers(Section::TargetFiles).get(range))
        .unwrap_or_default()
}

/// Holds the target sets: each holds two files or more, each a file of the
/// snapshot, rising, since an edge row into one file holds it itself; and the
/// target sets stand in the order of their files, as lists of numbers
/// compare, so that no target set is there twice.
fn target_sets(sections: &Sections<'_>, counts: &Counts) -> Result<(), OpenError> {
    let mut before: Option<&[U32]> = None;
    for set in 0..counts.sets {
        let files = files_of(sections, set);
        match files.len() {
            0 => return Err(refused(Section::TargetOffsets, Fault::Empty)),
            1 => return Err(refused(Section::TargetOffsets, Fault::Alone)),
            _ => {}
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
/// row's target is a file or a target set of the snapshot, and its manner one
/// of a label that the snapshot holds; and every target set is an edge row's,
/// which `used` marks.
fn edge_rows(sections: &Sections<'_>, counts: &Counts, used: &mut Bits) -> Result<(), OpenError> {
    let offsets = sections.numbers(Section::RowOffsets);
    let targets = sections.numbers(Section::RowTargets);
    let manners = sections.numbers(Section::RowManners);
    let lines = sections.numbers(Section::RowLines);
    for file in 0..counts.files {
        let range = between(offsets, file).ok_or(refused(Section::RowTargets, Fault::Offsets))?;
        let mut before = None;
        for row in range {
            let (Some(to), Some(word), Some(line)) =
                (targets.get(row), manners.get(row), lines.get(row))
            else {
                return Err(refused(Section::RowTargets, Fault::Offsets));
            };
            let set = match target(to.get()) {
                Target::File(file) if file < counts.files => None,
                Target::Set(set) if set < counts.sets => Some(set),
                Target::File(_) | Target::Set(_) => {
                    return Err(refused(Section::RowTargets, Fault::OutOfRange));
                }
            };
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
            if let Some(set) = set {
                used.set(set);
            }
        }
    }
    if (0..counts.sets).any(|set| !used.holds(set)) {
        return Err(refused(Section::TargetOffsets, Fault::Unused));
    }
    Ok(())
}

/// Holds the edge rows to keeping each edge once: one file's edge rows of one
/// mechanism and one hop word, which stand together, go into no file twice. A
/// run of one edge row needs no look, since its file or its target set's files
/// are each one file; the files of a longer run are marked as they are met,
/// refused at the first met twice, and cleared after it.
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

/// Holds the targets of one run of edge rows, `run`, to holding no file
/// twice, with `marked` clear before and after.
fn held_once(sections: &Sections<'_>, run: &[U32], marked: &mut Bits) -> Result<(), OpenError> {
    for to in run {
        for file in files(sections, to.get()) {
            #[cfg(test)]
            MARKED.with(|count| count.set(count.get() + 1));
            if marked.set(file) {
                return Err(refused(Section::RowTargets, Fault::Twice));
            }
        }
    }
    for to in run {
        for file in files(sections, to.get()) {
            marked.unset(file);
        }
    }
    Ok(())
}

/// Returns the files that the edge row whose target is `number` goes to:
/// its one file, or its target set's files.
fn files<'bytes>(
    sections: &Sections<'bytes>,
    number: u32,
) -> impl Iterator<Item = usize> + use<'bytes> {
    let (one, set) = match target(number) {
        Target::File(file) => (Some(file), &[][..]),
        Target::Set(set) => (None, files_of(sections, set)),
    };
    one.into_iter()
        .chain(set.iter().map(|file| place(file.get())))
}
