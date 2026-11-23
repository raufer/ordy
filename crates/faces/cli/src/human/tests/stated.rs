// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rendering's line of the statements of roots that were not read.

use formats::{Outcome, Output};
use serde_json::Map;

use super::{numbered, profile, unread};
use crate::render;

/// The line of the statements of roots not read counts them all, and shows the first ten.
///
/// Scenario: the result of `ordy profile` for a graph of 2 source files, with nothing unread but 150 statements of roots not read, `s00.py` to `s149.py`, of which the line names the first 100 in the order of their paths, is rendered with no next action.
///
/// Expected behavior:
/// - the line says `in 150 files`, the total, and not the 100 that the line names;
/// - it shows the first 10 paths, `s00.py` to `s09.py`, and that 140 more are in it.
#[test]
fn the_line_of_the_statements_of_roots_not_read_counts_them_all() {
    let mut statements = unread(&[], &[], 0);
    statements.stated_roots = formats::Listed::of(&numbered("s", 150));
    let output = Output::new(
        "ordy profile",
        Outcome::Result {
            args: Map::new(),
            result: profile((2, 0), 0, &[], statements).value(),
        },
        Vec::new(),
    );

    let shown: String = numbered("s", 10)
        .iter()
        .map(|path| ["    ", path.as_str(), "\n"].concat())
        .collect();
    assert!(
        render(&output).contains(&format!(
            "  stated roots not read, in 150 files:\n{shown}    … and 140 more\n"
        )),
        "{}",
        render(&output)
    );
}
