// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tree's own map read as it stands, and read again with each fault
//! planted in it: of one key or one section, and of the map read whole.

mod keys;
mod tree;
mod whole;

use crate::map::read::read;

/// The tree's own map.
pub(super) const MAP: &str = include_str!("../../../../../../crates/map.toml");

/// Holds that the tree's map holds `old`, and returns the `[map]` findings
/// of the map with `old` replaced by `new`, as `line: message`.
pub(super) fn assert_planted_faults(old: &str, new: &str) -> Vec<String> {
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

/// Returns the line of the tree's map on which `text` ends, where it first
/// stands, counted from 1: a test names a line by what stands there, so that
/// a section added to the map moves no expected line.
pub(super) fn line_of(text: &str) -> usize {
    let end = MAP.find(text).map_or(0, |at| at + text.len());
    MAP.bytes().take(end).filter(|byte| *byte == b'\n').count() + 1
}

/// A map of its own for the tests of one section: three rows, of which one holds the contexts, one is one crate and one holds crates; one context and one layer; a crate of the row that holds crates, on line 28; and a tool, on line 31. Each section states `says`: the row `utils` on line 16, the context on line 21, the layer on line 25, the crate on line 29 and the tool on line 32.
pub(super) const SMALL: &str = "rows = [\"contexts\", \"formats\", \"utils\"]\ncontexts = [\"engine\"]\nlayers = [\"domain\"]\n\n[row.contexts]\nsays = \"The contexts.\"\nholds = \"contexts\"\nmay_depend_on = [\"formats\", \"utils\"]\n\n[row.formats]\nsays = \"The published language.\"\nholds = \"itself\"\nmay_depend_on = []\n\n[row.utils]\nsays = \"Plumbing.\"\nholds = \"crates\"\nmay_depend_on = []\n\n[context.engine]\nsays = \"The engine.\"\nmay_depend_on = []\n\n[layer.domain]\nsays = \"The pure core.\"\nmay_depend_on = []\n\n[crate.\"utils.text\"]\nsays = \"What a text holds.\"\n\n[tool.replay]\nsays = \"The comparers.\"\nmay_depend_on = []\n";

/// Holds that [`SMALL`] holds `old`, and returns the `[map]` findings of it with `old` replaced by `new`, each whole, as `verify` prints it.
pub(super) fn assert_planted_small(old: &str, new: &str) -> Vec<String> {
    assert!(SMALL.contains(old), "{old}");
    read(&SMALL.replacen(old, new, 1)).map_or_else(
        |found| found.iter().map(ToString::to_string).collect(),
        |_| Vec::new(),
    )
}
