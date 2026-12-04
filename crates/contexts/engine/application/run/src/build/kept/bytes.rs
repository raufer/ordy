// SPDX-License-Identifier: MIT OR Apache-2.0
//! The numbers and texts of what a run keeps of its graph, written and read: each number little-endian, each run of bytes after its length.

use ports::Stamp;

/// Writes numbers and runs of bytes, one after another.
#[derive(Debug, Default)]
pub(super) struct Writer {
    /// What is written so far.
    pub(super) bytes: Vec<u8>,
}

impl Writer {
    /// Writes `number`.
    pub(super) fn u32(&mut self, number: u32) {
        self.bytes.extend(number.to_le_bytes());
    }

    /// Writes `number`.
    pub(super) fn u64(&mut self, number: u64) {
        self.bytes.extend(number.to_le_bytes());
    }

    /// Writes `number`.
    pub(super) fn i128(&mut self, number: i128) {
        self.bytes.extend(number.to_le_bytes());
    }

    /// Writes how many things follow.
    pub(super) fn count(&mut self, count: usize) {
        self.u64(u64::try_from(count).unwrap_or(u64::MAX));
    }

    /// Writes `bytes` after their length.
    pub(super) fn run(&mut self, bytes: &[u8]) {
        self.count(bytes.len());
        self.bytes.extend(bytes);
    }

    /// Writes `stamp`, or that there is none.
    pub(super) fn stamp(&mut self, stamp: Option<&Stamp>) {
        let Some(stamp) = stamp else {
            self.bytes.push(0);
            return;
        };
        self.bytes.push(1);
        self.u64(stamp.size);
        self.i128(stamp.modified);
        self.i128(stamp.changed);
        self.u64(stamp.device);
        self.u64(stamp.record);
        self.u32(stamp.mode);
    }
}

/// Reads numbers and runs of bytes, one after another, from `bytes`.
#[derive(Debug)]
pub(super) struct Cursor<'b> {
    /// What is read.
    bytes: &'b [u8],
    /// Where the next read starts.
    pub(super) at: usize,
}

impl<'b> Cursor<'b> {
    /// Returns a cursor at the start of `bytes`.
    pub(super) const fn new(bytes: &'b [u8]) -> Self {
        Self { bytes, at: 0 }
    }

    /// Returns the next `length` bytes; none past the end.
    pub(super) fn take(&mut self, length: usize) -> Option<&'b [u8]> {
        let end = self.at.checked_add(length)?;
        let taken = self.bytes.get(self.at..end)?;
        self.at = end;
        Some(taken)
    }

    /// Returns the next `N` bytes.
    pub(super) fn array<const N: usize>(&mut self) -> Option<[u8; N]> {
        self.take(N)?.try_into().ok()
    }

    /// Returns the next number.
    pub(super) fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.array()?))
    }

    /// Returns the next number.
    pub(super) fn u64(&mut self) -> Option<u64> {
        Some(u64::from_le_bytes(self.array()?))
    }

    /// Returns the next number.
    pub(super) fn i128(&mut self) -> Option<i128> {
        Some(i128::from_le_bytes(self.array()?))
    }

    /// Returns how many things follow, where no more could follow than
    /// bytes are left.
    pub(super) fn count(&mut self) -> Option<usize> {
        let count = usize::try_from(self.u64()?).ok()?;
        (count <= self.bytes.len().saturating_sub(self.at)).then_some(count)
    }

    /// Returns the next run of bytes.
    pub(super) fn run(&mut self) -> Option<&'b [u8]> {
        let length = self.count()?;
        self.take(length)
    }

    /// Returns the next run of bytes as a text.
    pub(super) fn text(&mut self) -> Option<String> {
        String::from_utf8(self.run()?.to_vec()).ok()
    }

    /// Returns whether a thing follows, as the next byte says: 1 for one, 0 for none; none for any other byte.
    pub(super) fn flag(&mut self) -> Option<bool> {
        match self.take(1)? {
            [0] => Some(false),
            [1] => Some(true),
            _ => None,
        }
    }

    /// Returns the stamp that the next bytes hold.
    pub(super) fn stamp(&mut self) -> Option<Stamp> {
        Some(Stamp {
            size: self.u64()?,
            modified: self.i128()?,
            changed: self.i128()?,
            device: self.u64()?,
            record: self.u64()?,
            mode: self.u32()?,
        })
    }

    /// Returns whether every byte was read.
    pub(super) const fn ended(&self) -> bool {
        self.at == self.bytes.len()
    }
}
