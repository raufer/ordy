// SPDX-License-Identifier: MIT OR Apache-2.0
//! A snapshot's bytes, owned: those that a freeze gives, or bytes kept elsewhere once they are opened; and the edges by their target, derived from them on the first ask.

use std::fmt;
use std::sync::OnceLock;

use super::entering::Entering;
use super::error::OpenError;
use super::layout::Layout;
use super::open::opened;
use super::read::Sections;
use super::towards::Towards;

/// A frozen graph as its bytes, owned: what a freeze gives, or bytes kept
/// elsewhere, in a file or anywhere else, once they are opened.
///
/// The bytes are written once and never change: no method of the type
/// changes them, and none gives them out to be changed. They are read in
/// place as a graph. The edges by the file that they go to are no part of
/// the bytes: the snapshot derives them on the first ask that needs them,
/// once, and keeps them beside the bytes.
#[derive(Clone)]
pub struct Snapshot {
    /// The snapshot's bytes.
    bytes: Vec<u8>,
    /// Where each section lies, as the writer laid it.
    layout: Layout,
    /// The edges by the file that they go to, once derived.
    towards: OnceLock<Towards>,
    /// The edges into each external package, once derived.
    entering: OnceLock<Entering>,
}

impl Snapshot {
    /// Returns the snapshot of `bytes`, whose sections lie as `layout` says.
    pub(super) const fn new(bytes: Vec<u8>, layout: &Layout) -> Self {
        Self {
            bytes,
            layout: *layout,
            towards: OnceLock::new(),
            entering: OnceLock::new(),
        }
    }

    /// Returns the snapshot that `bytes` hold, kept elsewhere: in a file,
    /// read or mapped, or anywhere else.
    ///
    /// Everything that the graph's methods later rely on is held here:
    /// the seal, each section's place inside the bytes, each count, each
    /// order, and each index. So no method of the snapshot's graph reads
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
    pub fn open(bytes: Vec<u8>) -> Result<Self, OpenError> {
        let layout = opened(&bytes)?;
        Ok(Self::new(bytes, &layout))
    }

    /// Returns the snapshot's bytes: the same for the same content,
    /// whatever order it was given in, and on every platform.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Returns the snapshot's bytes, owned.
    #[must_use]
    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }

    /// Returns the snapshot's sections, to be read in place.
    pub(crate) fn sections(&self) -> Sections<'_> {
        Sections::new(&self.bytes, &self.layout)
    }

    /// Returns the edges by the file that they go to, derived on the first
    /// ask and kept.
    pub(crate) fn towards(&self) -> &Towards {
        self.towards.get_or_init(|| Towards::of(&self.sections()))
    }

    /// Returns the edges into each external package, derived on the first
    /// ask and kept.
    pub(crate) fn entering(&self) -> &Entering {
        self.entering.get_or_init(|| Entering::of(&self.sections()))
    }
}

/// Two snapshots are equal when they are the same bytes: what is derived
/// from them is the same for the same bytes.
impl PartialEq for Snapshot {
    fn eq(&self, other: &Self) -> bool {
        self.bytes == other.bytes
    }
}

impl Eq for Snapshot {}

impl fmt::Debug for Snapshot {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Snapshot({} bytes)", self.bytes.len())
    }
}
