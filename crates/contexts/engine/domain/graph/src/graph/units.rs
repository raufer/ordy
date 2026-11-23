// SPDX-License-Identifier: MIT OR Apache-2.0
//! The units of a frozen graph: each by its id, its name and its files, and the unit of a file.

use super::files::ids;
use super::view::Graph;
use crate::id::{FileId, Role, UnitId};
use crate::snapshot::{NONE, Section, between, place};

impl<'bytes, R: Role> Graph<'bytes, R> {
    /// Returns the graph's units, in the order of their names.
    pub fn units(&self) -> impl ExactSizeIterator<Item = UnitId<R>> + use<R> {
        let names = self
            .sections
            .texts(Section::UnitNameOffsets, Section::UnitNameText);
        ids(names.len(), UnitId::new)
    }

    /// Returns the unit named `name`; none where the graph has none of
    /// that name.
    #[must_use]
    pub fn unit(&self, name: &str) -> Option<UnitId<R>> {
        let names = self
            .sections
            .texts(Section::UnitNameOffsets, Section::UnitNameText);
        Some(UnitId::new(u32::try_from(names.find(name)?).ok()?))
    }

    /// Returns the name of `unit`; none where the graph holds no such unit.
    #[must_use]
    pub fn unit_name(&self, unit: UnitId<R>) -> Option<&'bytes str> {
        self.sections
            .texts(Section::UnitNameOffsets, Section::UnitNameText)
            .text(place(unit.index()))
    }

    /// Returns the files of `unit`, in the order of their paths; none for
    /// a unit that the graph does not hold.
    pub fn unit_files(
        &self,
        unit: UnitId<R>,
    ) -> impl ExactSizeIterator<Item = FileId<R>> + use<'bytes, R> {
        let offsets = self.sections.numbers(Section::UnitFileOffsets);
        let range = between(offsets, place(unit.index())).unwrap_or_default();
        let files = self.sections.numbers(Section::UnitFiles).get(range);
        files
            .unwrap_or_default()
            .iter()
            .map(|file| FileId::new(file.get()))
    }

    /// Returns the unit that holds `file`; none where the file is in no
    /// unit, or the graph holds no such file.
    #[must_use]
    pub fn unit_of(&self, file: FileId<R>) -> Option<UnitId<R>> {
        let units = self.sections.numbers(Section::FileUnits);
        let unit = units.get(place(file.index()))?.get();
        (unit != NONE).then_some(UnitId::new(unit))
    }
}
