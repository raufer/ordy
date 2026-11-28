// SPDX-License-Identifier: MIT OR Apache-2.0
//! The edges of a frozen graph, in both directions: those that go from a file, those that go to it, the line that each keeps, and the labels of their mechanisms.

use std::cmp::Ordering;
use std::iter::Zip;
use std::num::NonZeroU32;
use std::slice::Iter;

use zerocopy::byteorder::little_endian::U32;

use super::files::ids;
use super::view::Graph;
use crate::edge::{Edge, Manner, identity};
use crate::id::{FileId, MechanismId, Role};
use crate::line;
use crate::snapshot::{Section, between, place};

/// Which end of its edges a file is.
#[derive(Clone, Copy, Debug)]
enum End {
    /// The file that each edge goes from.
    From,
    /// The file that each edge goes to.
    To,
}

/// The edges at one file of a frozen graph, in their order: by the file at
/// their other end, then by their mechanism, then by their hop word.
#[derive(Clone, Debug)]
pub struct Edges<'bytes, R: Role> {
    /// The file.
    file: FileId<R>,
    /// Which end of the edges the file is.
    end: End,
    /// The file at the other end of each edge, and each edge's manner.
    others: Zip<Iter<'bytes, U32>, Iter<'bytes, U32>>,
}

impl<R: Role> Iterator for Edges<'_, R> {
    type Item = Edge<R>;

    fn next(&mut self) -> Option<Edge<R>> {
        let (other, word) = self.others.next()?;
        let manner = Manner::of(word.get())?;
        let other = FileId::new(other.get());
        let (from, to) = match self.end {
            End::From => (self.file, other),
            End::To => (other, self.file),
        };
        Some(Edge {
            from,
            to,
            mechanism: MechanismId::new(u32::from(manner.mechanism)),
            loads: manner.loads,
            certainty: manner.certainty,
        })
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.others.size_hint()
    }
}

impl<R: Role> ExactSizeIterator for Edges<'_, R> {}

impl<'bytes, R: Role> Graph<'bytes, R> {
    /// Returns the edges that go from `file`, what it can load, by their
    /// target, then their mechanism, then their hop word; none for a file
    /// that the graph does not hold. A target that several edges go to
    /// arrives several times in a row, once for each edge.
    #[must_use]
    pub fn edges_from(&self, file: FileId<R>) -> Edges<'bytes, R> {
        let sections = [
            Section::OutOffsets,
            Section::OutTargets,
            Section::OutManners,
        ];
        self.edges_at(file, End::From, sections)
    }

    /// Returns the edges that go to `file`, what can load it, by their
    /// source, then their mechanism, then their hop word; none for a file
    /// that the graph does not hold. A source that several edges go from
    /// arrives several times in a row, once for each edge.
    #[must_use]
    pub fn edges_to(&self, file: FileId<R>) -> Edges<'bytes, R> {
        let sections = [Section::InOffsets, Section::InSources, Section::InManners];
        self.edges_at(file, End::To, sections)
    }

    /// Returns the edges at `file`, the given end of each, read from one
    /// direction's three sections.
    fn edges_at(
        &self,
        file: FileId<R>,
        end: End,
        [offsets, others, manner]: [Section; 3],
    ) -> Edges<'bytes, R> {
        let range = between(self.sections.numbers(offsets), place(file.index()));
        let range = range.unwrap_or_default();
        let others = self.sections.numbers(others).get(range.clone());
        let manner = self.sections.numbers(manner).get(range);
        Edges {
            file,
            end,
            others: others
                .unwrap_or_default()
                .iter()
                .zip(manner.unwrap_or_default()),
        }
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
        let offsets = self.sections.numbers(Section::OutOffsets);
        let range = between(offsets, place(edge.from.index()))?;
        let targets = self.sections.numbers(Section::OutTargets);
        let manners = self.sections.numbers(Section::OutManners);
        let lines = self.sections.numbers(Section::OutLines);
        let asked = Manner {
            certainty: edge.certainty,
            loads: edge.loads,
            mechanism: u16::try_from(edge.mechanism.index()).ok()?,
        };
        let asked = (edge.to.index(), identity(asked.word()));
        let (mut low, mut high) = (range.start, range.end);
        while low < high {
            let middle = low + (high - low) / 2;
            let held = (
                targets.get(middle)?.get(),
                identity(manners.get(middle)?.get()),
            );
            match held.cmp(&asked) {
                Ordering::Less => low = middle + 1,
                Ordering::Greater => high = middle,
                Ordering::Equal => return line::of(lines.get(middle)?.get()),
            }
        }
        None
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
