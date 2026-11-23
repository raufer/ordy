// SPDX-License-Identifier: MIT OR Apache-2.0
//! Writes facts as bytes: the codec's version, the seal, then the facts,
//! in postcard's wire format.

use std::fmt;

use super::coherent::incoherent;
use super::seal::seal;
use super::version::VERSION;
use crate::file::Facts;

/// Why facts were not written as bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EncodeError {
    /// The codec refuses a value, as its own words say. postcard refuses a
    /// sequence whose length it is not told and a buffer that is full; the
    /// facts' every list is a `Vec`, and the bytes grow, so it refuses none
    /// of them.
    Refused(String),
    /// The facts do not hold together, as no type of theirs can say: what
    /// they say that cannot be. The reader refuses the bytes of such facts
    /// on every read, by the same check, so the writer writes none.
    Incoherent(&'static str),
}

impl fmt::Display for EncodeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        const KEEP_NONE: &str =
            "Keep no facts for the file, and read them from its bytes when they are asked.";
        match self {
            Self::Refused(said) => {
                write!(
                    formatter,
                    "The codec could not write the facts: {said}. {KEEP_NONE}"
                )
            }
            Self::Incoherent(said) => write!(
                formatter,
                "The facts do not hold together: {said}. {KEEP_NONE}"
            ),
        }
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
    /// Every facts that the writer accepts reads back as written:
    /// [`Facts::decode`] gives the same facts from the bytes. So the writer
    /// refuses what the reader would, by the one check that the two share.
    ///
    /// # Errors
    ///
    /// Returns [`EncodeError::Incoherent`] for facts that say what cannot
    /// be, those of a file that is not UTF-8 that hold a definition, an
    /// import, a name list or a cap; and [`EncodeError::Refused`] where the
    /// codec refuses a value, which it does for none of the facts' types.
    pub fn encode(&self) -> Result<Vec<u8>, EncodeError> {
        if let Some(said) = incoherent(self) {
            return Err(EncodeError::Incoherent(said));
        }
        let version = postcard::to_extend(&VERSION, Vec::new()).map_err(|error| refused(&error))?;
        let facts = postcard::to_extend(self, Vec::new()).map_err(|error| refused(&error))?;
        let mut bytes = version.clone();
        bytes.extend(seal(&[&version, &facts]));
        bytes.extend(facts);
        Ok(bytes)
    }
}

/// Returns the refusal that carries the codec's own words for `error`.
pub(super) fn refused(error: &postcard::Error) -> EncodeError {
    EncodeError::Refused(error.to_string())
}
