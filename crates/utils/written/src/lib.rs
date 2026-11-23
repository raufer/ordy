// SPDX-License-Identifier: MIT OR Apache-2.0
//! Bytes written as text for a person, so that no two runs of bytes read alike.
//!
//! A path, a folder that was given or a value of a setting is bytes, and
//! need not be UTF-8. Every place that writes such bytes as text writes
//! them through [`Written`]: text as text, each byte that is no UTF-8 as
//! `\x` and its two hexadecimal digits, a NUL as `\0`, and a backslash as
//! two, so that the bytes `\xff` and the text `\xff` never read alike.
//!
//! # Examples
//!
//! ```
//! use ordy_written::Written;
//!
//! assert_eq!(Written(b"pkg/caf\xe9.py").to_string(), r"pkg/caf\xe9.py");
//! assert_eq!(Written(br"pkg/caf\xe9.py").to_string(), r"pkg/caf\\xe9.py");
//! ```

mod written;

pub use written::Written;

#[cfg(test)]
mod tests;
