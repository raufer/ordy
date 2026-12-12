// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where a tree stands, and what the system says of a file of it without
//! reading it: by these an earlier run's cache of the tree is found and
//! trusted.

use std::fs::Metadata;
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
/// record and its mode. A file of a fixed revision is stamped instead by
/// the id under which the history holds its bytes, as [`Stamp::held`]
/// says.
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

impl Stamp {
    /// Returns the stamp of a file of a fixed revision, whose bytes the
    /// history holds under `id`: none for an id of no byte or of more
    /// than 24.
    ///
    /// Equal ids are equal bytes, and a fixed revision's files never
    /// change, so such a stamp says what a system's says, with no clock
    /// in it. Its times are the least that a stamp holds, so that it is
    /// settled for every run ([`Stamp::settled`]); its mode is naught,
    /// which no file that a system stamps has, so that it equals no
    /// system's stamp; and the id's bytes, after as many naughts as make
    /// 24, stand in its size, its device and its record, each eight
    /// bytes little-endian. Two ids of one history, which are of one
    /// length, give equal stamps exactly where they are equal.
    ///
    /// # Examples
    ///
    /// ```
    /// use ordy_ports::Stamp;
    ///
    /// let one = Stamp::held(&[7; 20]).ok_or("20 bytes are an id")?;
    /// assert_eq!(Stamp::held(&[7; 20]), Some(one));
    /// assert_ne!(Stamp::held(&[8; 20]), Some(one));
    /// assert!(one.settled(0, 0));
    /// assert_eq!((one.mode, one.modified), (0, i128::MIN));
    /// assert_eq!(Stamp::held(&[7; 25]), None);
    /// # Ok::<(), &str>(())
    /// ```
    #[must_use]
    pub fn held(id: &[u8]) -> Option<Self> {
        if id.is_empty() || id.len() > 24 {
            return None;
        }
        let mut padded = [0_u8; 24];
        let start = 24 - id.len();
        padded.get_mut(start..)?.copy_from_slice(id);
        let part = |at: usize| {
            padded
                .get(at..at + 8)
                .and_then(|bytes| bytes.try_into().ok())
                .map(u64::from_le_bytes)
        };
        Some(Self {
            size: part(0)?,
            modified: i128::MIN,
            changed: i128::MIN,
            device: part(8)?,
            record: part(16)?,
            mode: 0,
        })
    }
}

impl Stamp {
    /// How many bytes a stamp is written in: 60.
    pub const ENCODED: usize = 8 + 16 + 16 + 8 + 8 + 4;

    /// Returns the bytes that this stamp is written in, where a cache
    /// keeps it: its size, the times of its bytes' and its record's last
    /// change, its device, its record and its mode, in that order, each
    /// number little-endian, [`Stamp::ENCODED`] bytes in all.
    ///
    /// # Examples
    ///
    /// ```
    /// use ordy_ports::Stamp;
    ///
    /// let stamp = Stamp { size: 5, modified: -1, changed: 7, device: 2, record: 3, mode: 0o644 };
    /// let bytes = stamp.encode();
    /// assert_eq!(bytes[..8], 5_u64.to_le_bytes());
    /// assert_eq!(bytes[8..24], (-1_i128).to_le_bytes());
    /// assert_eq!(bytes[56..], 0o644_u32.to_le_bytes());
    /// assert_eq!(Stamp::decode(bytes), stamp);
    /// ```
    #[must_use]
    pub fn encode(&self) -> [u8; Self::ENCODED] {
        let mut bytes = [0; Self::ENCODED];
        let parts: [&[u8]; 6] = [
            &self.size.to_le_bytes(),
            &self.modified.to_le_bytes(),
            &self.changed.to_le_bytes(),
            &self.device.to_le_bytes(),
            &self.record.to_le_bytes(),
            &self.mode.to_le_bytes(),
        ];
        let mut at = 0;
        for part in parts {
            if let Some(place) = bytes.get_mut(at..at + part.len()) {
                place.copy_from_slice(part);
            }
            at += part.len();
        }
        bytes
    }

    /// Returns the stamp that `bytes` are written in, as [`Stamp::encode`]
    /// writes it.
    #[must_use]
    pub fn decode(bytes: [u8; Self::ENCODED]) -> Self {
        let mut at = 0;
        let mut next = |length: usize| {
            let part = bytes.get(at..at + length).unwrap_or_default();
            at += length;
            part
        };
        Self {
            size: u64::from_le_bytes(next(8).try_into().unwrap_or_default()),
            modified: i128::from_le_bytes(next(16).try_into().unwrap_or_default()),
            changed: i128::from_le_bytes(next(16).try_into().unwrap_or_default()),
            device: u64::from_le_bytes(next(8).try_into().unwrap_or_default()),
            record: u64::from_le_bytes(next(8).try_into().unwrap_or_default()),
            mode: u32::from_le_bytes(next(4).try_into().unwrap_or_default()),
        }
    }
}

impl Stamp {
    /// Returns the stamp of a file that `metadata` says: its size, the
    /// times of its last change of bytes and of record, and, on a system of
    /// Unix's kind, its device, record and mode; elsewhere, the time at
    /// which it was made stands for the second time, and the rest are
    /// naught.
    #[must_use]
    pub fn of(metadata: &Metadata) -> Self {
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            let at = |seconds: i64, nanoseconds: i64| {
                i128::from(seconds) * 1_000_000_000 + i128::from(nanoseconds)
            };
            Self {
                size: metadata.size(),
                modified: at(metadata.mtime(), metadata.mtime_nsec()),
                changed: at(metadata.ctime(), metadata.ctime_nsec()),
                device: metadata.dev(),
                record: metadata.ino(),
                mode: metadata.mode(),
            }
        }
        #[cfg(not(unix))]
        {
            let at = |time: std::io::Result<SystemTime>| time.map_or(0, nanoseconds);
            Self {
                size: metadata.len(),
                modified: at(metadata.modified()),
                changed: at(metadata.created()),
                device: 0,
                record: 0,
                mode: 0,
            }
        }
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
