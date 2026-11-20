// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tree's own map read as it stands, and read again with each fault
//! planted in it: of one key or one section, and of the map read whole.

mod keys;
mod tree;
mod whole;

use crate::map::read::read;

/// The tree's own map.
pub(super) const MAP: &str = include_str!("../../../../../../crates/map.toml");

/// The `[map]` findings of the tree's map with `old` replaced by `new`, as
/// `line: message`.
pub(super) fn faults(old: &str, new: &str) -> Vec<String> {
    assert!(MAP.contains(old), "{old}");
    read(&MAP.replacen(old, new, 1)).map_or_else(
        |found| {
            found
                .into_iter()
                .map(|finding| format!("{}: {}", finding.line, finding.message))
                .collect()
        },
        |_| Vec::new(),
    )
}
