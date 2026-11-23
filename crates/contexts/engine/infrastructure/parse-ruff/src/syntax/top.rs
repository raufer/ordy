// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where the statements at the top of a text start: the first token of a
//! logical line written with no indentation, its decorators and its
//! clauses being the statement's own.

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
