// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where a tree stands, and what the system says of a file of it without
//! reading it: by these an earlier run's cache of the tree is found and
//! trusted.

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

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
/// within one tick of the clock of the system that keeps it, which may be
/// as coarse as two seconds. A cache guards that by trusting a stamp only
/// where its file was changed [`SETTLED`] or more before the start of the
/// run that kept it, and not after the start of the run that asks, as
/// [`Stamp::settled`] says; a stamp that differs says nothing of the
/// bytes.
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

/// How long before the start of the run that kept a stamp its file must
/// have been changed for the stamp to be trusted, in nanoseconds: two
/// seconds, the coarsest tick of the clocks that stamps are read from, so
/// that a file written again within one tick of a run, whose stamp then
/// stays the same, is read anew.
pub const SETTLED: i128 = 2_000_000_000;

impl Stamp {
    /// Returns whether this stamp, kept by a run that began at `kept`, is
    /// trusted by a run that began at `asked`, each in nanoseconds since
    /// the Unix epoch: where the file's bytes and its record were last
    /// changed [`SETTLED`] or more before `kept`, and neither after
    /// `asked`, so that a stamp of the future is never trusted.
    ///
    /// # Examples
    ///
    /// ```
    /// use ordy_ports::{SETTLED, Stamp};
    ///
    /// let at = |time: i128| Stamp { size: 1, modified: time, changed: time, device: 1, record: 1, mode: 0 };
    /// let kept = 10 * SETTLED;
    /// assert!(at(kept - SETTLED).settled(kept, kept));
    /// assert!(!at(kept - SETTLED + 1).settled(kept, kept));
    /// assert!(!at(kept - SETTLED).settled(kept, kept - 2 * SETTLED));
    /// ```
    #[must_use]
    pub const fn settled(&self, kept: i128, asked: i128) -> bool {
        let before = kept.saturating_sub(SETTLED);
        self.modified <= before
            && self.changed <= before
            && self.modified <= asked
            && self.changed <= asked
    }
}

/// Returns `time` in nanoseconds since the Unix epoch, as a stamp holds
/// its times: naught for a time before it.
#[must_use]
pub fn nanoseconds(time: SystemTime) -> i128 {
    time.duration_since(UNIX_EPOCH).map_or(0, |since| {
        i128::try_from(since.as_nanos()).unwrap_or(i128::MAX)
    })
}
