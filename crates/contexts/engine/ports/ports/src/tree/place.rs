// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where a tree stands, and what the system says of a file of it without
//! reading it: by these an earlier run's cache of the tree is found and
//! trusted.

use std::path::PathBuf;

/// Holds where a tree stands: its repository, and the tree itself.
///
/// A repository is named by the folder that every tree of it shares, its
/// own folder that git keeps for all its worktrees, or the tree's top
/// where no repository holds it; a tree by its top. Two trees of one
/// repository, a repository's worktrees, share the first and differ in the
/// second, so that a tree that no run has read may start from what was
/// kept of another tree of its repository.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Place {
    /// The folder that names the tree's repository.
    pub repository: PathBuf,
    /// The tree's top.
    pub tree: PathBuf,
}

/// Holds what the system says of a file without reading it: its size, the
/// times at which its bytes and its record were last changed, in
/// nanoseconds since the Unix epoch, and the numbers of its device, its
/// record and its mode.
///
/// A stamp is its tree's own, as a token is, and decides less: two equal
/// stamps of one path say that the file was not written in between, save
/// within one tick of the clock of the system that keeps it, which a
/// cache guards by trusting no stamp whose file was changed as late as
/// the cache was written; a stamp that differs says nothing of the bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Stamp {
    /// The file's size in bytes.
    pub size: u64,
    /// When its bytes were last changed.
    pub modified: i128,
    /// When its record was last changed.
    pub changed: i128,
    /// The number of the device that holds it.
    pub device: u64,
    /// The number of its record on that device.
    pub record: u64,
    /// Its mode.
    pub mode: u32,
}
