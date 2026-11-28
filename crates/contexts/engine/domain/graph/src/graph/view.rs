// SPDX-License-Identifier: MIT OR Apache-2.0
//! The frozen graph of one role, and the two ways to it: from the bytes that a freeze gave, and from bytes kept elsewhere, which are opened.

use std::fmt;
use std::marker::PhantomData;

use crate::id::Role;
use crate::snapshot::{OpenError, Section, Sections, Snapshot, opened};

/// A frozen graph of the role `R`, read in place from the bytes of a
/// snapshot.
///
/// The graph borrows the bytes and holds nothing else, so it is copied
/// freely, and nothing changes it: it has no method that takes it
/// mutably, it gives out no part of the bytes mutably, and the borrow
/// keeps their owner from changing them while a graph reads them. Every
/// answer is in the order of the paths, of the labels or of the names, so
/// none depends on the order in which the content was given.
#[derive(Clone, Copy)]
pub struct Graph<'bytes, R: Role> {
    /// The snapshot's sections.
    pub(super) sections: Sections<'bytes>,
    /// The role whose ids the graph gives and takes.
    role: PhantomData<fn() -> R>,
}

impl<'bytes, R: Role> Graph<'bytes, R> {
    /// Returns the graph that `bytes` hold, read where they lie: from a
    /// file mapped into memory as from any other bytes.
    ///
    /// Everything that the graph's methods later rely on is held here:
    /// the seal, each section's place inside the bytes, each count, each
    /// order, and each index. So no method of an opened graph reads
    /// outside the bytes, whatever bytes were given.
    ///
    /// # Errors
    ///
    /// Returns [`OpenError::Unrecognised`] for bytes that do not open
    /// with the signature of a snapshot, [`OpenError::Unversioned`] for
    /// bytes that end before their version does,
    /// [`OpenError::UnknownMajor`] for a major that this crate does not
    /// read, [`OpenError::Corrupt`] for bytes that do not hold their
    /// seal, [`OpenError::Malformed`] for a section that holds what the
    /// layout does not admit, and [`OpenError::Trailing`] for bytes after
    /// the last section of a minor that writes none.
    pub fn open(bytes: &'bytes [u8]) -> Result<Self, OpenError> {
        let layout = opened(bytes)?;
        Ok(Self {
            sections: Sections::new(bytes, &layout),
            role: PhantomData,
        })
    }

    /// Returns the graph that `snapshot` holds, as a graph of the role `R`.
    #[must_use]
    pub fn of(snapshot: &'bytes Snapshot) -> Self {
        Self {
            sections: snapshot.sections(),
            role: PhantomData,
        }
    }

    /// Returns the bytes of the snapshot that the graph reads.
    #[must_use]
    pub const fn as_bytes(&self) -> &'bytes [u8] {
        self.sections.whole()
    }

    /// Returns how many edges the graph holds.
    #[must_use]
    pub fn edge_count(&self) -> usize {
        self.sections.numbers(Section::OutTargets).len()
    }
}

/// Two graphs of one role are equal when their snapshots are the same
/// bytes, which the same content always gives.
impl<R: Role> PartialEq for Graph<'_, R> {
    fn eq(&self, other: &Self) -> bool {
        self.as_bytes() == other.as_bytes()
    }
}

impl<R: Role> Eq for Graph<'_, R> {}

impl<R: Role> fmt::Debug for Graph<'_, R> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "Graph({} files, {} edges, {} bytes)",
            self.files().len(),
            self.edge_count(),
            self.as_bytes().len()
        )
    }
}
