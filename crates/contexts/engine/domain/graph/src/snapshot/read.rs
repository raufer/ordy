// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads the sections of a snapshot in place: its numbers through checked casts, with no copy, and its texts as the bytes between two offsets.
//!
//! Nothing here fails: a section or an item that the bytes do not hold
//! reads as none, which no snapshot that was opened or frozen gives.

use std::cmp::Ordering;
use std::ops::Range;

use zerocopy::FromBytes;
use zerocopy::byteorder::little_endian::U32;

use super::layout::{Layout, ONE_FILE, Section};

/// The bytes of one snapshot, and where each of its sections lies.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Sections<'bytes> {
    /// The whole snapshot.
    bytes: &'bytes [u8],
    /// Where each section lies.
    layout: Layout,
}

impl<'bytes> Sections<'bytes> {
    /// Returns the sections of `bytes` that lie as `layout` says.
    pub(crate) const fn new(bytes: &'bytes [u8], layout: &Layout) -> Self {
        Self {
            bytes,
            layout: *layout,
        }
    }

    /// Returns the whole snapshot.
    pub(crate) const fn whole(&self) -> &'bytes [u8] {
        self.bytes
    }

    /// Returns the bytes of `section`.
    pub(crate) fn bytes(&self, section: Section) -> &'bytes [u8] {
        let span = self.layout.span(section);
        self.bytes.get(span.start..span.end).unwrap_or_default()
    }

    /// Returns `section` as numbers of 4 bytes, read where they lie.
    pub(crate) fn numbers(&self, section: Section) -> &'bytes [U32] {
        <[U32]>::ref_from_bytes(self.bytes(section)).unwrap_or_default()
    }

    /// Returns the texts that the numbers of `offsets` bound in `text`.
    pub(crate) fn texts(&self, offsets: Section, text: Section) -> Texts<'bytes> {
        Texts {
            offsets: self.numbers(offsets),
            text: self.bytes(text),
        }
    }
}

/// Returns `number` as a place in a list; a place past every list where the
/// machine's places are narrower than the number.
pub(crate) fn place(number: u32) -> usize {
    usize::try_from(number).unwrap_or(usize::MAX)
}

/// What an edge row's edges go to, as its number of
/// [`Section::RowTargets`] says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Target {
    /// One file, by its place among the paths, which the edge row holds
    /// itself.
    File(usize),
    /// A target set of two files or more, by its place among the target
    /// sets.
    Set(usize),
}

/// Returns what the edge row whose number of [`Section::RowTargets`] is
/// `number` goes to.
pub(crate) fn target(number: u32) -> Target {
    if number & ONE_FILE == 0 {
        Target::Set(place(number))
    } else {
        Target::File(place(number & !ONE_FILE))
    }
}

/// Returns the places that the numbers `at` and `at + 1` of `offsets`
/// bound; none where `offsets` holds no such two numbers.
pub(crate) fn between(offsets: &[U32], at: usize) -> Option<Range<usize>> {
    let start = offsets.get(at)?.get();
    let end = offsets.get(at.checked_add(1)?)?.get();
    Some(place(start)..place(end))
}

/// A list of texts in order: offsets, and the bytes that they bound.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Texts<'bytes> {
    /// One number more than the texts: text `i` lies between its numbers
    /// `i` and `i + 1`.
    offsets: &'bytes [U32],
    /// The texts, one after the other.
    text: &'bytes [u8],
}

impl<'bytes> Texts<'bytes> {
    /// Returns how many texts the list holds.
    pub(crate) const fn len(self) -> usize {
        self.offsets.len().saturating_sub(1)
    }

    /// Returns the bytes of the text at `at`; none past the list's end.
    pub(crate) fn bytes(self, at: usize) -> Option<&'bytes [u8]> {
        self.text.get(between(self.offsets, at)?)
    }

    /// Returns the text at `at`; none past the list's end.
    pub(crate) fn text(self, at: usize) -> Option<&'bytes str> {
        std::str::from_utf8(self.bytes(at)?).ok()
    }

    /// Returns the first place of `text` in the list, which is in the
    /// order of its texts' bytes; none where the list holds no such text.
    pub(crate) fn find(self, text: &str) -> Option<usize> {
        let (mut low, mut high) = (0, self.len());
        while low < high {
            let middle = low + (high - low) / 2;
            match self.bytes(middle)?.cmp(text.as_bytes()) {
                Ordering::Less => low = middle + 1,
                Ordering::Greater | Ordering::Equal => high = middle,
            }
        }
        (self.bytes(low)? == text.as_bytes()).then_some(low)
    }
}

/// Returns the target set of `sections` whose files are `files`, by their
/// places, rising; none where the snapshot holds no such target set. The
/// target sets stand in the order of their files, so it is one search.
pub(crate) fn target_set(sections: &Sections<'_>, files: &[u32]) -> Option<u32> {
    let offsets = sections.numbers(Section::TargetOffsets);
    let set_files = sections.numbers(Section::TargetFiles);
    let files_of = |set: usize| {
        let range = between(offsets, set).unwrap_or_default();
        set_files.get(range).unwrap_or_default()
    };
    let (mut low, mut high) = (0, offsets.len().saturating_sub(1));
    while low < high {
        let middle = low + (high - low) / 2;
        match files_of(middle)
            .iter()
            .map(|file| file.get())
            .cmp(files.iter().copied())
        {
            Ordering::Less => low = middle + 1,
            Ordering::Greater => high = middle,
            Ordering::Equal => return u32::try_from(middle).ok(),
        }
    }
    None
}
