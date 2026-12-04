// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a tree's graph is kept under, beside the tree's place.

use facts::{ContentId, Extractor};

/// Names what a tree's graph is kept under, beside the tree's place: the
/// extractor whose facts were linked, and the digest of every other input
/// of linking that is not the tree itself, its context.
///
/// A graph kept under one key is never given for another. What the tree
/// holds, and so whether the graph kept is still the tree's, is the run's
/// to keep beside the graph and to judge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct GraphKey {
    /// The extractor whose facts were linked.
    pub extractor: Extractor,
    /// The digest of every other input of linking that is not the tree.
    pub context: ContentId,
}
