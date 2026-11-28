// SPDX-License-Identifier: MIT OR Apache-2.0
//! A GraphQL document with its strings and its comments taken out, read as
//! the published grammar of GraphQL reads them, so that what a text or a
//! comment only names is no name of the document.
//!
//! By that grammar a line ends at a line feed and at a carriage return. A
//! comment runs from `#` to the end of its line. A string stands between
//! two `"` on one line, and in it a backslash takes the character after
//! it. A block string stands between two `"""`, over any number of lines,
//! and in it a backslash means something only before `"""`, which then do
//! not end the string: before anything else it is a character like any
//! other.

use serde_json::Value;

/// Whether the character ends a line of a document.
const fn ends_line(character: char) -> bool {
    matches!(character, '\n' | '\r')
}

/// Returns the document with a blank in the place of each of its strings
/// and comments. A string that its line leaves open ends with the line,
/// and what stands on the next line is read.
pub(super) fn bare(document: &str) -> String {
    let characters: Vec<char> = document.chars().collect();
    let quotes = |at: usize| {
        let three = characters.get(at..at + 3);
        three.is_some_and(|three| three.iter().all(|quote| *quote == '"'))
    };
    let mut bare = String::new();
    let mut at = 0;
    while let Some(character) = characters.get(at).copied() {
        match character {
            '#' => {
                while characters.get(at).is_some_and(|inside| !ends_line(*inside)) {
                    at += 1;
                }
                bare.push(' ');
            }
            '"' if quotes(at) => {
                at += 3;
                while at < characters.len() && !quotes(at) {
                    let escaped = characters.get(at) == Some(&'\\') && quotes(at + 1);
                    at += if escaped { 4 } else { 1 };
                }
                at += 3;
                bare.push(' ');
            }
            '"' => {
                at += 1;
                while let Some(inside) = characters.get(at).copied() {
                    if inside == '"' || ends_line(inside) {
                        break;
                    }
                    let taken = characters.get(at + 1).copied();
                    let escapes = inside == '\\' && !taken.is_some_and(ends_line);
                    at += if escapes { 2 } else { 1 };
                }
                at += 1;
                bare.push(' ');
            }
            other => {
                bare.push(other);
                at += 1;
            }
        }
    }
    bare
}

/// Adds every string that the JSON value holds to `found`, its keys left
/// out.
pub(super) fn strings(value: &Value, found: &mut Vec<String>) {
    match value {
        Value::String(text) => found.push(text.clone()),
        Value::Array(items) => items.iter().for_each(|item| strings(item, found)),
        Value::Object(members) => members.values().for_each(|member| strings(member, found)),
        Value::Null | Value::Bool(_) | Value::Number(_) => {}
    }
}
