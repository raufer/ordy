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
//! is dropped. The place of a directive is its `#`. Which tool's directives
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

/// Returns the tool's word, the verb and the arguments of the directive
/// that `after` gives, the text after a `#`, where it gives one, with the
/// length of `after` up to its closing bracket.
fn directive(after: &str) -> Option<(&str, &str, &str, usize)> {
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
    let closed = rest.find(')')?;
    let arguments = rest.get(..closed)?;
    let length = after.len() - rest.len() + closed + 1;
    (!tool.is_empty() && !verb.is_empty()).then_some((tool, verb, arguments, length))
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
            let Some((tool, verb, arguments, length)) =
                written.get(at + 1..).and_then(directive)
            else {
                continue;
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
