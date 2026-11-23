// SPDX-License-Identifier: MIT OR Apache-2.0
//! What each thing weighs in the count of a text's depth: a token of a
//! text that is well formed, and a character or a run of letters and
//! digits of one that is not.
//! Each weight is what the parser's reading of that construct costs,
//! measured without optimisation, in units of the cheapest step of nesting;
//! what the parser reads in a loop weighs nothing.

use ruff_python_ast::token::TokenKind;

/// What an indentation counts.
pub(super) const BLOCK: usize = 2;

/// What a bracket counts while it is open, beside the one that it counts
/// where it is written.
pub(super) const BRACKET: usize = 3;

/// What an f-string or a t-string counts while it is open.
pub(super) const TEXT: usize = 1;

/// What `lambda` counts, and `yield`.
pub(super) const KEYWORD: usize = 3;

/// What `async` counts.
const ASYNC: usize = 2;

/// What a level of nesting is: the statement's own, or what opened it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    /// The statement's own level.
    Statement,
    /// `(`.
    Round,
    /// `[`.
    Square,
    /// `{`, a field of an f-string or a t-string among them.
    Curly,
    /// An f-string or a t-string.
    Text,
}

/// What a token is to the count.
pub(super) enum Weight {
    /// What the parser reads in a loop, or what nests nothing: a name, a
    /// number, a string, `=`, `or`, a comparison, a keyword of a statement.
    Nothing,
    /// A token that takes what follows it, or that a chain grows by: so
    /// many units in the run of its level.
    Count(usize),
    /// An opening bracket, or the start of an f-string or a t-string.
    Open(Kind),
    /// A closing bracket, or the end of an f-string or a t-string.
    Close(Kind),
    /// A comma.
    Comma,
    /// A semicolon.
    Semicolon,
    /// The end of a logical line.
    Line,
    /// `lambda`, whose commas are its own up to its colon.
    Lambda,
    /// A colon.
    Colon,
    /// `yield`, which takes the commas after it.
    Yield,
    /// A token that the lexer refuses.
    Refused,
}

/// Returns what a token of `kind` is to the count: every kind that the
/// lexer gives is named, so that a kind that another version of the parser
/// adds stops the build here, where its weight is chosen.
#[expect(
    clippy::too_many_lines,
    reason = "one line for each of the lexer's kinds of token, matched in full: the table is as long as the kinds are many"
)]
pub(super) const fn weight(kind: TokenKind) -> Weight {
    use TokenKind as T;
    match kind {
        T::Identifier
        | T::Int
        | T::Float
        | T::Complex
        | T::String
        | T::FStringMiddle
        | T::TStringMiddle
        | T::Comment
        | T::NonLogicalNewline
        | T::Indent
        | T::Dedent
        | T::EndOfFile
        | T::True
        | T::False
        | T::None
        | T::Ellipsis
        | T::Case
        | T::Lazy
        | T::Match
        | T::Type
        | T::Equal
        | T::Rarrow
        | T::Exclamation
        | T::Question
        | T::Less
        | T::Greater
        | T::EqEqual
        | T::NotEqual
        | T::LessEqual
        | T::GreaterEqual
        | T::DoubleStarEqual
        | T::PlusEqual
        | T::MinusEqual
        | T::StarEqual
        | T::SlashEqual
        | T::PercentEqual
        | T::AmperEqual
        | T::VbarEqual
        | T::CircumflexEqual
        | T::LeftShiftEqual
        | T::RightShiftEqual
        | T::DoubleSlashEqual
        | T::AtEqual
        | T::And
        | T::Or
        | T::In
        | T::Is
        | T::As
        | T::Assert
        | T::Break
        | T::Class
        | T::Continue
        | T::Def
        | T::Del
        | T::Elif
        | T::Else
        | T::Except
        | T::Finally
        | T::For
        | T::From
        | T::Global
        | T::Import
        | T::Nonlocal
        | T::Pass
        | T::Raise
        | T::Return
        | T::Try
        | T::While
        | T::With
        | T::IpyEscapeCommand => Weight::Nothing,
        T::Not
        | T::Await
        | T::If
        | T::Plus
        | T::Minus
        | T::Tilde
        | T::Star
        | T::DoubleStar
        | T::Slash
        | T::DoubleSlash
        | T::Percent
        | T::At
        | T::LeftShift
        | T::RightShift
        | T::Amper
        | T::Vbar
        | T::CircumFlex
        | T::Dot
        | T::ColonEqual => Weight::Count(1),
        T::Async => Weight::Count(ASYNC),
        T::Lpar => Weight::Open(Kind::Round),
        T::Lsqb => Weight::Open(Kind::Square),
        T::Lbrace => Weight::Open(Kind::Curly),
        T::FStringStart | T::TStringStart => Weight::Open(Kind::Text),
        T::Rpar => Weight::Close(Kind::Round),
        T::Rsqb => Weight::Close(Kind::Square),
        T::Rbrace => Weight::Close(Kind::Curly),
        T::FStringEnd | T::TStringEnd => Weight::Close(Kind::Text),
        T::Comma => Weight::Comma,
        T::Semi => Weight::Semicolon,
        T::Newline => Weight::Line,
        T::Lambda => Weight::Lambda,
        T::Colon => Weight::Colon,
        T::Yield => Weight::Yield,
        T::Unknown => Weight::Refused,
    }
}

/// Returns what a character of a text that is not well formed could weigh.
pub(super) const fn character(byte: u8) -> usize {
    match byte {
        b'(' | b'[' | b'{' => BRACKET + 1,
        b'\'' | b'"' => TEXT,
        b'-' | b'+' | b'~' | b'*' | b'/' | b'%' | b'@' | b'<' | b'>' | b'&' | b'|' | b'^'
        | b'.' | b':' => 1,
        _ => 0,
    }
}

/// The words that take what follows them, each with what it counts in a
/// text that is not well formed.
const WORDS: [(&[u8], usize); 6] = [
    (b"not", 1),
    (b"await", 1),
    (b"if", 1),
    (b"async", ASYNC),
    (b"lambda", KEYWORD),
    (b"yield", KEYWORD),
];

/// Returns what `run`, a run of letters, digits and `_` of a text that is
/// not well formed, could weigh. A run that opens with a letter or with
/// `_` is one name to the lexer, and weighs what that word weighs. A run
/// that opens with a digit is a number and then whatever follows it, read
/// from wherever the number ends, so that `0if` is `0` and `if`: such a
/// run weighs each word that it holds, wherever the word stands in it.
pub(super) fn word(run: &[u8]) -> usize {
    let apart = run.first().is_some_and(u8::is_ascii_digit);
    WORDS
        .iter()
        .map(|(word, weight)| {
            let held = if apart {
                run.windows(word.len())
                    .filter(|window| window == word)
                    .count()
            } else {
                usize::from(run == *word)
            };
            weight * held
        })
        .sum()
}
