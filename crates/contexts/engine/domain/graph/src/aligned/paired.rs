// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files of two graphs paired by their paths.

use std::cmp::Ordering;

use crate::graph::Graph;
use crate::id::{Base, FileId, Head};
use crate::snapshot::{Section, Sections, place};

/// Two graphs aligned: each file of the base paired with the file of the
/// head at the same path, or with none, and each file of the head with the
/// file of the base, or with none.
///
/// It is the one bridge between the ids of the two graphs, whose types
/// never mix: an id of the base gives the id of the head at its path, and
/// back. It pairs the files by their paths alone, whatever their kinds,
/// edges, units or names; two graphs of the same paths pair each file with
/// the file at its own place.
///
/// # Examples
///
/// ```
/// use ordy_graph::{Alignment, Base, Builder, Graph, Head, Kind, Overlay};
///
/// let mut builder = Builder::default();
/// builder.file("app.py", Kind::Source);
/// builder.file("billing/ledger.py", Kind::Source);
/// let snapshot = builder.freeze()?;
/// let base: Graph<'_, Base> = Graph::of(&snapshot);
///
/// let mut overlay = Overlay::default();
/// overlay.file("billing/audit.py");
/// let overlaid = base.overlaid(&overlay)?;
/// let head: Graph<'_, Head> = Graph::of(&overlaid);
///
/// let aligned = Alignment::of(base, head);
/// let ledger = base.file("billing/ledger.py").ok_or("the base holds the file")?;
/// let audit = head.file("billing/audit.py").ok_or("the head holds the file")?;
///
/// assert_eq!(aligned.head_file(ledger), head.file("billing/ledger.py"));
/// assert_eq!(aligned.base_file(audit), None);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Debug)]
pub struct Alignment<'base, 'head> {
    /// The base.
    pub(super) base: Graph<'base, Base>,
    /// The head.
    pub(super) head: Graph<'head, Head>,
    /// How the files are paired.
    files: Paired,
}

/// How the files of two graphs are paired.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Paired {
    /// Each file with the file at its own place: the two graphs hold the
    /// same paths.
    Same,
    /// Each file by its path.
    Merged {
        /// For each file of the base, the place of the head's file at its
        /// path, or the number that stands for none.
        heads: Vec<u32>,
        /// For each file of the head, the place of the base's file at its
        /// path, or the number that stands for none.
        bases: Vec<u32>,
    },
}

/// The number that stands for no file paired.
pub(super) const NONE: u32 = u32::MAX;

impl<'base, 'head> Alignment<'base, 'head> {
    /// Returns `base` and `head` aligned: their files paired by one merge
    /// of their paths, which each graph keeps in order, or with no merge
    /// where the two hold the same paths.
    #[must_use]
    pub fn of(base: Graph<'base, Base>, head: Graph<'head, Head>) -> Self {
        let (old, new) = (base.sections(), head.sections());
        let files = match texts_paired(&old, &new, Section::PathOffsets, Section::PathText) {
            None => Paired::Same,
            Some((heads, bases)) => Paired::Merged { heads, bases },
        };
        Self { base, head, files }
    }

    /// Returns the base.
    #[must_use]
    pub const fn base(&self) -> Graph<'base, Base> {
        self.base
    }

    /// Returns the head.
    #[must_use]
    pub const fn head(&self) -> Graph<'head, Head> {
        self.head
    }

    /// Returns whether each file is paired with the file at its own place:
    /// the two graphs hold the same paths.
    #[must_use]
    pub fn same_files(&self) -> bool {
        self.files == Paired::Same
    }

    /// Returns the head's file at the path of `file`, a file of the base;
    /// none where the head holds no file there, or the base holds no such
    /// file.
    #[must_use]
    pub fn head_file(&self, file: FileId<Base>) -> Option<FileId<Head>> {
        let paired = match &self.files {
            Paired::Same => Some(file.index()),
            Paired::Merged { heads, .. } => heads.get(place(file.index())).copied(),
        };
        self.head.file_at(paired.filter(|at| *at != NONE)?)
    }

    /// Returns the base's file at the path of `file`, a file of the head;
    /// none where the base holds no file there, or the head holds no such
    /// file.
    #[must_use]
    pub fn base_file(&self, file: FileId<Head>) -> Option<FileId<Base>> {
        let paired = match &self.files {
            Paired::Same => Some(file.index()),
            Paired::Merged { bases, .. } => bases.get(place(file.index())).copied(),
        };
        self.base.file_at(paired.filter(|at| *at != NONE)?)
    }
}

/// Returns, for each text of the base's list bounded by `offsets` in
/// `text`, the place of the same text in the head's list, and for each of
/// the head's the place in the base's, each the number that stands for
/// none where the other list lacks it: one merge of the two lists, each in
/// the order of its texts' bytes. None where the two lists are the same
/// bytes, and each text stands at its own place in both.
pub(super) fn texts_paired(
    old: &Sections<'_>,
    new: &Sections<'_>,
    offsets: Section,
    text: Section,
) -> Option<(Vec<u32>, Vec<u32>)> {
    if old.bytes(offsets) == new.bytes(offsets) && old.bytes(text) == new.bytes(text) {
        return None;
    }
    let (olds, news) = (old.texts(offsets, text), new.texts(offsets, text));
    let mut heads = vec![NONE; olds.len()];
    let mut bases = vec![NONE; news.len()];
    let (mut at, mut to) = (0, 0);
    while let (Some(left), Some(right)) = (olds.bytes(at), news.bytes(to)) {
        match left.cmp(right) {
            Ordering::Less => at += 1,
            Ordering::Greater => to += 1,
            Ordering::Equal => {
                if let (Some(head), Some(base)) = (heads.get_mut(at), bases.get_mut(to)) {
                    *head = u32::try_from(to).unwrap_or(NONE);
                    *base = u32::try_from(at).unwrap_or(NONE);
                }
                (at, to) = (at + 1, to + 1);
            }
        }
    }
    Some((heads, bases))
}
