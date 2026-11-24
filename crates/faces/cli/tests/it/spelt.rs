// SPDX-License-Identifier: MIT OR Apache-2.0
//! A word of a command line as a leaf writes one: its text, or its bytes as a shell spells them.

use std::ffi::OsString;

/// Returns the bytes that `token` spells: a word written `$'…'`, as a shell writes one, with `\xNN` for a byte by its two hexadecimal digits; any other word as it is.
fn spelt(token: &str) -> Option<Vec<u8>> {
    let Some(quoted) = token
        .strip_prefix("$'")
        .and_then(|rest| rest.strip_suffix('\''))
    else {
        return Some(token.as_bytes().to_vec());
    };
    let mut bytes = Vec::new();
    let mut rest = quoted;
    while let Some(at) = rest.find("\\x") {
        bytes.extend_from_slice(rest.get(..at)?.as_bytes());
        let digits = rest.get(at + 2..at + 4)?;
        bytes.push(u8::from_str_radix(digits, 16).ok()?);
        rest = rest.get(at + 4..)?;
    }
    bytes.extend_from_slice(rest.as_bytes());
    Some(bytes)
}

/// Returns the word that `token` spells, as [`spelt`] reads it; `None` where its bytes are no text on a system whose words are not bytes.
pub(crate) fn word(token: &str) -> Option<OsString> {
    let bytes = spelt(token)?;
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt as _;
        Some(OsString::from_vec(bytes))
    }
    #[cfg(not(unix))]
    {
        String::from_utf8(bytes).ok().map(OsString::from)
    }
}
