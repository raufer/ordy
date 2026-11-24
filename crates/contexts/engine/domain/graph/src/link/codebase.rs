// SPDX-License-Identifier: MIT OR Apache-2.0
//! A codebase as written: its files, each with its kind and its facts, and its roots in their order.

use facts::Facts;

use crate::kind::Kind;

/// The root that is the codebase's top: every file stands under it.
pub const TOP: &str = ".";

/// A file of a codebase as written: its path from the top, its kind, and
/// what the file says.
#[derive(Clone, Copy, Debug)]
pub struct Written<'given> {
    /// The file's path from the codebase's top, its parts joined by `/`.
    pub path: &'given str,
    /// The file's kind, as whoever lists the files read it from the path.
    pub kind: Kind,
    /// What the file says: its imports, and the names that it defines.
    pub facts: &'given Facts,
}

/// The lazy mode that a project declares for its runs: under what a hop
/// word is read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LazyMode {
    /// An import is lazy where its statement is written `lazy`, or names
    /// a module of its file's `__lazy_modules__`.
    #[default]
    Normal,
    /// Every import is lazy, save where Python keeps one eager.
    All,
}

/// A codebase as written: what a graph's content is read from.
///
/// The list of files is whole: a folder holds a file only where the list
/// gives one under it, so a file added later is another codebase.
#[derive(Clone, Debug, Default)]
pub struct Codebase<'given> {
    /// The files, in any order. A path given twice, of one kind and with
    /// the same facts, is one file; given twice with two kinds or with
    /// facts that differ, it is refused, as [`Twice`](crate::Twice).
    pub files: Vec<Written<'given>>,
    /// The roots, in the order in which Python searches them: each the
    /// path of a folder from the top, or [`TOP`] for the top itself.
    pub roots: Vec<&'given str>,
    /// The lazy mode that the project declares for its runs.
    pub lazy: LazyMode,
}
