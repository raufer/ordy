// SPDX-License-Identifier: MIT OR Apache-2.0
//! The command line and the setting as the process hands them, read as text: no byte is replaced.

use std::ffi::OsStr;

use written::Written;

/// Returns `words` as text, each whole; or the place of the first that is not text, counted from 1.
pub(crate) fn texts<W: AsRef<OsStr>>(words: &[W]) -> Result<Vec<String>, usize> {
    words
        .iter()
        .enumerate()
        .map(|(at, word)| word.as_ref().to_str().map(str::to_owned).ok_or(at + 1))
        .collect()
}

/// Returns `raw` as the one writer writes bytes as text: its text, with each byte that is no UTF-8 written as `\x` and its two hexadecimal digits in lower case and each backslash as two, so that no two values read alike.
pub(crate) fn written(raw: &OsStr) -> String {
    Written(raw.as_encoded_bytes()).to_string()
}
