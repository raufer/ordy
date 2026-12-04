// SPDX-License-Identifier: MIT OR Apache-2.0
//! The fuel of one file: how many characters its folding may make.
//!
//! Each operation of `ordy-fold` makes at most a width's strings and
//! characters, but a file may hold many such operations in a row: the
//! fuel bounds them all, 64 characters for each byte of the file and
//! 4,096 besides. Each operation burns, before it runs, the most that it
//! may make: a literal its characters; a join the characters of the two
//! values; a concatenation the same, and for each pair that it may write,
//! at most one more than the width's strings, the longest of each side.
//! Once the fuel cannot pay for an operation, that operation and every one
//! after it in the file gives any string, which every string that its
//! expression can be is: nothing is left out of the facts, so the fuel is
//! no cap.
//!
//! No value is copied but by an operation that burns for it: a name's
//! value, folded once, is shared by each expression that reads it, and the
//! copy that the facts keep of a value burns its characters again. So what
//! a file's folding holds at once, the values of its names and those kept,
//! is at most what its fuel paid for: 64 characters for each byte, and
//! 4,096 besides.

use fold::{Shape, Value, Width};

/// The width that a file's strings are folded within: `ordy-fold`'s own.
pub(super) const WIDTH: Width = Width::DEFAULT;

/// How many characters each byte of a file lets its folding make.
pub(super) const PER_BYTE: u64 = 64;

/// How many characters the folding of any file may make, besides.
pub(super) const BESIDES: u64 = 4_096;

/// The characters that the folding of a file may still make.
pub(super) struct Fuel {
    /// How many are left.
    left: u64,
    /// Whether an operation found too few left: every value is then any
    /// string.
    out: bool,
}

impl Fuel {
    /// Returns the fuel of a file of `bytes` bytes: [`PER_BYTE`] characters
    /// for each, and [`BESIDES`].
    pub(super) fn of(bytes: usize) -> Self {
        let bytes = u64::try_from(bytes).unwrap_or(u64::MAX);
        Self {
            left: bytes.saturating_mul(PER_BYTE).saturating_add(BESIDES),
            out: false,
        }
    }

    /// Returns how many characters are left.
    #[cfg(test)]
    pub(super) const fn left(&self) -> u64 {
        self.left
    }

    /// Returns whether the fuel ran out.
    pub(super) const fn out(&self) -> bool {
        self.out
    }

    /// Burns `characters`, and returns whether there were so many left;
    /// where there were not, the fuel is out from then on.
    pub(super) fn burns(&mut self, characters: u64) -> bool {
        if self.out || characters > self.left {
            self.out = true;
            return false;
        }
        self.left -= characters;
        true
    }

    /// Returns the value of `text`, burning its characters.
    pub(super) fn literal(&mut self, text: &str) -> Value {
        if self.burns(count(text)) {
            Value::literal(text, WIDTH)
        } else {
            Value::anything()
        }
    }

    /// Returns `left` followed by `right`, burning what the concatenation
    /// may make.
    pub(super) fn concat(&mut self, left: &Value, right: &Value) -> Value {
        let (lefts, longest_left, weight_left) = measure(left);
        let (rights, longest_right, weight_right) = measure(right);
        let pairs = lefts.saturating_mul(rights).min(
            u64::try_from(WIDTH.strings())
                .unwrap_or(u64::MAX)
                .saturating_add(1),
        );
        let made = pairs
            .saturating_mul(longest_left.saturating_add(longest_right))
            .saturating_add(weight_left)
            .saturating_add(weight_right);
        if self.burns(made) {
            left.concat(right, WIDTH)
        } else {
            Value::anything()
        }
    }

    /// Returns the join of `one` and `other`, burning their characters.
    pub(super) fn join(&mut self, one: &Value, other: &Value) -> Value {
        let made = measure(one).2.saturating_add(measure(other).2);
        if self.burns(made) {
            one.join(other, WIDTH)
        } else {
            Value::anything()
        }
    }
}

/// Returns how many characters `value` holds: of each known string, or of
/// its prefix and suffix.
pub(super) fn characters(value: &Value) -> u64 {
    measure(value).2
}

/// Returns how many strings `value` holds, one where it is open, the
/// characters of the longest, and the characters of all.
fn measure(value: &Value) -> (u64, u64, u64) {
    match value.shape() {
        Shape::Nothing => (0, 0, 0),
        Shape::Exact(text) => {
            let characters = count(text);
            (1, characters, characters)
        }
        Shape::Several(strings) => strings
            .iter()
            .fold((0, 0, 0), |(many, longest, all), text| {
                let characters = count(text);
                (
                    many + 1,
                    longest.max(characters),
                    all.saturating_add(characters),
                )
            }),
        Shape::Open { prefix, suffix } => {
            let characters = count(prefix).saturating_add(count(suffix));
            (1, characters, characters)
        }
        Shape::Anything => (1, 0, 0),
    }
}

/// Returns how many characters `text` holds.
fn count(text: &str) -> u64 {
    u64::try_from(text.chars().count()).unwrap_or(u64::MAX)
}
