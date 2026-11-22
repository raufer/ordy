// SPDX-License-Identifier: MIT OR Apache-2.0
//! What reading one file's syntax found: the file is valid, is not UTF-8, or
//! holds syntax errors, each at its line.

/// Holds what reading one file's syntax under a version's grammar found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Syntax {
    /// The grammar admits every statement of the file.
    Valid,
    /// The file's bytes are UTF-8 up to the byte at `offset` and not from
    /// there, so no grammar was asked.
    NotUtf8 {
        /// The offset of the first byte that is not UTF-8, counted from 0.
        offset: usize,
    },
    /// The grammar refuses the file at each of these places, in the order
    /// of their lines, then of their kinds and their messages.
    Invalid(Vec<SyntaxError>),
}

/// Holds one place where a version's grammar refuses a file.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SyntaxError {
    /// The line that the place starts on, counted from 1 as Python counts
    /// lines: `\n`, `\r\n` and a bare `\r` each end one. A place at the end
    /// of the file is on its last line, as Python reports it, whether or not
    /// the file ends in a line end.
    pub line: usize,
    /// Whether no version of Python admits it, or only another version.
    pub kind: Kind,
    /// What the parser says of it, in the parser's own words: a new version
    /// of the parser may change them, so they are for a person to read, and
    /// nothing matches on them.
    pub message: String,
}

/// Names why a version's grammar refuses a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    /// A syntax error: the grammar of no version of Python admits it.
    Error,
    /// Unsupported syntax: the version asked does not admit it, and the
    /// grammar of another version does, such as `lazy import` before
    /// Python 3.15.
    Unsupported,
}
