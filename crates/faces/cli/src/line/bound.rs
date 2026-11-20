// SPDX-License-Identifier: MIT OR Apache-2.0
//! How much of the caller's text an output carries.

/// How many characters of a text that the caller gave an output carries, at most.
pub const ECHO: usize = 128;

/// Returns `text` as an output carries it: whole when it holds at most [`ECHO`] characters, and else its first [`ECHO`] characters followed by `…`.
pub(crate) fn echo(text: &str) -> String {
    if text.chars().count() <= ECHO {
        text.to_owned()
    } else {
        let mut cut: String = text.chars().take(ECHO).collect();
        cut.push('…');
        cut
    }
}
