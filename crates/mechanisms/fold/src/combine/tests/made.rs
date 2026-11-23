// SPDX-License-Identifier: MIT OR Apache-2.0
//! The widths and the values that the tests of the combinations combine.

use std::collections::BTreeSet;
use std::num::NonZeroUsize;

use crate::value::{Value, Width};

/// Returns the width of `strings` known strings, one or more, of `length` characters each.
pub(super) const fn width(strings: usize, length: usize) -> Width {
    Width::new(
        NonZeroUsize::new(strings).expect("a width holds a string"),
        length,
    )
}

/// Returns the value of `texts` joined within `width`.
pub(super) fn joined(texts: &[&str], width: Width) -> Value {
    texts.iter().fold(Value::nothing(), |made, text| {
        made.join(&Value::literal(text, width), width)
    })
}

/// Returns the set that holds `texts`.
pub(super) fn set(texts: &[&str]) -> BTreeSet<String> {
    texts.iter().map(|&text| text.to_owned()).collect()
}
