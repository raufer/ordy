// SPDX-License-Identifier: MIT OR Apache-2.0
//! The one way in which bytes are written as text for a person.

use std::fmt;

/// Writes bytes as text for a person: text as text; each byte that is no
/// UTF-8 as `\x` and its two hexadecimal digits, in lower case; a NUL as
/// `\0`; and a backslash as two, so that two different runs of bytes never
/// read alike.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Written<'bytes>(
    /// The bytes that are written.
    pub &'bytes [u8],
);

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
