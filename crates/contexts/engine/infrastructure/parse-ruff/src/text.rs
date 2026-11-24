// SPDX-License-Identifier: MIT OR Apache-2.0
//! A file's text as places: where each line starts, as Python counts lines,
//! and the line and the column of an offset, each found in a time that does
//! not grow with the length of the line.

use std::num::NonZeroU32;

use facts::Place;

/// The byte order mark of UTF-8, which Python reads past at the start of a
/// file: it is no character of the first line.
const MARK: char = '\u{feff}';

/// Holds where each line of a text starts, and where each of its bytes that
/// continues a character stands, so that an offset is a place.
pub(crate) struct Lines<'a> {
    /// The text.
    text: &'a str,
    /// The offset at which each line starts, in the order of the lines: the
    /// first line starts after a byte order mark, and each other line after
    /// a `\n`, a `\r\n` or a bare `\r`.
    starts: Vec<usize>,
    /// The offset of each byte that continues a character of more than one
    /// byte, in their order: the characters before an offset are the bytes
    /// before it less those of them that stand here.
    continuations: Vec<usize>,
}

impl<'a> Lines<'a> {
    /// Returns the lines of `text`.
    pub(crate) fn of(text: &'a str) -> Self {
        let bytes = text.as_bytes();
        let first = if text.starts_with(MARK) {
            MARK.len_utf8()
        } else {
            0
        };
        let mut starts = vec![first];
        let mut continuations = Vec::new();
        for (offset, byte) in bytes.iter().enumerate() {
            let ends = *byte == b'\n' || (*byte == b'\r' && bytes.get(offset + 1) != Some(&b'\n'));
            if ends {
                starts.push(offset + 1);
            } else if *byte & 0b1100_0000 == 0b1000_0000 {
                continuations.push(offset);
            }
        }
        Self {
            text,
            starts,
            continuations,
        }
    }

    /// Returns the index, counted from 0, of the line that holds `offset`.
    fn index(&self, offset: usize) -> usize {
        self.starts
            .partition_point(|start| *start <= offset)
            .saturating_sub(1)
    }

    /// Returns how many characters stand before `offset`, less the bytes
    /// that only continue one.
    fn continued(&self, offset: usize) -> usize {
        self.continuations.partition_point(|at| *at < offset)
    }

    /// Returns the place of the character at `offset`: its line, and its
    /// column, the Unicode code points from the start of the line up to it,
    /// plus 1.
    pub(crate) fn place(&self, offset: usize) -> Place {
        let index = self.index(offset);
        let start = self.starts.get(index).copied().unwrap_or_default();
        let bytes = offset.saturating_sub(start);
        let continuing = self.continued(offset) - self.continued(start.min(offset));
        Place {
            line: counted(index + 1),
            column: counted(bytes.saturating_sub(continuing) + 1),
        }
    }

    /// Returns the line of a place that the grammar refuses at `offset`: an
    /// offset at the end of the text, or past it, is on the text's last
    /// line, as Python reports a place at the end of a file, whether or not
    /// the text ends in a line end.
    pub(crate) fn refused(&self, offset: usize) -> NonZeroU32 {
        let last = self.text.len().saturating_sub(1);
        counted(self.index(offset.min(last)) + 1)
    }
}

/// Returns `count` as a line or a column, which is 1 or more: a count past
/// what 32 bits hold is given as the largest that they hold, and no text
/// that the parser reads has one.
fn counted(count: usize) -> NonZeroU32 {
    u32::try_from(count)
        .ok()
        .and_then(NonZeroU32::new)
        .unwrap_or(NonZeroU32::MAX)
}
