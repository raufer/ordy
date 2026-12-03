// SPDX-License-Identifier: MIT OR Apache-2.0
//! The edges of a frozen graph, in both directions: those that go from a file, read from its edge rows; those that go to it, read from the edge rows into it alone and through the target sets that hold it; the line that each keeps; and the labels of their mechanisms.

use std::iter::Zip;
use std::marker::PhantomData;
use std::num::NonZeroU32;
use std::slice::Iter;

use zerocopy::byteorder::little_endian::U32;

use super::files::ids;
use super::view::Graph;
use crate::edge::{Edge, Manner, identity};
use crate::id::{FileId, MechanismId, Role};
use crate::line;
use crate::snapshot::{RowFrom, Section, Target, Towards, between, place, target};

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
/// go to a file come first by the edge rows into it alone, then by the target
/// set that holds it and the edge row that goes to the target set; the edge
/// rows of each by the file that they go from, then their manner and their
/// line.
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
    /// From the file: its edge rows, each a target and a manner; the target
    /// sets' files; and the files of the edge row being read, with its manner.
    From {
        /// The edge rows still to read: each one's target and manner.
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
    /// target set; and the edge rows being read, each its file and its
    /// manner, first those into the file alone, then those of a target set.
    To {
        /// The target sets still to read.
        sets: Iter<'bytes, u32>,
        /// The edges by the file that they go to.
        towards: &'bytes Towards,
        /// The edge rows being read: into the file alone, then into the
        /// target set being read.
        rows: Iter<'bytes, RowFrom>,
    },
}

impl<R: Role> Edges<'_, R> {
    /// Returns the next edge from the file: the next file of its edge row's
    /// target set, or the first of the next edge row, which is its one file
    /// where it goes to one alone.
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
            let (to, word) = next(rows)?;
            match target(to.get()) {
                Target::File(to) => {
                    let to = FileId::new(u32::try_from(to).ok()?);
                    return Some(edge(self.file, to, Manner::of(word.get())?));
                }
                Target::Set(set) => {
                    *files = set_files.get(between(set_offsets, set)?)?.iter();
                    *manner = word.get();
                }
            }
        }
    }

    /// Returns the next edge to the file: the next edge row being read, or the
    /// first into the next target set that holds the file.
    fn next_to(&mut self) -> Option<Edge<R>> {
        let Way::To {
            sets,
            towards,
            rows,
        } = &mut self.way
        else {
            return None;
        };
        loop {
            if let Some((from, manner)) = next(rows) {
                let manner = Manner::of(*manner)?;
                return Some(edge(FileId::new(*from), self.file, manner));
            }
            let set = next(sets)?;
            *rows = towards.rows_of(place(*set)).iter();
        }
    }
}

/// Returns how many edges the edge rows whose targets are `targets` hold:
/// one for each row into one file, and its target set's files for each
/// other, whose offsets are `set_offsets`.
fn edges_of(targets: &[U32], set_offsets: &[U32]) -> usize {
    targets
        .iter()
        .map(|to| match target(to.get()) {
            Target::File(_) => 1,
            Target::Set(set) => between(set_offsets, set).map_or(0, |range| range.len()),
        })
        .sum()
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
        let targets = self.sections.numbers(Section::RowTargets);
        let manners = self.sections.numbers(Section::RowManners);
        let targets = targets.get(range.clone()).unwrap_or_default();
        let manners = manners.get(range).unwrap_or_default();
        let set_offsets = self.sections.numbers(Section::TargetOffsets);
        Edges {
            file,
            left: edges_of(targets, set_offsets),
            way: Way::From {
                rows: targets.iter().zip(manners),
                set_offsets,
                set_files: self.sections.numbers(Section::TargetFiles),
                files: [].iter(),
                manner: 0,
            },
        }
    }

    /// Returns the edges that go to `file`, what can load it: first by the
    /// edge rows into it alone, then by the target set that holds it, in the
    /// order of the target sets, and the edge rows that go to the target set;
    /// the edge rows of each by the file that they go from, then their manner,
    /// then their line. None for a file that the graph does not hold. A source
    /// that several edges go from arrives once for each edge. The first ask
    /// of a graph's snapshot derives these edges for every file, once.
    #[must_use]
    pub fn edges_to(&self, file: FileId<R>) -> Edges<'bytes, R> {
        let towards = self.towards();
        let alone = towards.rows_alone(place(file.index()));
        let sets = towards.sets_of(place(file.index()));
        let into_sets: usize = sets
            .iter()
            .map(|set| towards.rows_of(place(*set)).len())
            .sum();
        Edges {
            file,
            left: alone.len() + into_sets,
            way: Way::To {
                sets: sets.iter(),
                towards,
                rows: alone.iter(),
            },
        }
    }

    /// Returns how many edges the graph holds: the files of each edge row's
    /// target.
    #[must_use]
    pub fn edge_count(&self) -> usize {
        let set_offsets = self.sections.numbers(Section::TargetOffsets);
        edges_of(self.sections.numbers(Section::RowTargets), set_offsets)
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
        let targets = self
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
        let rows = targets.iter().zip(manners).zip(lines).skip(first);
        for ((to, word), line) in rows {
            if identity(word.get()) != asked {
                break;
            }
            let holds = match target(to.get()) {
                Target::File(file) => file == place(edge.to.index()),
                Target::Set(set) => set_files
                    .get(between(set_offsets, set)?)?
                    .binary_search_by_key(&edge.to.index(), |file| file.get())
                    .is_ok(),
            };
            if holds {
                return line::of(line.get());
            }
        }
        None
    }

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

    /// Returns how many target sets the graph holds.
    #[cfg(test)]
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
    pub(crate) fn into(&self, target: Target) -> impl Iterator<Item = FileId<R>> + use<'bytes, R> {
        let rows = *self;
        let (file, set) = match target {
            Target::File(file) => (u32::try_from(file).ok().map(FileId::new), None),
            Target::Set(set) => (None, Some(set)),
        };
        file.into_iter()
            .chain(set.into_iter().flat_map(move |set| rows.files(set)))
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
