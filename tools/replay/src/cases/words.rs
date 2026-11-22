// SPDX-License-Identifier: MIT OR Apache-2.0
//! The words of a command line as one JSON array of strings, as the stand-in program `words` prints them.

use std::fmt::Write as _;

/// Returns `words` as one JSON array of strings, with no space between its
/// tokens: a quotation mark, a reverse solidus and each control character
/// escaped, every other character as it is.
#[must_use]
pub fn json(words: &[String]) -> String {
    let mut line = String::from("[");
    for (at, word) in words.iter().enumerate() {
        if at > 0 {
            line.push(',');
        }
        line.push('"');
        for character in word.chars() {
            match character {
                '"' => line.push_str("\\\""),
                '\\' => line.push_str("\\\\"),
                control if control < ' ' => {
                    let _ = write!(line, "\\u{:04x}", u32::from(control));
                }
                other => line.push(other),
            }
        }
        line.push('"');
    }
    line.push(']');
    line
}
