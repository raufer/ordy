// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where a thing is written in its file's text.

use serde::{Deserialize, Serialize};

/// Holds where a thing is written: its line and its column, each counted from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Place {
    /// The line, counted from 1 as Python counts lines: `\n`, `\r\n` and a
    /// bare `\r` each end one.
    pub line: u32,
    /// The column of the thing's first character, counted from 1 in
    /// characters, and not in bytes, from the start of its line.
    pub column: u32,
}
