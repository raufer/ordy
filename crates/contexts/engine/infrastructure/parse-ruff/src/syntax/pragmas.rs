// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads the directives that a file's comments give a tool: each
//! `# <tool>: <verb>(<arguments>)`, of any tool.
//!
//! A comment is a comment token of the parser's, and never a string that
//! holds a `#`. Each directive in a comment's text counts, from any `#`
//! in it that stands after the one before: a `#`, any white space, the tool's word (an ASCII letter,
//! then ASCII letters, digits, `_`, `.` and `-`), a colon, any white
//! space, the verb (an ASCII letter or `_`, then ASCII letters, digits, `_`
//! and `-`), and the arguments between brackets, which hold no closing
//! bracket. The arguments are split at commas and trimmed, and an empty one
//! is dropped. The place of a directive is its `#`. Where a directive's
//! arguments open and no bracket closes them, none closes after them
//! either, and the rest of the comment is not read: each byte of a comment
//! is looked through once, however many `#` it holds. Which tool's directives
//! count is not read here: the facts hold every tool's alike. A comment
//! that gives none, such as `# noqa: E501` or `# type: ignore`, is not
//! kept.

use std::ops::Range;

use facts::Pragma;

use crate::text::Lines;

/// Returns the length of the start of `text` whose first character `first`
/// admits and every other `rest` admits.
fn word(text: &str, first: fn(char) -> bool, rest: fn(char) -> bool) -> usize {
    let mut characters = text.char_indices();
    match characters.next() {
        Some((_, character)) if first(character) => characters
            .find(|(_, character)| !rest(*character))
            .map_or(text.len(), |(at, _)| at),
        Some(_) | None => 0,
    }
}

/// What the text after a `#` gives.
enum After<'a> {
    /// A directive: the tool's word, the verb, the arguments, and the
    /// length of the text after the `#` up to its closing bracket.
    Directive(&'a str, &'a str, &'a str, usize),
    /// No directive.
    Nothing,
    /// The start of a directive whose arguments no bracket closes: no
    /// directive closes after it.
    Unclosed,
}

/// Returns what `after`, the text after a `#`, gives.
fn after(after: &str) -> After<'_> {
    directive(after).unwrap_or(After::Nothing)
}

/// Returns what `after`, the text after a `#`, gives, and nothing where
/// it is not the start of a directive.
fn directive(after: &str) -> Option<After<'_>> {
    let rest = after.trim_start();
    let tool = word(
        rest,
        |character| character.is_ascii_alphabetic(),
        |character| character.is_ascii_alphanumeric() || matches!(character, '_' | '.' | '-'),
    );
    let (tool, rest) = (rest.get(..tool)?, rest.get(tool..)?);
    let rest = rest.strip_prefix(':')?.trim_start();
    let verb = word(
        rest,
        |character| character.is_ascii_alphabetic() || character == '_',
        |character| character.is_ascii_alphanumeric() || matches!(character, '_' | '-'),
    );
    let (verb, rest) = (rest.get(..verb)?, rest.get(verb..)?);
    let rest = rest.strip_prefix('(')?;
    if tool.is_empty() || verb.is_empty() {
        return None;
    }
    let opened = after.len() - rest.len();
    let Some(closed) = rest.find(')') else {
        looked(after.len());
        return Some(After::Unclosed);
    };
    looked(opened + closed + 1);
    let arguments = rest.get(..closed)?;
    Some(After::Directive(tool, verb, arguments, opened + closed + 1))
}

#[cfg(test)]
thread_local! {
    /// How many bytes after a `#` the directives read on this thread have
    /// looked through for their closing bracket, from the `#` on.
    static LOOKED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Counts `bytes` looked through for a closing bracket, where tests count.
fn looked(bytes: usize) {
    #[cfg(test)]
    LOOKED.with(|looked| looked.set(looked.get() + bytes));
    #[cfg(not(test))]
    let _ = bytes;
}

/// Returns how many bytes the directives read on this thread have looked
/// through since the last call.
#[cfg(test)]
pub(super) fn looked_through() -> usize {
    LOOKED.with(|looked| looked.replace(0))
}

/// Returns each directive of `comments`, the places of the comments of
/// `text` in the order written, at its place among `lines`.
pub(crate) fn pragmas(
    text: &str,
    comments: impl Iterator<Item = Range<usize>>,
    lines: &Lines<'_>,
) -> Vec<Pragma> {
    let mut found = Vec::new();
    for comment in comments {
        let Some(written) = text.get(comment.clone()) else {
            continue;
        };
        if !written.contains(':') || !written.contains('(') {
            continue;
        }
        let mut past = 0;
        for (at, _) in written.match_indices('#') {
            if at < past {
                continue;
            }
            let (tool, verb, arguments, length) = match written.get(at + 1..).map(after) {
                Some(After::Directive(tool, verb, arguments, length)) => {
                    (tool, verb, arguments, length)
                }
                Some(After::Unclosed) => break,
                Some(After::Nothing) | None => continue,
            };
            past = at + 1 + length;
            found.push(Pragma {
                tool: tool.to_owned(),
                verb: verb.to_owned(),
                arguments: arguments
                    .split(',')
                    .map(str::trim)
                    .filter(|argument| !argument.is_empty())
                    .map(str::to_owned)
                    .collect(),
                place: lines.place(comment.start + at),
            });
        }
    }
    found
}
