// SPDX-License-Identifier: MIT OR Apache-2.0
//! How a place inside a tree is named: by its path from the tree's top.

use std::fmt;

use super::error::TreeError;

/// Names a place inside a tree: the names of the folders from the tree's top
/// down to it, and its own name, joined by `/`.
///
/// A path is bytes, as a disk and a repository hold names, and need not be
/// UTF-8: a file whose name is not UTF-8 is named by its bytes, exactly, so
/// that a tree that holds one is still read whole and a change to it is
/// still told. [`TreePath::text`] gives no text for such a path, and a
/// caller that needs text decides what such a file means to it. Paths are
/// ordered byte by byte, which for text is code point by code point.
///
/// What the type promises is by `/` alone: no part is empty, `.` or `..`,
/// and no byte is NUL, so that no path climbs out of its tree part by
/// part. A name that one system would read as leaving a folder, a part
/// with a backslash, a drive's letter and colon, a name that opens with
/// two backslashes, is a name like any other here, since a history holds
/// such names: an adapter that reads a disk guards what its own system
/// reads so, as [`Tree`](super::Tree) says.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TreePath(Vec<u8>);

impl TreePath {
    /// Returns the path that `bytes` spell, relative to the tree's top and
    /// with `/` between its parts.
    ///
    /// # Errors
    ///
    /// [`TreeError::Outside`], when the bytes name no place inside a tree:
    /// they are empty, hold a NUL byte, or hold a part that is empty, `.` or
    /// `..`. So a path that starts or ends with `/` is refused, and no path
    /// climbs out of its tree.
    pub fn new(bytes: impl Into<Vec<u8>>) -> Result<Self, TreeError> {
        let bytes = bytes.into();
        let inside = !bytes.contains(&0)
            && bytes
                .split(|byte| *byte == b'/')
                .all(|part| !part.is_empty() && part != b"." && part != b"..");
        if inside {
            Ok(Self(bytes))
        } else {
            Err(TreeError::Outside { path: bytes })
        }
    }

    /// Returns the path's bytes, with `/` between its parts.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    /// Returns the path as text, and nothing when its bytes are not UTF-8.
    #[must_use]
    pub fn text(&self) -> Option<&str> {
        std::str::from_utf8(&self.0).ok()
    }
}

/// Writes the path for a person: text as text; a byte that is not UTF-8 as
/// `\x` and its two hexadecimal digits; and a backslash of the text as two,
/// so that two different paths never read alike.
impl fmt::Display for TreePath {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        Written(&self.0).fmt(formatter)
    }
}

impl fmt::Debug for TreePath {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "`{self}`")
    }
}

/// Writes bytes that are a path, or were given as one, for a person, the
/// one way in which every refusal writes a path: text as text; a byte that
/// is not UTF-8 as `\x` and its two hexadecimal digits; a NUL as `\0`; and
/// a backslash of the text as two, so that two different paths never read
/// alike.
pub(super) struct Written<'bytes>(pub(super) &'bytes [u8]);

impl fmt::Display for Written<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for chunk in self.0.utf8_chunks() {
            for letter in chunk.valid().chars() {
                match letter {
                    '\\' => formatter.write_str("\\\\")?,
                    '\0' => formatter.write_str("\\0")?,
                    letter => fmt::Write::write_char(formatter, letter)?,
                }
            }
            for byte in chunk.invalid() {
                write!(formatter, "\\x{byte:02x}")?;
            }
        }
        Ok(())
    }
}
