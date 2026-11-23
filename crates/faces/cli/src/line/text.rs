// SPDX-License-Identifier: MIT OR Apache-2.0
//! The command line and the setting as the process hands them, read as text: no byte is replaced.

use std::ffi::OsStr;
use std::fmt::Write as _;

/// Returns `words` as text, each whole; or the place of the first that is not text, counted from 1.
pub(crate) fn texts<W: AsRef<OsStr>>(words: &[W]) -> Result<Vec<String>, usize> {
    words
        .iter()
        .enumerate()
        .map(|(at, word)| word.as_ref().to_str().map(str::to_owned).ok_or(at + 1))
        .collect()
}

/// Returns `raw` as text, whole where it is text; else its text with each byte that is no UTF-8 written as `\x` and its two hexadecimal digits in lower case.
pub(crate) fn written(raw: &OsStr) -> String {
    if let Some(text) = raw.to_str() {
        return text.to_owned();
    }
    let mut written = String::new();
    for chunk in raw.as_encoded_bytes().utf8_chunks() {
        written.push_str(chunk.valid());
        for byte in chunk.invalid() {
            // A `String` takes every write, so this cannot fail.
            let _ = write!(written, "\\x{byte:02x}");
        }
    }
    written
}
