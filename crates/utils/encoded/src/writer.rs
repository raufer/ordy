// SPDX-License-Identifier: MIT OR Apache-2.0
//! The writer: numbers and runs of bytes, one after another.

/// Writes numbers and runs of bytes, one after another: each number
/// little-endian, each run after its length.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Writer {
    /// What is written so far.
    bytes: Vec<u8>,
}

impl Writer {
    /// Returns a writer with room for `capacity` bytes before it grows.
    #[must_use]
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            bytes: Vec::with_capacity(capacity),
        }
    }

    /// Makes room for `more` bytes beyond those written.
    pub fn reserve(&mut self, more: usize) {
        self.bytes.reserve(more);
    }

    /// Writes `byte`.
    pub fn byte(&mut self, byte: u8) {
        self.bytes.push(byte);
    }

    /// Writes `bytes` as they are, with no length before them.
    pub fn extend(&mut self, bytes: &[u8]) {
        self.bytes.extend_from_slice(bytes);
    }

    /// Writes `number`, four bytes.
    pub fn u32(&mut self, number: u32) {
        self.extend(&number.to_le_bytes());
    }

    /// Writes `number`, eight bytes.
    pub fn u64(&mut self, number: u64) {
        self.extend(&number.to_le_bytes());
    }

    /// Writes `number`, sixteen bytes.
    pub fn i128(&mut self, number: i128) {
        self.extend(&number.to_le_bytes());
    }

    /// Writes how many things follow, eight bytes.
    pub fn count(&mut self, count: usize) {
        self.u64(u64::try_from(count).unwrap_or(u64::MAX));
    }

    /// Writes `bytes` after their length.
    pub fn run(&mut self, bytes: &[u8]) {
        self.count(bytes.len());
        self.extend(bytes);
    }

    /// Writes whether `thing` follows: `1` for one, `0` for none; and
    /// returns it, for the caller to write after the flag.
    pub fn flag<T>(&mut self, thing: Option<T>) -> Option<T> {
        self.byte(u8::from(thing.is_some()));
        thing
    }

    /// Returns what is written so far.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Returns what was written.
    #[must_use]
    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }
}
