// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where the statements at the top of a text start: the first token of a
//! logical line written with no indentation, its decorators and its
//! clauses being the statement's own; the indentation that a line is
//! written with; and whether any line after a place could start one.

use ruff_python_ast::token::TokenKind;

/// Where the statements at the top of a text start, as its tokens pass.
pub(super) struct Statements {
    /// Where the statement at the top that holds the token read last starts.
    pub(super) start: usize,
    /// Whether the next token starts a logical line.
    pub(super) fresh: bool,
    /// Whether the line at the top read last opens with `@`: the lines
    /// after a decorator, down to its `def` or its `class`, are its
    /// statement's.
    pub(super) decorated: bool,
}

impl Statements {
    /// Takes a token of `kind` that starts at `offset`, on a line that
    /// starts at `top` where it is written with no indentation, and returns
    /// whether a statement at the top starts with it: the first token of a
    /// logical line, at the start of such a line. A token that the lexer
    /// refuses for the indentation of its line starts where its line
    /// starts, and starts no statement at the top: its line stands in the
    /// statement before it.
    pub(super) fn take(&mut self, kind: TokenKind, offset: usize, top: Option<usize>) -> bool {
        if matches!(kind, TokenKind::Newline) {
            self.fresh = true;
            return false;
        }
        let silent = matches!(
            kind,
            TokenKind::Indent
                | TokenKind::Dedent
                | TokenKind::Comment
                | TokenKind::NonLogicalNewline
                | TokenKind::EndOfFile
        );
        if silent || !self.fresh {
            return false;
        }
        self.fresh = false;
        if top != Some(offset) {
            return false;
        }
        // A clause of the statement before it starts at the top too.
        let clause = matches!(
            kind,
            TokenKind::Elif | TokenKind::Else | TokenKind::Except | TokenKind::Finally
        );
        let starts = !self.decorated && !clause;
        if starts {
            self.start = offset;
        }
        self.decorated = matches!(kind, TokenKind::At);
        starts
    }
}

/// Returns the indentation that the line starting at `start` is written
/// with, as its bytes: the spaces, the tabs and the form feeds that open
/// it, with each backslash that continues it on the next line. The lexer
/// reads a line's indentation from these bytes and from nothing else.
pub(super) fn indentation(text: &str, start: usize) -> &str {
    let mut end = start;
    while let Some(length) = piece(text.as_bytes(), end) {
        end += length;
    }
    text.get(start..end).unwrap_or_default()
}

/// Returns how many bytes the piece of an indentation that stands at `at`
/// takes: a space, a tab or a form feed, or a backslash with the line end
/// that it continues; and nothing where no such piece stands there.
pub(super) fn piece(bytes: &[u8], at: usize) -> Option<usize> {
    match bytes.get(at) {
        Some(b' ' | b'\t' | b'\x0c') => Some(1),
        Some(b'\\') => match (bytes.get(at + 1), bytes.get(at + 2)) {
            (Some(b'\r'), Some(b'\n')) => Some(3),
            (Some(b'\n' | b'\r'), _) => Some(2),
            (Some(_) | None, _) => None,
        },
        Some(_) | None => None,
    }
}

/// The first line end of one kind at or after the place last asked for:
/// found once, and kept while places are asked in their order.
#[derive(Clone, Copy, Default)]
pub(super) struct Next {
    /// Where it was looked for from, once it was.
    from: Option<usize>,
    /// Where it stands, or nothing where none stands from there on.
    at: Option<usize>,
}

impl Next {
    /// Returns the first `end` in `text` at or after `at`, looking again
    /// only where what is kept does not answer: so places asked in their
    /// order pass the text once.
    fn find(&mut self, text: &str, end: char, at: usize) -> Option<usize> {
        let kept = self
            .from
            .is_some_and(|from| from <= at && self.at.is_none_or(|found| found >= at));
        if !kept {
            self.from = Some(at);
            self.at = text
                .get(at..)
                .and_then(|rest| rest.find(end))
                .map(|found| at + found);
            #[cfg(test)]
            SEARCHED.with(|searched| {
                let through = self.at.map_or(text.len(), |found| found + 1);
                searched.set(searched.get() + through.saturating_sub(at));
            });
        }
        self.at
    }
}

#[cfg(test)]
thread_local! {
    /// How many bytes every finder of line ends on this thread has looked
    /// through: kept outside the finders, so that a reading that makes new
    /// ones, or forgets what one found, still counts each search.
    static SEARCHED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Returns how many bytes the finders of line ends on this thread have
/// looked through since the last call.
#[cfg(test)]
pub(super) fn searched() -> usize {
    SEARCHED.with(|searched| searched.replace(0))
}

/// Returns whether no line that starts in `text` after `from` could start a
/// statement at the top: each is blank or written with an indentation, so
/// that a statement read at `from` runs to the end. Each kind of line end
/// is looked for through `ends`, which keeps what it found for the next
/// call, so that the calls of one reading pass the text once.
pub(super) fn runs_to_the_end(text: &str, ends: &mut [Next; 2], from: usize) -> bool {
    let bytes = text.as_bytes();
    let [feed, carriage] = ends;
    let mut at = from;
    loop {
        let end = match (feed.find(text, '\n', at), carriage.find(text, '\r', at)) {
            (Some(feed), Some(carriage)) => feed.min(carriage),
            (Some(end), None) | (None, Some(end)) => end,
            (None, None) => return true,
        };
        at = end + 1;
        let blank = matches!(bytes.get(at), None | Some(b'\n' | b'\r'));
        if !blank && piece(bytes, at).is_none() {
            return false;
        }
    }
}
