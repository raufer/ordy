// SPDX-License-Identifier: MIT OR Apache-2.0
//! Holds the sections of a snapshot's files, labels and units to what a reader will trust: their counts, their offsets, their orders, each index in range, and the two directions of each pairing; `rows.rs` holds the edge rows and their target sets, and `names.rs` the rest.
//!
//! The checks run in one order, these, those of `rows.rs` among them, and then
//! those of `names.rs`, and each names the section and the fault that it found.
//! A snapshot that passes them all is the bytes that a freeze of its own
//! content writes. One check allocates, that of the edge rows, the bits of
//! `bits.rs`, one for each target set or each file; the labels in use are a
//! fixed array of bits on the stack.

use zerocopy::byteorder::little_endian::U32;

use super::error::{Fault, OpenError};
use super::layout::{NONE, Section};
use super::names;
use super::read::{Sections, Texts, between, place};
use super::rows;
use crate::edge::Manner;
use crate::kind::Kind;

/// How many labels a snapshot can hold: as many as the two bytes of an
/// edge's mechanism tell apart.
const LABELS: usize = 1 << 16;

/// Returns the refusal of `section` for `fault`.
pub(super) const fn refused(section: Section, fault: Fault) -> OpenError {
    OpenError::Malformed { section, fault }
}

/// Holds `sections` to the layout.
///
/// # Errors
///
/// Returns [`OpenError::Malformed`] with the first section, in the order
/// of the checks, that holds what the layout does not admit.
pub(super) fn checked(sections: &Sections<'_>) -> Result<(), OpenError> {
    let counts = counted(sections)?;
    let bytes = |section| sections.bytes(section).len();
    for (offsets, bound) in [
        (Section::PathOffsets, bytes(Section::PathText)),
        (Section::RowOffsets, counts.rows),
        (
            Section::TargetOffsets,
            sections.numbers(Section::TargetFiles).len(),
        ),
        (Section::LabelOffsets, bytes(Section::LabelText)),
        (Section::UnitNameOffsets, bytes(Section::UnitNameText)),
        (
            Section::UnitFileOffsets,
            sections.numbers(Section::UnitFiles).len(),
        ),
    ] {
        rising(offsets, sections.numbers(offsets), bound)?;
    }
    for (offsets, text) in [
        (Section::PathOffsets, Section::PathText),
        (Section::LabelOffsets, Section::LabelText),
        (Section::UnitNameOffsets, Section::UnitNameText),
    ] {
        ordered(text, sections.texts(offsets, text))?;
    }
    if sections
        .bytes(Section::Kinds)
        .iter()
        .any(|&byte| Kind::of(byte).is_none())
    {
        return Err(refused(Section::Kinds, Fault::Unknown));
    }
    rows::checked(sections, &counts)?;
    used(sections, &counts)?;
    listed(sections, &counts)?;
    names::checked(sections, counts.files)
}

/// How many files, edge rows, target sets, labels and units a snapshot holds.
pub(super) struct Counts {
    /// The files.
    pub(super) files: usize,
    /// The edge rows.
    pub(super) rows: usize,
    /// The target sets.
    pub(super) sets: usize,
    /// The labels.
    pub(super) labels: usize,
    /// The units.
    pub(super) units: usize,
}

/// Returns how many items the offsets of `section` bound: one fewer than
/// its numbers.
pub(super) fn bounded(sections: &Sections<'_>, section: Section) -> Result<usize, OpenError> {
    let offsets: &[U32] = sections.numbers(section);
    offsets
        .len()
        .checked_sub(1)
        .ok_or(refused(section, Fault::Miscounted))
}

/// Returns the counts that the sections' lengths state, each section held
/// to the count of the sections that it stands beside.
fn counted(sections: &Sections<'_>) -> Result<Counts, OpenError> {
    let files = sections.bytes(Section::Kinds).len();
    let rows = sections.numbers(Section::RowTargets).len();
    let counts = Counts {
        files,
        rows,
        sets: bounded(sections, Section::TargetOffsets)?,
        labels: bounded(sections, Section::LabelOffsets)?,
        units: bounded(sections, Section::UnitNameOffsets)?,
    };
    for (section, count) in [
        (Section::PathOffsets, files.saturating_add(1)),
        (Section::RowOffsets, files.saturating_add(1)),
        (Section::RowManners, rows),
        (Section::RowLines, rows),
        (Section::UnitFileOffsets, counts.units.saturating_add(1)),
        (Section::FileUnits, files),
        (Section::FileModules, files),
        (Section::ExternalOffsets, files.saturating_add(1)),
        (Section::MissingOffsets, files.saturating_add(1)),
    ] {
        if sections.numbers(section).len() != count {
            return Err(refused(section, Fault::Miscounted));
        }
    }
    Ok(counts)
}

/// Holds the offsets of `section`: they start at 0, never fall, and end at
/// `bound`, where the items that they bound end.
pub(super) fn rising(section: Section, offsets: &[U32], bound: usize) -> Result<(), OpenError> {
    let starts_at_zero = offsets.first().is_some_and(|first| first.get() == 0);
    let ends_at_bound = offsets
        .last()
        .is_some_and(|last| place(last.get()) == bound);
    let never_falls = offsets.windows(2).all(|pair| match pair {
        [before, after] => before.get() <= after.get(),
        _ => false,
    });
    if starts_at_zero && ends_at_bound && never_falls {
        Ok(())
    } else {
        Err(refused(section, Fault::Offsets))
    }
}

/// Holds the texts of `section`: each is UTF-8, and each comes after the
/// one before it in the order of their bytes, so that none is there twice.
pub(super) fn ordered(section: Section, texts: Texts<'_>) -> Result<(), OpenError> {
    let mut before: Option<&[u8]> = None;
    for at in 0..texts.len() {
        let text = texts.bytes(at).ok_or(refused(section, Fault::Offsets))?;
        if std::str::from_utf8(text).is_err() {
            return Err(refused(section, Fault::NotUtf8));
        }
        if before.is_some_and(|before| before >= text) {
            return Err(refused(section, Fault::Unsorted));
        }
        before = Some(text);
    }
    Ok(())
}

/// Holds that each label is the mechanism of some edge row.
fn used(sections: &Sections<'_>, counts: &Counts) -> Result<(), OpenError> {
    let mut seen = [0_u64; LABELS / 64];
    for word in sections.numbers(Section::RowManners) {
        let mechanism = usize::from(Manner::of(word.get()).map_or(0, |manner| manner.mechanism));
        if let Some(bits) = seen.get_mut(mechanism / 64) {
            *bits |= 1 << (mechanism % 64);
        }
    }
    let unused = (0..counts.labels).any(|label| {
        seen.get(label / 64)
            .is_none_or(|bits| bits & (1 << (label % 64)) == 0)
    });
    if unused {
        return Err(refused(Section::LabelOffsets, Fault::Unused));
    }
    Ok(())
}

/// Holds the units: each lists files of the snapshot in order, none twice,
/// and a file's unit is the one unit that lists it.
fn listed(sections: &Sections<'_>, counts: &Counts) -> Result<(), OpenError> {
    let offsets = sections.numbers(Section::UnitFileOffsets);
    let files = sections.numbers(Section::UnitFiles);
    let units = sections.numbers(Section::FileUnits);
    for unit in 0..counts.units {
        let range = between(offsets, unit).ok_or(refused(Section::UnitFiles, Fault::Offsets))?;
        let mut before = None;
        for file in files.get(range).unwrap_or_default() {
            if place(file.get()) >= counts.files {
                return Err(refused(Section::UnitFiles, Fault::OutOfRange));
            }
            if before.is_some_and(|before| before >= file.get()) {
                return Err(refused(Section::UnitFiles, Fault::Unsorted));
            }
            before = Some(file.get());
            let held = units.get(place(file.get())).map(|held| place(held.get()));
            if held != Some(unit) {
                return Err(refused(Section::FileUnits, Fault::Unpaired));
            }
        }
    }
    if units.iter().filter(|unit| unit.get() != NONE).count() != files.len() {
        return Err(refused(Section::FileUnits, Fault::Unpaired));
    }
    Ok(())
}
