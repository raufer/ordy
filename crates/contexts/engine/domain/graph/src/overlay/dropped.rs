// SPDX-License-Identifier: MIT OR Apache-2.0
//! The sections that keep items of each file, written again where an overlay removes files: the units' files and each file's unit, and the missing imports, each the graph's less the items of the files removed, with each file at its place overlaid and none for a file added.

use std::ops::Range;

use super::files::Files;
use crate::snapshot::{NONE, Section, Sections, Writer, between, place};

/// Writes the three sections of the units' files that follow their names'
/// offsets: each unit's count of files, its files that are not removed at
/// their places overlaid, and each file's unit, none for a file added.
pub(super) fn units(writer: &mut Writer, sections: &Sections<'_>, files: &Files<'_>) -> Option<()> {
    let offsets = sections.numbers(Section::UnitFileOffsets);
    let held = sections.numbers(Section::UnitFiles);
    let mut kept: Vec<Vec<u32>> = Vec::with_capacity(offsets.len());
    for unit in 0..offsets.len().saturating_sub(1) {
        let unit_files = held.get(between(offsets, unit)?)?.iter();
        let unit_files = unit_files.map(|file| file.get());
        let unit_files = unit_files.filter(|file| !files.is_removed(*file));
        kept.push(unit_files.map(|file| files.place(file)).collect());
    }
    writer.offsets(kept.iter().map(Vec::len))?;
    writer.numbers(kept.iter().flatten().copied());
    let units = sections.numbers(Section::FileUnits);
    let unit = |file: u32| units.get(place(file)).map_or(NONE, |unit| unit.get());
    writer.numbers((0..files.count()).map(|at| files.held_at(at).map_or(NONE, unit)));
    Some(())
}

/// The missing imports of a graph whose overlay removes files: those of
/// each file overlaid, the graph's of a file that it holds and none of a
/// file added.
pub(super) struct Missing {
    /// How many missing imports each file overlaid has, in their order.
    counts: Vec<usize>,
    /// The graph's missing imports kept, by their places, in their order.
    kept: Vec<usize>,
}

impl Missing {
    /// Returns the missing imports of the graph whose sections are
    /// `sections`, whose files overlaid are `files`.
    pub(super) fn of(sections: &Sections<'_>, files: &Files<'_>) -> Self {
        let offsets = sections.numbers(Section::MissingOffsets);
        let mut missing = Self {
            counts: Vec::with_capacity(place(files.count())),
            kept: Vec::new(),
        };
        for at in 0..files.count() {
            let rows: Range<usize> = files
                .held_at(at)
                .and_then(|file| between(offsets, place(file)))
                .unwrap_or_default();
            missing.counts.push(rows.len());
            missing.kept.extend(rows);
        }
        missing
    }

    /// Writes the section of each file's offsets.
    pub(super) fn offsets(&self, writer: &mut Writer) -> Option<()> {
        writer.offsets(self.counts.iter().copied())
    }

    /// Writes the section of each missing import's name's offsets.
    pub(super) fn name_offsets(&self, writer: &mut Writer, sections: &Sections<'_>) -> Option<()> {
        let names = sections.texts(Section::MissingNameOffsets, Section::MissingNameText);
        let length = |at: &usize| names.bytes(*at).map_or(0, <[u8]>::len);
        writer.offsets(self.kept.iter().map(length))
    }

    /// Writes the section of each missing import's line.
    pub(super) fn lines(&self, writer: &mut Writer, sections: &Sections<'_>) {
        let lines = sections.numbers(Section::MissingLines);
        writer.numbers(
            self.kept
                .iter()
                .map(|at| lines.get(*at).map_or(0, |line| line.get())),
        );
    }

    /// Writes the section of each missing import's bytes of `section`, a
    /// byte for each.
    pub(super) fn bytes(&self, writer: &mut Writer, sections: &Sections<'_>, section: Section) {
        let bytes = sections.bytes(section);
        writer.bytes(
            self.kept
                .iter()
                .map(|at| bytes.get(*at).copied().unwrap_or(0)),
        );
    }

    /// Writes the section of the missing imports' names.
    pub(super) fn text(&self, writer: &mut Writer, sections: &Sections<'_>) {
        let names = sections.texts(Section::MissingNameOffsets, Section::MissingNameText);
        let kept: Vec<&str> = self
            .kept
            .iter()
            .map(|at| names.text(*at).unwrap_or_default())
            .collect();
        writer.texts(&kept);
    }
}
