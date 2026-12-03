// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a text's words are, each with the bytes at which it starts and ends (8.19 and 8.21 of `docs/spec/selector.md`).

/// A word of a text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Word<'text> {
    /// A `(`.
    Open,
    /// A `)`.
    Close,
    /// A `,`.
    Comma,
    /// An `=`.
    Equals,
    /// What stands in double quotes.
    Quoted(&'text str),
    /// What stands between two of the characters that end a word.
    Plain(&'text str),
    /// A double quote that is never closed.
    Unclosed,
    /// The text's end.
    End,
}

/// A word, and the bytes at which it starts and ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Placed<'text> {
    /// The byte at which the word starts.
    pub(super) at: usize,
    /// The byte after the word's last.
    pub(super) end: usize,
    /// The word.
    pub(super) word: Word<'text>,
}

/// Returns whether `character` is a space, a tab or a line's end.
const fn is_blank(character: char) -> bool {
    matches!(character, ' ' | '\t' | '\n' | '\r')
}

/// Returns whether `character` ends a word.
pub(super) const fn ends(character: char) -> bool {
    is_blank(character) || matches!(character, '(' | ')' | ',' | '=')
}

/// Returns the first word of `text` from the byte `from`.
pub(super) fn word_at(text: &str, from: usize) -> Placed<'_> {
    let rest = text.get(from..).unwrap_or_default();
    let rest = rest.trim_start_matches(is_blank);
    let at = text.len() - rest.len();
    let of = |word, length| Placed {
        at,
        end: at + length,
        word,
    };
    match rest.chars().next() {
        None => of(Word::End, 0),
        Some('(') => of(Word::Open, 1),
        Some(')') => of(Word::Close, 1),
        Some(',') => of(Word::Comma, 1),
        Some('=') => of(Word::Equals, 1),
        Some('"') => match rest.split('"').nth(1) {
            Some(held) if rest.len() > held.len() + 1 => of(Word::Quoted(held), held.len() + 2),
            Some(_) | None => of(Word::Unclosed, rest.len()),
        },
        Some(_) => {
            let word = rest
                .split(|next| ends(next) || next == '"')
                .next()
                .unwrap_or_default();
            of(Word::Plain(word), word.len())
        }
    }
}
