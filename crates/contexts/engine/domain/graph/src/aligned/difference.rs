// SPDX-License-Identifier: MIT OR Apache-2.0
//! The difference of two graphs aligned: the edges, and the edges into external packages, that the base holds and the head does not, and those that the head holds and the base does not.
//!
//! An edge of the one is held by the other where the other holds an edge
//! between the files at the same two paths, of the same label, hop word and
//! certainty; an edge into an external package, where the other's file at
//! the same path has one into the package of the same name, at the same hop
//! word. A line is no part of what is compared. A file's edges are read one
//! by one only where its edge rows do not read the same in both.

use std::cmp::Ordering;

use zerocopy::byteorder::little_endian::U32;

use super::paired::{Alignment, NONE};
use crate::edge::{Certainty, Edge, Loads};
use crate::graph::External;
use crate::id::{Base, FileId, Head};
use crate::snapshot::{Section, Sections, Target, between, place, target};

/// The difference of two graphs aligned, a base and a head: what each holds
/// and the other does not.
///
/// An edge whose certainty is not the same in both is in both lists: as
/// the base holds it, and as the head does. Each list is in its graph's
/// order, which is that of the paths, the labels and the names, so that
/// the difference is the same whatever order the graphs were built in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Difference {
    /// The edges of the base that the head does not hold.
    pub removed: Vec<Edge<Base>>,
    /// The edges of the head that the base does not hold.
    pub added: Vec<Edge<Head>>,
    /// The edges into external packages of the base that the head does
    /// not hold.
    pub removed_externals: Vec<External<Base>>,
    /// The edges into external packages of the head that the base does not
    /// hold.
    pub added_externals: Vec<External<Head>>,
}

impl Difference {
    /// Returns whether the two graphs hold the same edges and the same
    /// edges into external packages.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.removed.is_empty()
            && self.added.is_empty()
            && self.removed_externals.is_empty()
            && self.added_externals.is_empty()
    }
}

/// The sections that hold the edges: where the two graphs hold them as the
/// same bytes, and the same files and labels, they hold the same edges.
const ROWS: [Section; 5] = [
    Section::RowOffsets,
    Section::RowTargets,
    Section::RowManners,
    Section::TargetOffsets,
    Section::TargetFiles,
];

/// The sections that hold the edges into external packages: where the two
/// graphs hold them as the same bytes, and the same files and packages,
/// they hold the same such edges.
const OUTSIDE: [Section; 3] = [
    Section::ExternalOffsets,
    Section::ExternalTargets,
    Section::ExternalLoads,
];

/// An edge as the two graphs compare it: its target's place in the head,
/// its label's place in the head, its hop word and its certainty.
type Told = (u32, u32, Loads, Certainty);

impl Alignment<'_, '_> {
    /// Returns the difference of the two graphs: the edges and the edges
    /// into external packages that each holds and the other does not.
    #[must_use]
    pub fn difference(&self) -> Difference {
        let (old, new) = (self.base.sections(), self.head.sections());
        let labels = paired(&old, &new, Section::LabelOffsets, Section::LabelText);
        let packages = paired(
            &old,
            &new,
            Section::ExternalNameOffsets,
            Section::ExternalNameText,
        );
        let same = |sections: &[Section]| {
            self.same_files()
                && sections
                    .iter()
                    .all(|section| old.bytes(*section) == new.bytes(*section))
        };
        let rows = labels.is_none() && same(&ROWS);
        let outside = packages.is_none() && same(&OUTSIDE);
        let mut difference = Difference::default();
        for file in self.base.files() {
            let Some(head) = self.head_file(file) else {
                difference.removed.extend(self.base.edges_from(file));
                difference
                    .removed_externals
                    .extend(self.base.externals_from(file));
                continue;
            };
            if !rows && !self.same_rows(file, head, labels.as_deref()) {
                self.edges_of(file, head, labels.as_deref(), &mut difference);
            }
            if !outside {
                self.externals_of(file, head, packages.as_deref(), &mut difference);
            }
        }
        for file in self
            .head
            .files()
            .filter(|file| self.base_file(*file).is_none())
        {
            difference.added.extend(self.head.edges_from(file));
            difference
                .added_externals
                .extend(self.head.externals_from(file));
        }
        difference.removed.sort_unstable();
        difference.added.sort_unstable();
        difference.removed_externals.sort_unstable();
        difference.added_externals.sort_unstable();
        difference
    }

    /// Returns whether the edge rows of `file`, of the base, read the same
    /// as those of `head`, of the head: the same manners, each label at its
    /// place in the head by `labels` or at its own where that is none, and
    /// the same targets, each file at its path. Rows that read the same hold
    /// the same edges; rows that do not may too, split by other lines.
    fn same_rows(&self, file: FileId<Base>, head: FileId<Head>, labels: Option<&[u32]>) -> bool {
        let (old, new) = (self.base.sections(), self.head.sections());
        let rows = |sections: &Sections<'_>, at: u32| {
            between(sections.numbers(Section::RowOffsets), place(at)).unwrap_or_default()
        };
        let (left, right) = (rows(&old, file.index()), rows(&new, head.index()));
        if left.len() != right.len() {
            return false;
        }
        let pairs = left.zip(right);
        pairs.into_iter().all(|(at, to)| {
            let manner = |sections: &Sections<'_>, at: usize| {
                sections
                    .numbers(Section::RowManners)
                    .get(at)
                    .map(|word| word.get())
            };
            let (Some(was), Some(is)) = (manner(&old, at), manner(&new, to)) else {
                return false;
            };
            let label = place(was >> 16);
            let mapped = labels.map_or(Some(was >> 16), |labels| labels.get(label).copied());
            mapped.is_some_and(|label| label != NONE && (was & 0xFFFF) | (label << 16) == is)
                && self.same_targets(at, to)
        })
    }

    /// Returns whether the base's edge row at `at` and the head's at `to`
    /// go to the files at the same paths.
    fn same_targets(&self, at: usize, to: usize) -> bool {
        let (Some(left), Some(right)) = (
            targets(&self.base.sections(), at),
            targets(&self.head.sections(), to),
        ) else {
            return false;
        };
        if left.len() != right.len() {
            return false;
        }
        if self.same_files() {
            return left.zip(right).all(|(was, is)| was == is);
        }
        left.zip(right).all(|(was, is)| {
            let paired = self.base.file_at(was).and_then(|file| self.head_file(file));
            paired.is_some_and(|paired| paired.index() == is)
        })
    }

    /// Puts in `difference` the edges of `file`, of the base, that `head`,
    /// of the head, does not hold, and those of `head` that `file` does not.
    fn edges_of(
        &self,
        file: FileId<Base>,
        head: FileId<Head>,
        labels: Option<&[u32]>,
        difference: &mut Difference,
    ) {
        let mut was: Vec<(Told, Edge<Base>)> = Vec::new();
        for edge in self.base.edges_from(file) {
            let to = self.head_file(edge.to).map(FileId::index);
            let label = edge.mechanism.index();
            let label = labels.map_or(Some(label), |labels| labels.get(place(label)).copied());
            match (to, label.filter(|label| *label != NONE)) {
                (Some(to), Some(label)) => {
                    was.push(((to, label, edge.loads, edge.certainty), edge));
                }
                _ => difference.removed.push(edge),
            }
        }
        let mut is: Vec<(Told, Edge<Head>)> = self
            .head
            .edges_from(head)
            .map(|edge| {
                (
                    (
                        edge.to.index(),
                        edge.mechanism.index(),
                        edge.loads,
                        edge.certainty,
                    ),
                    edge,
                )
            })
            .collect();
        was.sort_unstable_by_key(|(told, _)| *told);
        is.sort_unstable_by_key(|(told, _)| *told);
        merged(&was, &is, &mut difference.removed, &mut difference.added);
    }

    /// Puts in `difference` the edges into external packages of `file`, of
    /// the base, that `head`, of the head, does not hold, and those of
    /// `head` that `file` does not.
    fn externals_of(
        &self,
        file: FileId<Base>,
        head: FileId<Head>,
        packages: Option<&[u32]>,
        difference: &mut Difference,
    ) {
        let mut was: Vec<((u32, Loads), External<Base>)> = Vec::new();
        for edge in self.base.externals_from(file) {
            let package = edge.package.index();
            let package = packages.map_or(Some(package), |packages| {
                packages.get(place(package)).copied()
            });
            match package.filter(|package| *package != NONE) {
                Some(package) => was.push(((package, edge.loads), edge)),
                None => difference.removed_externals.push(edge),
            }
        }
        let is: Vec<((u32, Loads), External<Head>)> = self
            .head
            .externals_from(head)
            .map(|edge| ((edge.package.index(), edge.loads), edge))
            .collect();
        merged(
            &was,
            &is,
            &mut difference.removed_externals,
            &mut difference.added_externals,
        );
    }
}

/// Returns the files that the edge row at `at` goes to, by their places;
/// none where the graph holds no such edge row.
fn targets<'bytes>(sections: &Sections<'bytes>, at: usize) -> Option<Targets<'bytes>> {
    let number = sections.numbers(Section::RowTargets).get(at)?.get();
    Some(match target(number) {
        Target::File(file) => Targets::One(Some(u32::try_from(file).ok()?)),
        Target::Set(set) => {
            let offsets = sections.numbers(Section::TargetOffsets);
            let files = sections.numbers(Section::TargetFiles);
            Targets::Set(files.get(between(offsets, set)?)?.iter())
        }
    })
}

/// The files that one edge row goes to, by their places.
enum Targets<'bytes> {
    /// One file, until it is read.
    One(Option<u32>),
    /// The files of a target set still to read.
    Set(std::slice::Iter<'bytes, U32>),
}

impl Iterator for Targets<'_> {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        match self {
            Self::One(file) => file.take(),
            Self::Set(files) => files.next().map(|file| file.get()),
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let left = match self {
            Self::One(file) => usize::from(file.is_some()),
            Self::Set(files) => files.len(),
        };
        (left, Some(left))
    }
}

impl ExactSizeIterator for Targets<'_> {}

/// Puts each item of `was` whose key `is` lacks in `removed`, and each of
/// `is` whose key `was` lacks in `added`; both are sorted by their keys,
/// none twice.
fn merged<K: Ord + Copy, A: Copy, B: Copy>(
    was: &[(K, A)],
    is: &[(K, B)],
    removed: &mut Vec<A>,
    added: &mut Vec<B>,
) {
    let (mut at, mut to) = (0, 0);
    loop {
        match (was.get(at), is.get(to)) {
            (Some((left, old)), Some((right, new))) => match left.cmp(right) {
                Ordering::Less => {
                    removed.push(*old);
                    at += 1;
                }
                Ordering::Greater => {
                    added.push(*new);
                    to += 1;
                }
                Ordering::Equal => (at, to) = (at + 1, to + 1),
            },
            (Some((_, old)), None) => {
                removed.push(*old);
                at += 1;
            }
            (None, Some((_, new))) => {
                added.push(*new);
                to += 1;
            }
            (None, None) => return,
        }
    }
}

/// Returns, for each text of the base's list bounded by `offsets` in
/// `text`, the place of the same text in the head's, or the number that
/// stands for none; none where the two lists are the same bytes, and each
/// text is at its own place.
fn paired(
    old: &Sections<'_>,
    new: &Sections<'_>,
    offsets: Section,
    text: Section,
) -> Option<Vec<u32>> {
    if old.bytes(offsets) == new.bytes(offsets) && old.bytes(text) == new.bytes(text) {
        return None;
    }
    let (olds, news) = (old.texts(offsets, text), new.texts(offsets, text));
    let mut places = vec![NONE; olds.len()];
    let (mut at, mut to) = (0, 0);
    while let (Some(left), Some(right)) = (olds.bytes(at), news.bytes(to)) {
        match left.cmp(right) {
            Ordering::Less => at += 1,
            Ordering::Greater => to += 1,
            Ordering::Equal => {
                if let Some(slot) = places.get_mut(at) {
                    *slot = u32::try_from(to).unwrap_or(NONE);
                }
                (at, to) = (at + 1, to + 1);
            }
        }
    }
    Some(places)
}
