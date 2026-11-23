// SPDX-License-Identifier: MIT OR Apache-2.0
//! Holds every section of a snapshot to what a reader will trust: its counts, its offsets, its orders, each index in range, and the two directions of each pairing.
//!
//! The checks run in one order, and each names the section and the fault
//! that it found. A snapshot that passes them all is the bytes that a
//! freeze of its own content writes. No check allocates: the one list that
//! is kept, the labels in use, is a fixed array of bits on the stack.

use std::cmp::Ordering;

use zerocopy::byteorder::little_endian::U32;

use super::error::{Fault, OpenError};
use super::layout::{NONE, Section};
use super::read::{Sections, Texts, between, place};
use crate::edge::{Manner, identity};
use crate::kind::Kind;
use crate::name::is_dotted;

/// How many labels a snapshot can hold: as many as the two bytes of an
/// edge's mechanism tell apart.
const LABELS: usize = 1 << 16;

/// Returns the refusal of `section` for `fault`.
const fn refused(section: Section, fault: Fault) -> OpenError {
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
    for (offsets, bound) in [
        (
            Section::PathOffsets,
            sections.bytes(Section::PathText).len(),
        ),
        (Section::OutOffsets, counts.edges),
        (Section::InOffsets, counts.edges),
        (
            Section::LabelOffsets,
            sections.bytes(Section::LabelText).len(),
        ),
        (
            Section::UnitNameOffsets,
            sections.bytes(Section::UnitNameText).len(),
        ),
        (
            Section::UnitFileOffsets,
            sections.numbers(Section::UnitFiles).len(),
        ),
        (
            Section::ModuleNameOffsets,
            sections.bytes(Section::ModuleNameText).len(),
        ),
    ] {
        rising(offsets, sections.numbers(offsets), bound)?;
    }
    for (offsets, text) in [
        (Section::PathOffsets, Section::PathText),
        (Section::LabelOffsets, Section::LabelText),
        (Section::UnitNameOffsets, Section::UnitNameText),
        (Section::ModuleNameOffsets, Section::ModuleNameText),
    ] {
        ordered(text, sections.texts(offsets, text))?;
    }
    let names = sections.texts(Section::ModuleNameOffsets, Section::ModuleNameText);
    if (0..names.len()).any(|at| !names.text(at).is_some_and(is_dotted)) {
        return Err(refused(Section::ModuleNameText, Fault::EmptyPart));
    }
    if sections
        .bytes(Section::Kinds)
        .iter()
        .any(|&byte| Kind::of(byte).is_none())
    {
        return Err(refused(Section::Kinds, Fault::Unknown));
    }
    let out = [
        Section::OutOffsets,
        Section::OutTargets,
        Section::OutManners,
    ];
    let into = [Section::InOffsets, Section::InSources, Section::InManners];
    adjacent(sections, out, &counts)?;
    adjacent(sections, into, &counts)?;
    mirrored(sections, &counts)?;
    used(sections, &counts)?;
    listed(sections, &counts)?;
    named(sections, &counts)
}

/// How many files, edges, labels, units and module names a snapshot holds.
struct Counts {
    /// The files.
    files: usize,
    /// The edges.
    edges: usize,
    /// The labels.
    labels: usize,
    /// The units.
    units: usize,
    /// The module names.
    modules: usize,
}

/// Returns the counts that the sections' lengths state, each section held
/// to the count of the sections that it stands beside.
fn counted(sections: &Sections<'_>) -> Result<Counts, OpenError> {
    let files = sections.bytes(Section::Kinds).len();
    let edges = sections.numbers(Section::OutTargets).len();
    let one_less = |section| {
        let offsets: &[U32] = sections.numbers(section);
        offsets
            .len()
            .checked_sub(1)
            .ok_or(refused(section, Fault::Miscounted))
    };
    let counts = Counts {
        files,
        edges,
        labels: one_less(Section::LabelOffsets)?,
        units: one_less(Section::UnitNameOffsets)?,
        modules: one_less(Section::ModuleNameOffsets)?,
    };
    for (section, count) in [
        (Section::PathOffsets, files.saturating_add(1)),
        (Section::OutOffsets, files.saturating_add(1)),
        (Section::OutManners, edges),
        (Section::InOffsets, files.saturating_add(1)),
        (Section::InSources, edges),
        (Section::InManners, edges),
        (Section::UnitFileOffsets, counts.units.saturating_add(1)),
        (Section::FileUnits, files),
        (Section::ModuleFiles, counts.modules),
        (Section::FileModules, files),
    ] {
        if sections.numbers(section).len() != count {
            return Err(refused(section, Fault::Miscounted));
        }
    }
    Ok(counts)
}

/// Holds the offsets of `section`: they start at 0, never fall, and end at
/// `bound`, where the items that they bound end.
fn rising(section: Section, offsets: &[U32], bound: usize) -> Result<(), OpenError> {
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
fn ordered(section: Section, texts: Texts<'_>) -> Result<(), OpenError> {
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

/// Holds one direction of the edges, the sections `offsets`, `ends` and
/// `manners`: each end is a file, each manner is one of a label that the
/// snapshot holds, and the edges of each file stand in the order of their
/// end and then of what tells two edges apart, none twice.
fn adjacent(
    sections: &Sections<'_>,
    [offsets, ends, manner]: [Section; 3],
    counts: &Counts,
) -> Result<(), OpenError> {
    let offsets = sections.numbers(offsets);
    let (all_ends, all_manners) = (sections.numbers(ends), sections.numbers(manner));
    for file in 0..counts.files {
        let range = between(offsets, file).ok_or(refused(ends, Fault::Offsets))?;
        let of_file = all_ends.get(range.clone()).unwrap_or_default();
        let their_manners = all_manners.get(range).unwrap_or_default();
        let mut before = None;
        for (end, word) in of_file.iter().zip(their_manners) {
            if place(end.get()) >= counts.files {
                return Err(refused(ends, Fault::OutOfRange));
            }
            let Some(read) = Manner::of(word.get()) else {
                return Err(refused(manner, Fault::Unknown));
            };
            if usize::from(read.mechanism) >= counts.labels {
                return Err(refused(manner, Fault::OutOfRange));
            }
            let key = (end.get(), identity(word.get()));
            if before.is_some_and(|before| before >= key) {
                return Err(refused(ends, Fault::Unsorted));
            }
            before = Some(key);
        }
    }
    Ok(())
}

/// Holds the two directions to each other: each edge that goes from a file
/// is among the edges that go to its target, with the same manner. Both
/// directions hold as many edges, none twice, so the two are one set.
fn mirrored(sections: &Sections<'_>, counts: &Counts) -> Result<(), OpenError> {
    let out_offsets = sections.numbers(Section::OutOffsets);
    let targets = sections.numbers(Section::OutTargets);
    let out_manners = sections.numbers(Section::OutManners);
    let in_offsets = sections.numbers(Section::InOffsets);
    let sources = sections.numbers(Section::InSources);
    let in_manners = sections.numbers(Section::InManners);
    let unmirrored = refused(Section::InSources, Fault::Unmirrored);
    for file in 0..counts.files {
        let range = between(out_offsets, file).ok_or(unmirrored)?;
        let of_file = targets.get(range.clone()).unwrap_or_default();
        let their_manners = out_manners.get(range).unwrap_or_default();
        for (target, word) in of_file.iter().zip(their_manners) {
            let into = between(in_offsets, place(target.get())).ok_or(unmirrored)?;
            let from = sources.get(into.clone()).unwrap_or_default();
            let words = in_manners.get(into).unwrap_or_default();
            if !holds(from, words, file, word.get()) {
                return Err(unmirrored);
            }
        }
    }
    Ok(())
}

/// Returns whether the edges that go to one file, `sources` and their
/// `words` in order, hold the edge from `file` with the manner `word`.
fn holds(sources: &[U32], words: &[U32], file: usize, word: u32) -> bool {
    let (mut low, mut high) = (0, sources.len().min(words.len()));
    while low < high {
        let middle = low + (high - low) / 2;
        let (Some(source), Some(held)) = (sources.get(middle), words.get(middle)) else {
            return false;
        };
        match (place(source.get()), identity(held.get())).cmp(&(file, identity(word))) {
            Ordering::Less => low = middle + 1,
            Ordering::Greater => high = middle,
            Ordering::Equal => return held.get() == word,
        }
    }
    false
}

/// Holds that each label is the mechanism of some edge.
fn used(sections: &Sections<'_>, counts: &Counts) -> Result<(), OpenError> {
    let mut seen = [0_u64; LABELS / 64];
    for word in sections.numbers(Section::OutManners) {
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

/// Holds the module names: each names a file of the snapshot, and a file's
/// module name is the one name that names it.
fn named(sections: &Sections<'_>, counts: &Counts) -> Result<(), OpenError> {
    let files = sections.numbers(Section::ModuleFiles);
    let modules = sections.numbers(Section::FileModules);
    for (module, file) in files.iter().enumerate() {
        if place(file.get()) >= counts.files {
            return Err(refused(Section::ModuleFiles, Fault::OutOfRange));
        }
        let held = modules.get(place(file.get())).map(|held| place(held.get()));
        if held != Some(module) {
            return Err(refused(Section::FileModules, Fault::Unpaired));
        }
    }
    if modules.iter().filter(|module| module.get() != NONE).count() != counts.modules {
        return Err(refused(Section::FileModules, Fault::Unpaired));
    }
    Ok(())
}
