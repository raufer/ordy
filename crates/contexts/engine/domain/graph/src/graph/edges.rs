// SPDX-License-Identifier: MIT OR Apache-2.0
//! The edges of a frozen graph, in both directions: those that go from a file, read from its edge rows; those that go to it, read through the target sets that hold it; the line that each keeps; and the labels of their mechanisms.

use std::iter::Zip;
use std::num::NonZeroU32;
use std::slice::Iter;

use zerocopy::byteorder::little_endian::U32;

use super::files::ids;
use super::view::Graph;
use crate::edge::{Edge, Manner, identity};
use crate::id::{FileId, MechanismId, Role};
use crate::line;
use crate::snapshot::{Section, Towards, between, place};

#[cfg(test)]
thread_local! {
    /// The draws that shuffle the edges at a file on this thread, where a
    /// test asks it: a knob, so that a law holds no answer to depend on
    /// the edges' order.
    static SHUFFLED: std::cell::RefCell<Option<fastrand::Rng>> =
        const { std::cell::RefCell::new(None) };
}

/// Returns what `read` gives while the edges at each file are read in an order
/// drawn from `seed`, on this thread: each next edge from the front or from the
/// back of its edge row, each next edge row or target set from the front or the
/// back of the file's.
#[cfg(test)]
pub(crate) fn shuffled<T>(seed: u64, read: impl FnOnce() -> T) -> T {
    SHUFFLED.with(|draws| *draws.borrow_mut() = Some(fastrand::Rng::with_seed(seed)));
    let read = read();
    SHUFFLED.with(|draws| *draws.borrow_mut() = None);
    read
}

/// Returns whether the next edge is read from the back: only ever where a
/// test shuffles the edges.
fn from_the_back() -> bool {
    #[cfg(test)]
    return SHUFFLED.with(|draws| draws.borrow_mut().as_mut().is_some_and(fastrand::Rng::bool));
    #[cfg(not(test))]
    false
}

/// Returns the next item of `items`, from the front, or from the back where
/// a test shuffles the edges.
fn next<I: DoubleEndedIterator>(items: &mut I) -> Option<I::Item> {
    if from_the_back() {
        items.next_back()
    } else {
        items.next()
    }
}

/// Items read in their order, or, where a test shuffles the edges, each
/// next from the front or the back of what is left.
#[derive(Clone, Debug)]
pub(crate) struct AsRead<I>(I);

impl<I: DoubleEndedIterator> Iterator for AsRead<I> {
    type Item = I::Item;

    fn next(&mut self) -> Option<I::Item> {
        next(&mut self.0)
    }
}

/// The edges at one file of a frozen graph, in the order of its edge rows: by
/// their manner, then their line, then the file at their other end. Those that
/// go to a file come by the target set that holds it, then by the edge row that
/// goes to the target set, which is by the file that the edge row goes from,
/// then its manner and its line.
#[derive(Clone, Debug)]
pub struct Edges<'bytes, R: Role> {
    /// The file.
    file: FileId<R>,
    /// The edges still to come.
    left: usize,
    /// Where they are read from.
    way: Way<'bytes>,
}

/// Where the edges at a file are read from.
#[derive(Clone, Debug)]
enum Way<'bytes> {
    /// From the file: its edge rows, each a target set and a manner; the target
    /// sets' files; and the files of the edge row being read, with its manner.
    From {
        /// The edge rows still to read: each one's target set and manner.
        rows: Zip<Iter<'bytes, U32>, Iter<'bytes, U32>>,
        /// Where each target set's files start.
        set_offsets: &'bytes [U32],
        /// The target sets' files.
        set_files: &'bytes [U32],
        /// The files of the edge row being read.
        files: Iter<'bytes, U32>,
        /// Its manner.
        manner: u32,
    },
    /// To the file: the target sets that hold it; the edge rows that go to each
    /// target set, each edge row's file and manner; and the edge rows of the
    /// target set being read.
    To {
        /// The target sets still to read.
        sets: Iter<'bytes, u32>,
        /// The edges by the file that they go to.
        towards: &'bytes Towards,
        /// Each edge row's manner.
        manners: &'bytes [U32],
        /// The edge rows of the target set being read.
        rows: Iter<'bytes, u32>,
    },
}

impl<R: Role> Edges<'_, R> {
    /// Returns the next edge from the file: the next file of its edge row, or
    /// the first of the next edge row.
    fn next_from(&mut self) -> Option<Edge<R>> {
        let Way::From {
            rows,
            set_offsets,
            set_files,
            files,
            manner,
        } = &mut self.way
        else {
            return None;
        };
        loop {
            if let Some(to) = next(files) {
                let manner = Manner::of(*manner)?;
                return Some(edge(self.file, FileId::new(to.get()), manner));
            }
            let (set, word) = next(rows)?;
            let range = between(set_offsets, place(set.get()))?;
            *files = set_files.get(range)?.iter();
            *manner = word.get();
        }
    }

    /// Returns the next edge to the file: the next edge row into the target set
    /// being read, or the first into the next target set that holds the file.
    fn next_to(&mut self) -> Option<Edge<R>> {
        let Way::To {
            sets,
            towards,
            manners,
            rows,
        } = &mut self.way
        else {
            return None;
        };
        loop {
            if let Some(row) = next(rows) {
                let row = place(*row);
                let from = towards.source(row)?;
                let manner = Manner::of(manners.get(row)?.get())?;
                return Some(edge(FileId::new(from), self.file, manner));
            }
            let set = next(sets)?;
            *rows = towards.rows_of(place(*set)).iter();
        }
    }
}

/// Returns the edge from `from` to `to` of `manner`.
fn edge<R: Role>(from: FileId<R>, to: FileId<R>, manner: Manner) -> Edge<R> {
    Edge {
        from,
        to,
        mechanism: MechanismId::new(u32::from(manner.mechanism)),
        loads: manner.loads,
        certainty: manner.certainty,
    }
}

impl<R: Role> Iterator for Edges<'_, R> {
    type Item = Edge<R>;

    fn next(&mut self) -> Option<Edge<R>> {
        let edge = match self.way {
            Way::From { .. } => self.next_from(),
            Way::To { .. } => self.next_to(),
        }?;
        self.left = self.left.saturating_sub(1);
        Some(edge)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.left, Some(self.left))
    }
}

impl<R: Role> ExactSizeIterator for Edges<'_, R> {}

impl<'bytes, R: Role> Graph<'bytes, R> {
    /// Returns the edges that go from `file`, what it can load, in the
    /// order of its edge rows: by their manner, which is their mechanism, then
    /// their hop word, then their certainty; then by their line; then by
    /// their target. None for a file that the graph does not hold. A
    /// target that several edges go to arrives once for each edge.
    #[must_use]
    pub fn edges_from(&self, file: FileId<R>) -> Edges<'bytes, R> {
        let offsets = self.sections.numbers(Section::RowOffsets);
        let range = between(offsets, place(file.index())).unwrap_or_default();
        let sets = self.sections.numbers(Section::RowTargets);
        let manners = self.sections.numbers(Section::RowManners);
        let sets = sets.get(range.clone()).unwrap_or_default();
        let manners = manners.get(range).unwrap_or_default();
        let set_offsets = self.sections.numbers(Section::TargetOffsets);
        let left = sets
            .iter()
            .filter_map(|set| between(set_offsets, place(set.get())))
            .map(|range| range.len())
            .sum();
        Edges {
            file,
            left,
            way: Way::From {
                rows: sets.iter().zip(manners),
                set_offsets,
                set_files: self.sections.numbers(Section::TargetFiles),
                files: [].iter(),
                manner: 0,
            },
        }
    }

    /// Returns the edges that go to `file`, what can load it: by the target set
    /// of files that holds it, in the order of the target sets, then by the
    /// edge row that goes to the target set, which is by the file that the edge
    /// row goes from, then its manner, then its line. None for a file that the
    /// graph does not hold. A source that several edges go from arrives once
    /// for each edge. The first ask of a graph's snapshot derives these edges
    /// for every file, once.
    #[must_use]
    pub fn edges_to(&self, file: FileId<R>) -> Edges<'bytes, R> {
        let towards = self.towards();
        let sets = towards.sets_of(place(file.index()));
        let left = sets
            .iter()
            .map(|set| towards.rows_of(place(*set)).len())
            .sum();
        Edges {
            file,
            left,
            way: Way::To {
                sets: sets.iter(),
                towards,
                manners: self.sections.numbers(Section::RowManners),
                rows: [].iter(),
            },
        }
    }

    /// Returns how many edges the graph holds: the files of each edge row's
    /// target set.
    #[must_use]
    pub fn edge_count(&self) -> usize {
        let set_offsets = self.sections.numbers(Section::TargetOffsets);
        self.sections
            .numbers(Section::RowTargets)
            .iter()
            .filter_map(|set| between(set_offsets, place(set.get())))
            .map(|range| range.len())
            .sum()
    }

    /// Returns the line that `edge` keeps: the line, counted from 1, on
    /// which the first statement of the file that it goes from that gives
    /// it as it is kept starts (2.32 of `docs/spec/graph.md`); none where
    /// no statement gives it so, and for an edge that the graph does not
    /// hold. The edge is found by what tells two edges apart, its two
    /// files, its mechanism and its hop word, whatever certainty it is
    /// asked with; so an edge asked as it goes to a file has the line of
    /// the file that it goes from.
    #[must_use]
    pub fn line(&self, edge: Edge<R>) -> Option<NonZeroU32> {
        let offsets = self.sections.numbers(Section::RowOffsets);
        let range = between(offsets, place(edge.from.index()))?;
        let sets = self
            .sections
            .numbers(Section::RowTargets)
            .get(range.clone())?;
        let manners = self
            .sections
            .numbers(Section::RowManners)
            .get(range.clone())?;
        let lines = self.sections.numbers(Section::RowLines).get(range)?;
        let asked = Manner {
            certainty: edge.certainty,
            loads: edge.loads,
            mechanism: u16::try_from(edge.mechanism.index()).ok()?,
        };
        let asked = identity(asked.word());
        // A file's edge rows of one mechanism and one hop word stand together,
        // and no two of them hold one target.
        let first = manners.partition_point(|word| identity(word.get()) < asked);
        let set_offsets = self.sections.numbers(Section::TargetOffsets);
        let set_files = self.sections.numbers(Section::TargetFiles);
        let rows = sets.iter().zip(manners).zip(lines).skip(first);
        for ((set, word), line) in rows {
            if identity(word.get()) != asked {
                break;
            }
            let files = set_files.get(between(set_offsets, place(set.get()))?)?;
            if files
                .binary_search_by_key(&edge.to.index(), |file| file.get())
                .is_ok()
            {
                return line::of(line.get());
            }
        }
        None
    }

    /// Returns the edge rows from `file`, each its manner and its target
    /// set, in their order; none for a file that the graph does not hold.
    pub(crate) fn rows_from(
        &self,
        file: FileId<R>,
    ) -> AsRead<impl DoubleEndedIterator<Item = (Manner, usize)> + use<'bytes, R>> {
        let offsets = self.sections.numbers(Section::RowOffsets);
        let range = between(offsets, place(file.index())).unwrap_or_default();
        let sets = self.sections.numbers(Section::RowTargets);
        let manners = self.sections.numbers(Section::RowManners);
        let sets = sets.get(range.clone()).unwrap_or_default();
        let manners = manners.get(range).unwrap_or_default();
        AsRead(
            sets.iter()
                .zip(manners)
                .filter_map(|(set, word)| Some((Manner::of(word.get())?, place(set.get())))),
        )
    }

    /// Returns the files of the target set `set`, rising; none past the
    /// graph's target sets.
    pub(crate) fn target_files(
        &self,
        set: usize,
    ) -> AsRead<impl DoubleEndedIterator<Item = FileId<R>> + use<'bytes, R>> {
        let offsets = self.sections.numbers(Section::TargetOffsets);
        let range = between(offsets, set).unwrap_or_default();
        let files = self.sections.numbers(Section::TargetFiles);
        AsRead(
            files
                .get(range)
                .unwrap_or_default()
                .iter()
                .map(|file| FileId::new(file.get())),
        )
    }

    /// Returns the target sets that hold `file`, rising. The first ask of a
    /// graph's snapshot derives them for every file, once.
    pub(crate) fn sets_holding(
        &self,
        file: FileId<R>,
    ) -> AsRead<impl DoubleEndedIterator<Item = usize> + use<'bytes, R>> {
        let sets = self.towards().sets_of(place(file.index()));
        AsRead(sets.iter().map(|set| place(*set)))
    }

    /// Returns the edge rows into the target set `set`, each its file and
    /// its manner, by their file, then their manner and their line.
    pub(crate) fn rows_into(
        &self,
        set: usize,
    ) -> AsRead<impl DoubleEndedIterator<Item = (FileId<R>, Manner)> + use<'bytes, R>> {
        let towards = self.towards();
        let manners = self.sections.numbers(Section::RowManners);
        AsRead(towards.rows_of(set).iter().filter_map(move |row| {
            let row = place(*row);
            let from = FileId::new(towards.source(row)?);
            Some((from, Manner::of(manners.get(row)?.get())?))
        }))
    }

    /// Returns how many target sets the graph holds.
    pub(crate) fn target_set_count(&self) -> usize {
        self.sections
            .numbers(Section::TargetOffsets)
            .len()
            .saturating_sub(1)
    }

    /// Returns the graph's mechanisms, in the order of their labels.
    pub fn mechanisms(&self) -> impl ExactSizeIterator<Item = MechanismId<R>> + use<R> {
        let labels = self
            .sections
            .texts(Section::LabelOffsets, Section::LabelText);
        ids(labels.len(), MechanismId::new)
    }

    /// Returns the mechanism whose label is `label`; none where no edge of
    /// the graph is known by it.
    #[must_use]
    pub fn mechanism(&self, label: &str) -> Option<MechanismId<R>> {
        let labels = self
            .sections
            .texts(Section::LabelOffsets, Section::LabelText);
        Some(MechanismId::new(u32::try_from(labels.find(label)?).ok()?))
    }

    /// Returns the label of `mechanism`; none where the graph holds no
    /// such mechanism.
    #[must_use]
    pub fn label(&self, mechanism: MechanismId<R>) -> Option<&'bytes str> {
        self.sections
            .texts(Section::LabelOffsets, Section::LabelText)
            .text(place(mechanism.index()))
    }
}
