// SPDX-License-Identifier: MIT OR Apache-2.0
//! How much of a text that the caller gave an output carries.

/// How many characters of a text that the caller gave an output carries, at most.
pub const ECHO: usize = 128;

/// Returns `text` as an output carries it: whole when it holds at most [`ECHO`] characters, and else its first [`ECHO`] characters followed by `…`.
///
/// # Examples
///
/// ```
/// assert_eq!(ordy_formats::echo("src"), "src");
/// assert_eq!(ordy_formats::echo(&"a".repeat(130)), format!("{}…", "a".repeat(128)));
/// ```
#[must_use]
pub fn echo(text: &str) -> String {
    if text.chars().count() <= ECHO {
        text.to_owned()
    } else {
        let mut cut: String = text.chars().take(ECHO).collect();
        cut.push('…');
        cut
    }
}
