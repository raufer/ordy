// SPDX-License-Identifier: MIT OR Apache-2.0
//! The traits of a cache: [`Caches`], which gives the cache of a tree's
//! place, and [`Cache`], what an earlier run kept there.

use facts::{ContentId, Extractor};

use super::kept::{Kept, Stored};
use crate::tree::{Place, Stamp, TreePath};

/// Gives the cache of the tree at a place.
pub trait Caches {
    /// The cache of one place.
    type Cache: Cache;

    /// Returns the cache of the tree at `place` for the facts that
    /// `extractor` reads: what the last run of that place kept, or, where
    /// no run of it kept anything, the facts that the last run of another
    /// tree of its repository kept, with no stamp; and nothing where nothing
    /// that was kept can be read. The cache of one repository is never read
    /// for another's, nor what one extractor read for another. Returns none
    /// where these caches keep nothing: where they have no folder, or one
    /// that is not the user's own.
    fn at(&self, place: &Place, extractor: Extractor) -> Option<Self::Cache>;
}

/// Is what an earlier run kept of one tree, read from several threads at
/// once, and what this run keeps of it for the next.
///
/// What a run keeps is never read back by that run: it is the next run's.
/// What is kept is a cache: a run that reads nothing from it gives the same
/// answer, and so does one whose cache cannot be read or written.
pub trait Cache: Sync {
    /// Returns the facts, as the codec's bytes, that were kept for the file
    /// at `path` with the stamp `stamp`, whose header states the content id
    /// of the file's bytes: none where none were, or where the stamp was
    /// kept otherwise or for another path, or where it is not trusted: not
    /// settled, as [`Stamp::settled`] says, between the start of the run
    /// that kept it and the start of this one.
    fn by_stamp(&self, path: &TreePath, stamp: &Stamp) -> Option<&[u8]>;

    /// Returns the facts, as the codec's bytes, that were kept for a file
    /// whose bytes have the content id `content`, at any path.
    fn by_content(&self, content: &ContentId) -> Option<&[u8]>;

    /// Keeps, for the next run, the facts of the file at `path`, whose
    /// bytes have the content id `content`, with its stamp where the tree
    /// gave one: those given, or those that this cache gave for `content`.
    fn keep(&self, path: &TreePath, stamp: Option<Stamp>, content: ContentId, facts: Kept);

    /// Writes what this run kept, and nothing else, for the next run of
    /// the place: facts that no path of this run kept are dropped. Where
    /// that is what was read and every stamp kept is trusted, nothing is
    /// written; a stamp kept again that was not trusted is written anew,
    /// with this run's start, so that the next run trusts it.
    fn write(self) -> Stored
    where
        Self: Sized;
}
