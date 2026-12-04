// SPDX-License-Identifier: MIT OR Apache-2.0
//! The edge rows of a frozen graph as a walk reads them: onward, from each file, through its edge rows and the target sets' files; and back, into each file, through what its snapshot derives once.

use std::marker::PhantomData;

use zerocopy::byteorder::little_endian::U32;

use super::edges::AsRead;
use super::view::Graph;
use crate::edge::Manner;
use crate::id::{FileId, Role};
use crate::snapshot::{RowFrom, Section, Target, Towards, between, place, target};

impl<'bytes, R: Role> Graph<'bytes, R> {
    /// Returns the edge rows read onward from each file, their sections
    /// found once.
    pub(crate) fn onward(&self) -> Onward<'bytes, R> {
        Onward {
            offsets: self.sections.numbers(Section::RowOffsets),
            targets: self.sections.numbers(Section::RowTargets),
            manners: self.sections.numbers(Section::RowManners),
            set_offsets: self.sections.numbers(Section::TargetOffsets),
            set_files: self.sections.numbers(Section::TargetFiles),
            role: PhantomData,
        }
    }

    /// Returns the edge rows read back into each file. The first ask of a
    /// graph's snapshot derives them for every file, once.
    pub(crate) fn back(&self) -> Back<'bytes, R> {
        Back {
            towards: self.towards(),
            role: PhantomData,
        }
    }
}

/// The edge rows of a graph as a walk reads them onward, from each file, and
/// the target sets' files, their sections found once: a walk meets each file
/// at the cost of its edge rows alone, which on most graphs are one or two.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Onward<'bytes, R: Role> {
    /// Where each file's edge rows start.
    offsets: &'bytes [U32],
    /// Each edge row's target.
    targets: &'bytes [U32],
    /// Each edge row's manner.
    manners: &'bytes [U32],
    /// Where each target set's files start.
    set_offsets: &'bytes [U32],
    /// The target sets' files.
    set_files: &'bytes [U32],
    /// The role whose ids the edge rows give.
    role: PhantomData<fn() -> R>,
}

impl<'bytes, R: Role> Onward<'bytes, R> {
    /// Returns the edge rows from `file`, each its manner and its target, in
    /// their order; none for a file that the graph does not hold.
    pub(crate) fn rows(
        &self,
        file: FileId<R>,
    ) -> AsRead<impl DoubleEndedIterator<Item = (Manner, Target)> + use<'bytes, R>> {
        let range = between(self.offsets, place(file.index())).unwrap_or_default();
        let targets = self.targets.get(range.clone()).unwrap_or_default();
        let manners = self.manners.get(range).unwrap_or_default();
        AsRead(
            targets
                .iter()
                .zip(manners)
                .filter_map(|(to, word)| Some((Manner::of(word.get())?, target(to.get())))),
        )
    }

    /// Returns the files that an edge row into `target` goes to: the one
    /// file, or the files of the target set, rising.
    pub(crate) fn targets(
        &self,
        target: Target,
    ) -> impl Iterator<Item = FileId<R>> + use<'bytes, R> {
        let rows = *self;
        let (file, set) = match target {
            Target::File(file) => (u32::try_from(file).ok().map(FileId::new), None),
            Target::Set(set) => (None, Some(set)),
        };
        file.into_iter()
            .chain(set.into_iter().flat_map(move |set| rows.files(set)))
    }

    /// Returns whether an edge row into `target` goes to `file`: the one
    /// file, or a file of the target set, found by binary search since its
    /// files rise.
    pub(crate) fn goes_to(&self, target: Target, file: FileId<R>) -> bool {
        match target {
            Target::File(to) => u32::try_from(to).is_ok_and(|to| to == file.index()),
            Target::Set(set) => {
                let range = between(self.set_offsets, set).unwrap_or_default();
                self.set_files
                    .get(range)
                    .unwrap_or_default()
                    .binary_search_by_key(&file.index(), |held| held.get())
                    .is_ok()
            }
        }
    }

    /// Returns the files of the target set `set`, rising; none past the
    /// graph's target sets.
    pub(crate) fn files(
        &self,
        set: usize,
    ) -> AsRead<impl DoubleEndedIterator<Item = FileId<R>> + use<'bytes, R>> {
        let range = between(self.set_offsets, set).unwrap_or_default();
        AsRead(
            self.set_files
                .get(range)
                .unwrap_or_default()
                .iter()
                .map(|file| FileId::new(file.get())),
        )
    }
}

/// The edge rows of a graph as a walk reads them back, into each file, from
/// what its snapshot derives once.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Back<'bytes, R: Role> {
    /// The edges by the file that they go to.
    towards: &'bytes Towards,
    /// The role whose ids the edge rows give.
    role: PhantomData<fn() -> R>,
}

impl<'bytes, R: Role> Back<'bytes, R> {
    /// Returns the edge rows into `file` alone, each its file and its manner,
    /// by their file, then their manner and their line.
    pub(crate) fn alone(
        self,
        file: FileId<R>,
    ) -> AsRead<impl DoubleEndedIterator<Item = (FileId<R>, Manner)> + use<'bytes, R>> {
        sources_of(self.towards.rows_alone(place(file.index())))
    }

    /// Returns the target sets that hold `file`, rising.
    pub(crate) fn sets(
        self,
        file: FileId<R>,
    ) -> AsRead<impl DoubleEndedIterator<Item = usize> + use<'bytes, R>> {
        let sets = self.towards.sets_of(place(file.index()));
        AsRead(sets.iter().map(|set| place(*set)))
    }

    /// Returns the edge rows into the target set `set`, each its file and
    /// its manner, by their file, then their manner and their line.
    pub(crate) fn rows(
        self,
        set: usize,
    ) -> AsRead<impl DoubleEndedIterator<Item = (FileId<R>, Manner)> + use<'bytes, R>> {
        sources_of(self.towards.rows_of(set))
    }
}

/// Returns the edge rows `rows`, each its file and its manner.
fn sources_of<R: Role>(
    rows: &[RowFrom],
) -> AsRead<impl DoubleEndedIterator<Item = (FileId<R>, Manner)> + use<'_, R>> {
    AsRead(
        rows.iter()
            .filter_map(|(from, manner)| Some((FileId::new(*from), Manner::of(*manner)?))),
    )
}
