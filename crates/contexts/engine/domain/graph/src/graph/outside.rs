// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a frozen graph keeps of the outside of its files: the external packages, the edges into them, and the missing imports.

use super::files::ids;
use super::view::Graph;
use crate::edge::Loads;
use crate::id::{ExternalId, FileId, Role};
use crate::snapshot::{Section, between, place};

/// An edge into an external package: the file `from` has a statement that
/// names the package, a node that is no file. No edge leaves a package,
/// and no view follows an edge into one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct External<R: Role> {
    /// The file whose statement names the package.
    pub from: FileId<R>,
    /// The package.
    pub package: ExternalId<R>,
    /// The hop word of where the statement stands.
    pub loads: Loads,
}

/// A missing import of a file: a statement that names something that
/// does not exist, kept by the name that was looked up, or by the name as
/// written where none was.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Missing<'bytes, R: Role> {
    /// The file whose statement writes it.
    pub from: FileId<R>,
    /// The name, as it was given.
    pub name: &'bytes str,
    /// The hop word of where the statement stands.
    pub loads: Loads,
}

impl<'bytes, R: Role> Graph<'bytes, R> {
    /// Returns the graph's external packages, in the order of their import
    /// roots.
    pub fn externals(&self) -> impl ExactSizeIterator<Item = ExternalId<R>> + use<R> {
        let roots = self
            .sections
            .texts(Section::ExternalNameOffsets, Section::ExternalNameText);
        ids(roots.len(), ExternalId::new)
    }

    /// Returns the external package whose import root is `root`; none
    /// where no edge of the graph goes into such a package.
    #[must_use]
    pub fn external(&self, root: &str) -> Option<ExternalId<R>> {
        let roots = self
            .sections
            .texts(Section::ExternalNameOffsets, Section::ExternalNameText);
        Some(ExternalId::new(u32::try_from(roots.find(root)?).ok()?))
    }

    /// Returns the import root of `package`; none where the graph holds no
    /// such package.
    #[must_use]
    pub fn import_root(&self, package: ExternalId<R>) -> Option<&'bytes str> {
        self.sections
            .texts(Section::ExternalNameOffsets, Section::ExternalNameText)
            .text(place(package.index()))
    }

    /// Returns the edges that go from `file` into external packages, by
    /// their package and then their hop word; none for a file that the
    /// graph does not hold.
    pub fn externals_from(
        &self,
        file: FileId<R>,
    ) -> impl Iterator<Item = External<R>> + use<'bytes, R> {
        let offsets = self.sections.numbers(Section::ExternalOffsets);
        let range = between(offsets, place(file.index())).unwrap_or_default();
        let packages = self.sections.numbers(Section::ExternalTargets);
        let loads = self.sections.bytes(Section::ExternalLoads);
        let packages = packages.get(range.clone()).unwrap_or_default();
        let loads = loads.get(range).unwrap_or_default();
        packages
            .iter()
            .zip(loads)
            .filter_map(move |(package, byte)| {
                Some(External {
                    from: file,
                    package: ExternalId::new(package.get()),
                    loads: Loads::of(*byte)?,
                })
            })
    }

    /// Returns the missing imports of `file`, by their name and then their
    /// hop word; none for a file that the graph does not hold.
    pub fn missing_from(
        &self,
        file: FileId<R>,
    ) -> impl Iterator<Item = Missing<'bytes, R>> + use<'bytes, R> {
        let offsets = self.sections.numbers(Section::MissingOffsets);
        let range = between(offsets, place(file.index())).unwrap_or_default();
        let names = self
            .sections
            .texts(Section::MissingNameOffsets, Section::MissingNameText);
        let loads = self.sections.bytes(Section::MissingLoads);
        range.filter_map(move |at| {
            Some(Missing {
                from: file,
                name: names.text(at)?,
                loads: Loads::of(*loads.get(at)?)?,
            })
        })
    }

    /// Returns how many missing imports the graph keeps.
    #[must_use]
    pub fn missing_count(&self) -> usize {
        self.sections.bytes(Section::MissingLoads).len()
    }
}
