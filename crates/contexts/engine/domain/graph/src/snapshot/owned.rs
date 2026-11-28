// SPDX-License-Identifier: MIT OR Apache-2.0
//! The bytes that a freeze gives, owned: a snapshot that needs no opening.

use std::fmt;

use super::layout::Layout;
use super::read::Sections;

/// A frozen graph as its bytes, owned: what a freeze gives.
///
/// The bytes are written once and never change: no method of the type
/// changes them, and none gives them out to be changed. They are read in
/// place as a graph, and kept as they are, in a file or anywhere else,
/// to be opened again.
#[derive(Clone, PartialEq, Eq)]
pub struct Snapshot {
    /// The snapshot's bytes.
    bytes: Vec<u8>,
    /// Where each section lies, as the writer laid it.
    layout: Layout,
}

impl Snapshot {
    /// Returns the snapshot of `bytes`, whose sections lie as `layout` says.
    pub(super) const fn new(bytes: Vec<u8>, layout: &Layout) -> Self {
        Self {
            bytes,
            layout: *layout,
        }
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
}

impl fmt::Debug for Snapshot {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Snapshot({} bytes)", self.bytes.len())
    }
}
