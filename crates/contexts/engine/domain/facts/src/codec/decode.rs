// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads facts from their bytes: the version first, and the facts only
//! under a major that this reader reads.

use std::fmt;

use super::version::{VERSION, Version};
use crate::file::Facts;

/// Why bytes were not read as facts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DecodeError {
    /// The bytes end before they state a version: they hold no facts.
    Unversioned,
    /// The bytes state a major that this reader does not read; nothing
    /// after the version was read.
    UnknownMajor(Version),
    /// The bytes after the version are not facts of this reader's major, as
    /// the codec's own words say.
    Malformed(String),
    /// The bytes state this reader's minor, or an earlier one, and more
    /// bytes follow the facts than that minor writes.
    Trailing {
        /// The minor that the bytes state.
        minor: u32,
        /// How many bytes follow the facts.
        bytes: usize,
    },
}

impl fmt::Display for DecodeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unversioned => write!(
                formatter,
                "The bytes end before they state the codec's version, so they hold no facts. Read the file's facts from its bytes again."
            ),
            Self::UnknownMajor(found) => write!(
                formatter,
                "The facts are written in version {}.{} of the codec, and this reader reads major {} alone. Read the file's facts from its bytes again.",
                found.major, found.minor, VERSION.major
            ),
            Self::Malformed(said) => write!(
                formatter,
                "The bytes after the codec's version are not facts of major {}: {said}. Read the file's facts from its bytes again.",
                VERSION.major
            ),
            Self::Trailing { minor, bytes } => write!(
                formatter,
                "The facts are written in version {}.{minor} of the codec, and {bytes} bytes follow them that the minor does not write. Read the file's facts from its bytes again.",
                VERSION.major
            ),
        }
    }
}

impl std::error::Error for DecodeError {}

impl Facts {
    /// Returns the facts that `bytes` hold, as [`Facts::encode`] wrote them.
    ///
    /// The version is read first, and the facts only when its major is
    /// this reader's. What follows the facts is ignored when the minor is
    /// later than this reader's, which is what a later minor appends, and
    /// refused otherwise.
    ///
    /// # Errors
    ///
    /// Returns [`DecodeError::Unversioned`] for bytes that state no version,
    /// [`DecodeError::UnknownMajor`] for a major other than [`VERSION`]'s,
    /// [`DecodeError::Malformed`] for bytes after the version that are not
    /// facts, and [`DecodeError::Trailing`] for bytes after the facts of a
    /// minor that writes none.
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        let Ok((version, body)) = postcard::take_from_bytes::<Version>(bytes) else {
            return Err(DecodeError::Unversioned);
        };
        if version.major != VERSION.major {
            return Err(DecodeError::UnknownMajor(version));
        }
        let (facts, after) = postcard::take_from_bytes::<Self>(body)
            .map_err(|error| DecodeError::Malformed(error.to_string()))?;
        let later = version.minor > VERSION.minor;
        if !later && !after.is_empty() {
            return Err(DecodeError::Trailing {
                minor: version.minor,
                bytes: after.len(),
            });
        }
        Ok(facts)
    }
}
