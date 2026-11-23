// SPDX-License-Identifier: MIT OR Apache-2.0
//! The values that the cut's tests cut: one known string, and an open value of two ends.

use std::num::NonZeroUsize;

use crate::value::{Value, Width};

/// The width of these tests, 8 strings of 40 characters: wide enough that no value here passes it.
pub(super) const WIDTH: Width =
    Width::new(NonZeroUsize::new(8).expect("a width holds a string"), 40);

/// Returns the value of exactly `text`.
pub(super) fn exact(text: &str) -> Value {
    Value::literal(text, WIDTH)
}

/// Returns the open value of every string that starts with `prefix` and ends with `suffix`.
pub(super) fn open(prefix: &str, suffix: &str) -> Value {
    exact(prefix)
        .concat(&Value::anything(), WIDTH)
        .concat(&exact(suffix), WIDTH)
}
