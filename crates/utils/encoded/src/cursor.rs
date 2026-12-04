// SPDX-License-Identifier: MIT OR Apache-2.0
//! The cursor: what a writer wrote, read back from the front.

/// Reads numbers and runs of bytes, one after another, from the front of
/// bytes: a read that would pass their end gives none and moves nothing.
#[derive(Clone, Debug)]
pub struct Cursor<'b> {
    /// What is read.
    bytes: &'b [u8],
    /// Where the next read starts.
    at: usize,
}

impl<'b> Cursor<'b> {
    /// Returns a cursor at the start of `bytes`.
    #[must_use]
    pub const fn new(bytes: &'b [u8]) -> Self {
        Self { bytes, at: 0 }
    }

    /// Returns where the next read starts, from the start of the bytes.
    #[must_use]
    pub const fn position(&self) -> usize {
        self.at
    }

    /// Returns how many bytes are left to read.
    #[must_use]
    pub const fn left(&self) -> usize {
        self.bytes.len().saturating_sub(self.at)
    }

    /// Returns whether every byte was read.
    #[must_use]
    pub const fn ended(&self) -> bool {
        self.left() == 0
    }

    /// Returns the next `length` bytes; none past the end.
    pub fn take(&mut self, length: usize) -> Option<&'b [u8]> {
        let end = self.at.checked_add(length)?;
        let taken = self.bytes.get(self.at..end)?;
        self.at = end;
        Some(taken)
    }

    /// Passes over the next `length` bytes; none past the end.
    pub fn skip(&mut self, length: usize) -> Option<()> {
        self.take(length).map(|_| ())
    }

    /// Returns the next `N` bytes.
    pub fn array<const N: usize>(&mut self) -> Option<[u8; N]> {
        self.take(N)?.try_into().ok()
    }

    /// Returns the next byte.
    pub fn byte(&mut self) -> Option<u8> {
        self.take(1)?.first().copied()
    }

    /// Returns the next number, four bytes.
    pub fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.array()?))
    }

    /// Returns the next number, eight bytes.
    pub fn u64(&mut self) -> Option<u64> {
        Some(u64::from_le_bytes(self.array()?))
    }

    /// Returns the next number, sixteen bytes.
    pub fn i128(&mut self) -> Option<i128> {
        Some(i128::from_le_bytes(self.array()?))
    }

    /// Returns how many things follow, eight bytes: none where more would
    /// follow than bytes are left, since each thing takes one byte at
    /// least.
    pub fn count(&mut self) -> Option<usize> {
        let at = self.at;
        let count = usize::try_from(self.u64()?).ok();
        let held = count.filter(|count| *count <= self.left());
        if held.is_none() {
            self.at = at;
        }
        held
    }

    /// Returns the next run of bytes, after its length: a count that is
    /// read is never more than the bytes left, so the run is there whole.
    pub fn run(&mut self) -> Option<&'b [u8]> {
        let length = self.count()?;
        self.take(length)
    }

    /// Returns the next run of bytes as a text: none where it is no UTF-8.
    pub fn text(&mut self) -> Option<String> {
        let at = self.at;
        let text = self
            .run()
            .and_then(|run| String::from_utf8(run.to_vec()).ok());
        if text.is_none() {
            self.at = at;
        }
        text
    }

    /// Returns whether a thing follows, as the next byte says: `1` for
    /// one, `0` for none; none for any other byte.
    pub fn flag(&mut self) -> Option<bool> {
        let at = self.at;
        let flag = match self.byte() {
            Some(0) => Some(false),
            Some(1) => Some(true),
            _ => None,
        };
        if flag.is_none() {
            self.at = at;
        }
        flag
    }
}
