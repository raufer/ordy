// SPDX-License-Identifier: MIT OR Apache-2.0
//! Writes facts as bytes: the codec's version, the seal, then the facts,
//! in postcard's wire format.

use std::fmt;

use super::seal::seal;
use super::version::VERSION;
use crate::file::Facts;

/// Says that the codec could not write a value: the codec's own words.
///
/// postcard refuses a sequence whose length it is not told and a buffer
/// that is full; the facts' every list is a `Vec`, and the bytes grow, so
/// it refuses none of them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EncodeError(String);

impl fmt::Display for EncodeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "The codec could not write the facts: {}. Keep no facts for the file, and read them from its bytes when they are asked.",
            self.0
        )
    }
}

impl std::error::Error for EncodeError {}

impl Facts {
    /// Returns the bytes of the facts: [`VERSION`], its major and then its
    /// minor; the seal, the first 8 bytes of the SHA-256 of every other
    /// byte; then the facts, each field in the order that its type
    /// declares, in postcard's wire format. The same facts give the same
    /// bytes on every platform: every number is a varint of its value,
    /// every text its length and its UTF-8, an alternative its index, and
    /// no float is written.
    ///
    /// # Errors
    ///
    /// Returns an [`EncodeError`] where the codec refuses a value, which it
    /// does for none of the facts' types.
    pub fn encode(&self) -> Result<Vec<u8>, EncodeError> {
        let version = postcard::to_extend(&VERSION, Vec::new()).map_err(|error| refused(&error))?;
        let facts = postcard::to_extend(self, Vec::new()).map_err(|error| refused(&error))?;
        let mut bytes = version.clone();
        bytes.extend(seal(&version, &facts));
        bytes.extend(facts);
        Ok(bytes)
    }
}

/// Returns the refusal that carries the codec's own words for `error`.
pub(super) fn refused(error: &postcard::Error) -> EncodeError {
    EncodeError(error.to_string())
}
