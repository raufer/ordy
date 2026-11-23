// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files of a frozen graph: each by its id, its path and its kind.

use super::view::Graph;
use crate::id::{FileId, Role};
use crate::kind::Kind;
use crate::snapshot::{Section, place};

/// Returns the ids `0` up to `count` of a list, each made by `id`; the ids
/// that a number of 4 bytes names, where the list were longer.
pub(super) fn ids<I>(count: usize, id: fn(u32) -> I) -> impl ExactSizeIterator<Item = I> {
    (0..u32::try_from(count).unwrap_or(u32::MAX)).map(id)
}

impl<'bytes, R: Role> Graph<'bytes, R> {
    /// Returns the graph's files, in the order of their paths, two paths
    /// compared byte by byte, which is character by character, by code
    /// point.
    pub fn files(&self) -> impl ExactSizeIterator<Item = FileId<R>> + use<R> {
        ids(self.sections.bytes(Section::Kinds).len(), FileId::new)
    }

    /// Returns the file at `index` of the graph's files, in the order of
    /// their paths, counted from 0: the id whose [`FileId::index`] is
    /// `index`; none where the graph holds no file there. So a caller
    /// keeps what it knows of each file in a list of as many places as the
    /// graph has files, and comes back from a place to its file.
    #[must_use]
    pub fn file_at(&self, index: u32) -> Option<FileId<R>> {
        let files = self.sections.bytes(Section::Kinds).len();
        (place(index) < files).then_some(FileId::new(index))
    }

    /// Returns the file at `path`; none where the graph has none there.
    #[must_use]
    pub fn file(&self, path: &str) -> Option<FileId<R>> {
        let paths = self.sections.texts(Section::PathOffsets, Section::PathText);
        Some(FileId::new(u32::try_from(paths.find(path)?).ok()?))
    }

    /// Returns the path of `file`; none where the graph holds no such
    /// file, as for an id of a larger graph of the same role.
    #[must_use]
    pub fn path(&self, file: FileId<R>) -> Option<&'bytes str> {
        self.sections
            .texts(Section::PathOffsets, Section::PathText)
            .text(place(file.index()))
    }

    /// Returns the kind of `file`; none where the graph holds no such file.
    #[must_use]
    pub fn kind(&self, file: FileId<R>) -> Option<Kind> {
        let kinds = self.sections.bytes(Section::Kinds);
        Kind::of(*kinds.get(place(file.index()))?)
    }
}
