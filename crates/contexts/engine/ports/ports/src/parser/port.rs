// SPDX-License-Identifier: MIT OR Apache-2.0
//! The trait of a parser.

use facts::Facts;

/// Reads one file's bytes into its facts.
///
/// A parser is given bytes and nothing else: no path, no other file and no
/// setting of a run, so that the same bytes give the same facts wherever
/// and whenever they are read. It refuses nothing: a file that declares an
/// encoding other than UTF-8, bytes that are not UTF-8, and bytes that the
/// grammar does not admit, give facts whose header says so.
pub trait Parser {
    /// Returns what the file of `bytes` says, as written.
    ///
    /// The header of the facts states the extractor that read them, which
    /// is one for every file that this parser reads, and the content id of
    /// `bytes`, which is the key that the facts are kept under.
    fn facts(&self, bytes: &[u8]) -> Facts;
}
