// SPDX-License-Identifier: MIT OR Apache-2.0
//! The one list that opening allocates: one bit for each target set or each file, which `rows.rs` marks and clears.
//!
//! Every other file that opening runs, `open.rs`, `check.rs`, `rows.rs`,
//! `names.rs` and `read.rs`, names no type that owns memory, which
//! `tests/counts.rs` holds by reading them.

#[cfg(test)]
thread_local! {
    /// How many bytes of bits were allocated on this thread.
    static ALLOCATED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Returns how many bytes of bits were allocated on this thread, and starts
/// the count again.
#[cfg(test)]
pub(super) fn allocated() -> usize {
    ALLOCATED.with(std::cell::Cell::take)
}

/// One bit for each of some items.
pub(super) struct Bits(Vec<u64>);

impl Bits {
    /// Returns bits for `count` items, none set.
    pub(super) fn of(count: usize) -> Self {
        let words = count.div_ceil(64);
        #[cfg(test)]
        ALLOCATED.with(|bytes| bytes.set(bytes.get() + words * 8));
        Self(vec![0; words])
    }

    /// Sets the bit of `item`; returns whether it was set already, or is
    /// past the bits.
    pub(super) fn set(&mut self, item: usize) -> bool {
        let Some(word) = self.0.get_mut(item / 64) else {
            return true;
        };
        let bit = 1 << (item % 64);
        let was = *word & bit != 0;
        *word |= bit;
        was
    }

    /// Clears the bit of `item`.
    pub(super) fn unset(&mut self, item: usize) {
        if let Some(word) = self.0.get_mut(item / 64) {
            *word &= !(1 << (item % 64));
        }
    }

    /// Clears every bit.
    pub(super) fn clear(&mut self) {
        self.0.fill(0);
    }

    /// Returns whether the bit of `item` is set.
    pub(super) fn holds(&self, item: usize) -> bool {
        self.0
            .get(item / 64)
            .is_some_and(|word| word & (1 << (item % 64)) != 0)
    }
}
