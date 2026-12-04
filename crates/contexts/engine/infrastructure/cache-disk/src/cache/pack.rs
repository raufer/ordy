// SPDX-License-Identifier: MIT OR Apache-2.0
//! A pack: what one run kept of a tree, in one file. The facts by the
//! content id of a file's bytes, and each path with that content id and
//! its stamp, sealed whole.
//!
//! A pack is its major, four bytes; its seal, the first eight bytes of the
//! SHA-256 of every other byte; and its body: the time at which the run
//! that wrote it began, in nanoseconds since the Unix epoch; the table of
//! the facts, each a content id and a length, in the order of the ids;
//! the table of the paths, each its length and bytes, a content id and a
//! stamp where it has one, in the order of the paths; and the facts' bytes,
//! one after another in the order of their table, to the pack's end. Every
//! number is little-endian. Bytes of another major, that do not hold their
//! seal, or whose tables are out of order or do not end where the bytes
//! do, are no pack.

use std::collections::BTreeMap;
use std::ops::Range;

use encoded::{Cursor, Writer};
use ports::Stamp;
use sha2::{Digest, Sha256};

/// The major of the packs that this build writes and reads.
const MAJOR: u32 = 1;

/// How many bytes of the SHA-256 seal a pack.
const SEAL: usize = 8;

/// Where the body starts: after the major and the seal.
const BODY: usize = 4 + SEAL;

/// The most bytes that a pack holds, a gibibyte: a run writes no larger
/// pack, and reads none, so that what stands in a pack's place is never
/// read without bound.
pub(super) const LARGEST: u64 = 1 << 30;

/// A content id: the 32 bytes of the SHA-256 of a file's bytes.
pub(super) type Content = [u8; 32];

/// Holds a pack as read: its bytes, and where each of its parts stands in
/// them.
#[derive(Debug, Default)]
pub(super) struct Pack {
    /// The pack's bytes.
    bytes: Vec<u8>,
    /// When the run that wrote it began, in nanoseconds since the Unix
    /// epoch: a stamp of a file changed as late as this is not trusted.
    pub(super) begun: i128,
    /// Each content id kept, with where its facts stand, in the order of
    /// the ids.
    facts: Vec<(Content, Range<usize>)>,
    /// Each path kept, by where its bytes stand, with its content id and
    /// its stamp, in the order of the paths.
    paths: Vec<(Range<usize>, Content, Option<Stamp>)>,
}

impl Pack {
    /// Returns the pack that `bytes` hold, or none where they hold none.
    pub(super) fn read(bytes: Vec<u8>) -> Option<Self> {
        let major = u32::from_le_bytes(bytes.get(..4)?.try_into().ok()?);
        let (Some(seal), Some(body)) = (bytes.get(4..BODY), bytes.get(BODY..)) else {
            return None;
        };
        if major != MAJOR || seal != sealed(&MAJOR.to_le_bytes(), body) {
            return None;
        }
        let mut at = Cursor::new(&bytes);
        at.skip(BODY)?;
        let begun = at.i128()?;
        let mut facts = Vec::new();
        for _ in 0..count(&mut at)? {
            facts.push((at.array()?, count(&mut at)?));
        }
        let mut paths = Vec::new();
        for _ in 0..count(&mut at)? {
            let length = count(&mut at)?;
            let path = at.position()..at.position().checked_add(length)?;
            at.skip(length)?;
            let content = at.array()?;
            let stamp = if at.flag()? {
                Some(Stamp::decode(at.array()?))
            } else {
                None
            };
            paths.push((path, content, stamp));
        }
        let mut start = at.position();
        let facts = facts
            .into_iter()
            .map(|(content, length)| {
                let range = start..start.checked_add(length)?;
                start = range.end;
                Some((content, range))
            })
            .collect::<Option<Vec<_>>>()?;
        let ordered = facts
            .windows(2)
            .all(|pair| matches!(pair, [one, two] if one.0 < two.0));
        let paths_ordered = paths.windows(2).all(|pair| {
            matches!(pair, [one, two] if bytes.get(one.0.clone()) < bytes.get(two.0.clone()))
        });
        (ordered && paths_ordered && start == bytes.len()).then_some(Self {
            bytes,
            begun,
            facts,
            paths,
        })
    }

    /// Returns the facts kept for `content`.
    pub(super) fn facts(&self, content: &Content) -> Option<&[u8]> {
        let found = self
            .facts
            .binary_search_by(|(kept, _)| kept.cmp(content))
            .ok()?;
        self.bytes.get(self.facts.get(found)?.1.clone())
    }

    /// Returns the content id and the stamp kept for `path`.
    pub(super) fn path(&self, path: &[u8]) -> Option<(Content, Option<Stamp>)> {
        let found = self
            .paths
            .binary_search_by(|(kept, _, _)| {
                self.bytes.get(kept.clone()).unwrap_or_default().cmp(path)
            })
            .ok()?;
        self.paths
            .get(found)
            .map(|(_, content, stamp)| (*content, *stamp))
    }

    /// Returns how many content ids and paths it keeps.
    pub(super) fn sizes(&self) -> (usize, usize) {
        (self.facts.len(), self.paths.len())
    }

    /// Returns the same pack with no path: what a tree that no run wrote
    /// starts from, by content id alone.
    pub(super) fn without_paths(mut self) -> Self {
        self.paths.clear();
        self
    }
}

/// Returns the bytes of the pack of `facts` and `paths`, written by a run
/// that began at `begun`: none where it would hold more than a pack can
/// count, or more than [`LARGEST`] bytes.
pub(super) fn written(
    begun: i128,
    facts: &BTreeMap<Content, &[u8]>,
    paths: &BTreeMap<Vec<u8>, (Content, Option<Stamp>)>,
) -> Option<Vec<u8>> {
    let size: usize = facts.values().map(|kept| kept.len()).sum();
    // The pack is made in one buffer, its seal written in place last, so that no second copy of the facts is made.
    let tables = paths.len().saturating_add(facts.len()).saturating_mul(128);
    let mut writer = Writer::with_capacity(size.saturating_add(tables));
    writer.u32(MAJOR);
    writer.extend(&[0; SEAL]);
    writer.i128(begun);
    let count = |count: usize| u32::try_from(count).ok();
    writer.u32(count(facts.len())?);
    for (content, kept) in facts {
        writer.extend(content);
        writer.u32(count(kept.len())?);
    }
    writer.u32(count(paths.len())?);
    for (path, (content, stamp)) in paths {
        writer.u32(count(path.len())?);
        writer.extend(path);
        writer.extend(content);
        if let Some(stamp) = writer.flag(stamp.as_ref()) {
            writer.extend(&stamp.encode());
        }
    }
    for kept in facts.values() {
        writer.extend(kept);
    }
    let mut bytes = writer.into_bytes();
    if u64::try_from(bytes.len()).ok()? > LARGEST {
        return None;
    }
    let seal = sealed(&MAJOR.to_le_bytes(), bytes.get(BODY..)?);
    bytes.get_mut(4..BODY)?.copy_from_slice(&seal);
    Some(bytes)
}

/// Returns the seal of a pack of `major` and `body`.
pub(super) fn sealed(major: &[u8], body: &[u8]) -> [u8; SEAL] {
    let digest = Sha256::new()
        .chain_update(major)
        .chain_update(body)
        .finalize();
    let mut seal = [0; SEAL];
    seal.iter_mut()
        .zip(digest)
        .for_each(|(kept, byte)| *kept = byte);
    seal
}

/// Returns the next count that `at` reads: four bytes, as a pack counts.
fn count(at: &mut Cursor<'_>) -> Option<usize> {
    usize::try_from(at.u32()?).ok()
}
