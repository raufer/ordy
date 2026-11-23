// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where a thing is written in its file's text.

use std::num::NonZeroU32;

use serde::{Deserialize, Serialize};

/// Holds where a thing is written: its line and its column, each counted
/// from 1, so that neither can be 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Place {
    /// The line, counted from 1 as Python counts lines: `\n`, `\r\n` and a
    /// bare `\r` each end one.
    pub line: NonZeroU32,
    /// The column of the thing's first character: the Unicode code points
    /// from the start of its line up to it, plus 1, a byte order mark at
    /// the start of the file not counted. Python's own `ast` gives a column
    /// in bytes of UTF-8, counted from 0.
    pub column: NonZeroU32,
}
