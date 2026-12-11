// SPDX-License-Identifier: MIT OR Apache-2.0
//! What ignores a path of a tree: the repository's own rule, by its file and its line.

use std::num::NonZeroU32;

/// Says which of the repository's own ignore rules ignores a path: the
/// file that holds the rule, and the rule's line in it.
///
/// A rule ignores a path where it is the last rule, in the order in which
/// git reads them, that matches the path or a folder above it and does
/// not take it back; a path under an ignored folder is ignored by the
/// folder's rule, which no later rule takes back.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Ignoring {
    /// The file of rules: a folder's `.gitignore`, by its path in the
    /// tree; or, of a working tree, `info/exclude`, the repository's own
    /// file of rules outside its folders, or the path that the
    /// repository's own configuration states for its exclude file, as
    /// stated.
    pub file: String,
    /// The rule's line in that file, from 1.
    pub line: NonZeroU32,
}
