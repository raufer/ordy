// SPDX-License-Identifier: MIT OR Apache-2.0
//! Numbers and runs of bytes written one after another, and read back with no read past their end.
//!
//! A [`Writer`] writes each number little-endian, each run of bytes after
//! its length, and a flag as one byte, `1` or `0`; a [`Cursor`] reads them
//! back in the same order. A read that would pass the end of the bytes
//! gives none and moves nothing, and a count read is none where more
//! things would follow than bytes are left, so that a damaged length asks
//! for nothing that the bytes cannot hold. What the bytes mean, their
//! order, their major and their seal, is the caller's.
//!
//! # Examples
//!
//! ```
//! use ordy_encoded::{Cursor, Writer};
//!
//! let mut writer = Writer::default();
//! writer.u32(7);
//! writer.run(b"pkg/app.py");
//! let bytes = writer.into_bytes();
//!
//! let mut cursor = Cursor::new(&bytes);
//! assert_eq!(cursor.u32(), Some(7));
//! assert_eq!(cursor.run(), Some(&b"pkg/app.py"[..]));
//! assert!(cursor.ended());
//! ```

mod cursor;
mod writer;

pub use cursor::Cursor;
pub use writer::Writer;

#[cfg(test)]
mod tests;
