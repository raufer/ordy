// SPDX-License-Identifier: MIT OR Apache-2.0
//! The folded strings as a test states them, and the values that a test
//! expects.

use facts::{Anchor, Facts, Place, Values, Within};

use crate::given::{around, read};

/// One folded string as a test states it: its anchor, its values, where it
/// is first written, and what it stands in, from the outside in.
pub(crate) type Stated = (Option<Anchor>, Values, Place, Vec<Within>);

/// Returns each folded string of `facts`, as a test states one.
pub(crate) fn stated(facts: &Facts) -> Vec<Stated> {
    facts
        .folded
        .iter()
        .map(|each| {
            (
                each.start,
                each.value.clone(),
                each.place,
                around(facts, each.within),
            )
        })
        .collect()
}

/// Returns each folded string of the file whose text is `source`, its
/// anchor and its values alone, in the order kept.
pub(crate) fn values(source: &str) -> Vec<(Option<Anchor>, Values)> {
    read(source)
        .folded
        .into_iter()
        .map(|each| (each.start, each.value))
        .collect()
}

/// Returns the known strings `strings`.
pub(crate) fn known(strings: &[&str]) -> Values {
    Values::Known(strings.iter().map(|text| (*text).to_owned()).collect())
}

/// Returns the open value that starts with `prefix` and ends with `suffix`.
pub(crate) fn open(prefix: &str, suffix: &str) -> Values {
    Values::Open {
        prefix: prefix.to_owned(),
        suffix: suffix.to_owned(),
    }
}
