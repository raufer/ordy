// SPDX-License-Identifier: MIT OR Apache-2.0
//! How deep a text nests, counted from its tokens before the parser reads
//! it, so that neither the parser, nor the end of the tree that it builds,
//! nor the reading of that tree outruns its stack.
//!
//! The parser descends once for each block, each bracket and each operator
//! that takes what follows it, and a tree is as deep as the longest chain of
//! operators in one expression; so the count is an upper bound of both. Each
//! thing counts by what it costs the stack, in units of the lightest, an
//! operator. The depth at a token is the sum of:
//!
//! - two for each indented block around it, as the lexer counts them;
//! - while a bracket is open, two for each line inside it that is indented
//!   more than the one before, which the parser reads as a block where it
//!   takes the bracket for unclosed;
//! - three for each bracket open around it, and one for each f-string and
//!   each t-string open around it; four for a field open in such a string,
//!   whose fields stand side by side;
//! - at the level of the statement, and at that of each bracket open around
//!   it, one for each token written since the level's last comma that is
//!   neither a name, a number, a string, a constant nor a soft keyword: an
//!   operator, a colon, an opening bracket, a keyword of an expression; and
//!   two for `lambda`, and for a keyword that no expression continues past,
//!   `yield` among them.
//!
//! So a bracket inside a bracket counts four, and a call after a call one
//! once it is closed. A comma starts the count of its level again, since
//! what stands after it stands beside what stood before it, save where it
//! is taken into what is being read: between a `lambda` and its colon, and
//! after a keyword that no expression continues past. At the level of the
//! statement a semicolon and the end of the logical line start it again too.
//!
//! The bound is set for the stack: read without optimisation, the costliest
//! unit takes under 1.8 KiB of it, so a statement at the bound is read
//! within 1 MiB.

use ruff_python_ast::token::TokenKind;
use ruff_python_parser::{Mode, lexer::lex};

/// The deepest that a statement that the extractor reads may nest, in the
/// units that this file counts depth in: 96 brackets one inside the other,
/// 191 indented blocks, or 384 operators in one expression.
pub const DEPTH: u32 = 384;

/// What an indented block counts, and a line inside a bracket that is
/// indented more than the one before it.
const BLOCK: usize = 2;

/// What a bracket counts while it is open, beside the one that it counts
/// where it is written.
const BRACKET: usize = 3;

/// What an f-string or a t-string counts while it is open.
const TEXT: usize = 1;

/// What `lambda` counts, and a keyword that no expression continues past.
const KEYWORD: usize = 2;

/// One level of nesting: the statement's own, or that of an open bracket,
/// f-string or t-string.
#[derive(Default)]
struct Level {
    /// The tokens counted at this level since its last comma.
    run: usize,
    /// How many `lambda` at this level wait for their colon.
    lambdas: usize,
    /// Whether a comma at this level no longer starts its count again.
    held: bool,
    /// What the level counts for itself while it is open: [`BRACKET`] for
    /// a bracket, one more for a field of an f-string or a t-string,
    /// [`TEXT`] for such a string, and nothing for the statement's own
    /// level.
    own: usize,
    /// Whether the level is an f-string's or a t-string's: its fields stand
    /// side by side, so an opening bracket counts nothing in its run.
    text: bool,
}

impl Level {
    /// Returns a level of a bracket that counts `own` for itself while it
    /// is open.
    fn of(own: usize) -> Self {
        Self {
            own,
            ..Self::default()
        }
    }
}

/// The nesting at one token of a text.
struct Nesting {
    /// The indented blocks around the token.
    blocks: usize,
    /// The widths of the lines inside the open brackets that are each
    /// indented more than the one before.
    inside: Vec<usize>,
    /// The levels, the statement's first.
    levels: Vec<Level>,
    /// The sum of what every level counts: its run, and its own.
    counted: usize,
}

impl Nesting {
    /// Returns the nesting of the start of a file.
    fn new() -> Self {
        Self {
            blocks: 0,
            inside: Vec::new(),
            levels: vec![Level::default()],
            counted: 0,
        }
    }

    /// Returns the depth at the token read last.
    fn depth(&self) -> usize {
        BLOCK * (self.blocks + self.inside.len()) + self.counted
    }

    /// Counts `units` for a token at the innermost level.
    fn count(&mut self, units: usize) {
        if let Some(level) = self.levels.last_mut() {
            level.run += units;
            self.counted += units;
        }
    }

    /// Starts the count of the innermost level again.
    fn again(&mut self) {
        if let Some(level) = self.levels.last_mut() {
            self.counted -= level.run;
            *level = Level {
                own: level.own,
                text: level.text,
                ..Level::default()
            };
        }
    }

    /// Opens the level of a bracket: one in the run of the level around
    /// it, and [`BRACKET`] while it is open; or, for a field of an f-string
    /// or a t-string, both while it is open and nothing in the run.
    fn bracket(&mut self) {
        let field = self.levels.last().is_some_and(|level| level.text);
        if field {
            self.open(Level::of(BRACKET + 1));
        } else {
            self.count(1);
            self.open(Level::of(BRACKET));
        }
    }

    /// Opens the level of an f-string or a t-string, which counts [`TEXT`]
    /// while it is open.
    fn text(&mut self) {
        self.open(Level {
            text: true,
            ..Level::of(TEXT)
        });
    }

    /// Opens `level`, which counts what it counts for itself.
    fn open(&mut self, level: Level) {
        self.counted += level.own;
        self.levels.push(level);
    }

    /// Closes the innermost level, if a bracket or a string is open.
    fn close(&mut self) {
        if self.levels.len() > 1
            && let Some(level) = self.levels.pop()
        {
            self.counted -= level.run + level.own;
        }
        if self.levels.len() == 1 {
            self.inside.clear();
        }
    }

    /// Ends the logical line: no bracket is open after it, and the count of
    /// the statement's level starts again.
    fn line(&mut self) {
        self.levels.clear();
        self.levels.push(Level::default());
        self.inside.clear();
        self.counted = 0;
    }

    /// Takes a comma at the innermost level.
    fn comma(&mut self) {
        let taken = self
            .levels
            .last()
            .is_some_and(|level| level.held || level.lambdas > 0);
        if taken {
            self.count(1);
        } else {
            self.again();
        }
    }

    /// Takes the first token of a line that starts `width` bytes in, while
    /// a bracket is open.
    fn indented(&mut self, width: usize) {
        if self.levels.len() == 1 {
            return;
        }
        while self.inside.last().is_some_and(|last| *last > width) {
            self.inside.pop();
        }
        if self.inside.last().copied().unwrap_or_default() < width {
            self.inside.push(width);
        }
    }

    /// Takes a token of `kind`.
    fn take(&mut self, kind: TokenKind) {
        match weight(kind) {
            Weight::Nothing => {}
            Weight::Block => self.blocks += 1,
            Weight::Unblock => self.blocks = self.blocks.saturating_sub(1),
            Weight::Line => self.line(),
            Weight::Open => self.bracket(),
            Weight::Text => self.text(),
            Weight::Close => self.close(),
            Weight::Comma => self.comma(),
            Weight::Semicolon if self.levels.len() == 1 => self.again(),
            Weight::Lambda => {
                if let Some(level) = self.levels.last_mut() {
                    level.lambdas += 1;
                }
                self.count(KEYWORD);
            }
            Weight::Colon => {
                if let Some(level) = self.levels.last_mut() {
                    level.lambdas = level.lambdas.saturating_sub(1);
                }
                self.count(1);
            }
            Weight::Held => {
                if let Some(level) = self.levels.last_mut() {
                    level.held = true;
                }
                self.count(KEYWORD);
            }
            Weight::Semicolon | Weight::One => self.count(1),
        }
    }
}

/// What a token is to the count.
enum Weight {
    /// A name, a number, a string, a constant, a soft keyword, a comment or
    /// a line end inside a bracket: it adds no depth.
    Nothing,
    /// An indent.
    Block,
    /// A dedent.
    Unblock,
    /// The end of a logical line.
    Line,
    /// An opening bracket: a level of its own, which counts [`BRACKET`]
    /// for itself while it is open, and one in the run of the level around
    /// it, or for itself where that level is an f-string's or a t-string's.
    Open,
    /// The start of an f-string or a t-string: a level that counts [`TEXT`]
    /// for itself while it is open, and nothing in the run of the level
    /// around it, where strings side by side are one string.
    Text,
    /// A closing bracket, or the end of an f-string or a t-string.
    Close,
    /// A comma.
    Comma,
    /// A semicolon.
    Semicolon,
    /// `lambda`, [`KEYWORD`] in the run of its level, whose commas are its
    /// own up to its colon.
    Lambda,
    /// A colon.
    Colon,
    /// A keyword that no expression continues past, `yield` among them:
    /// [`KEYWORD`] in the run of its level, where a comma after it may be
    /// taken into what it opens.
    Held,
    /// Any other token: an operator, or a keyword of an expression.
    One,
}

/// Returns what a token of `kind` is to the count: every kind that the
/// lexer gives is named, so that a kind that another version of the parser
/// adds stops the build here, where its weight is chosen.
#[expect(
    clippy::too_many_lines,
    reason = "one line for each of the lexer's kinds of token, matched in full: the table is as long as the kinds are many"
)]
const fn weight(kind: TokenKind) -> Weight {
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
        | T::True
        | T::False
        | T::None
        | T::Ellipsis
        | T::EndOfFile
        | T::Case
        | T::Lazy
        | T::Match
        | T::Type => Weight::Nothing,
        T::Indent => Weight::Block,
        T::Dedent => Weight::Unblock,
        T::Newline => Weight::Line,
        T::Lpar | T::Lsqb | T::Lbrace => Weight::Open,
        T::FStringStart | T::TStringStart => Weight::Text,
        T::Rpar | T::Rsqb | T::Rbrace | T::FStringEnd | T::TStringEnd => Weight::Close,
        T::Comma => Weight::Comma,
        T::Semi => Weight::Semicolon,
        T::Lambda => Weight::Lambda,
        T::Colon => Weight::Colon,
        T::Assert
        | T::Break
        | T::Class
        | T::Continue
        | T::Def
        | T::Del
        | T::Elif
        | T::Except
        | T::Finally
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
        | T::Yield => Weight::Held,
        T::And
        | T::As
        | T::Async
        | T::Await
        | T::Else
        | T::For
        | T::If
        | T::In
        | T::Is
        | T::Not
        | T::Or
        | T::IpyEscapeCommand
        | T::Unknown
        | T::Question
        | T::Exclamation
        | T::Plus
        | T::Minus
        | T::Star
        | T::Slash
        | T::Vbar
        | T::Amper
        | T::Less
        | T::Greater
        | T::Equal
        | T::Dot
        | T::Percent
        | T::EqEqual
        | T::NotEqual
        | T::LessEqual
        | T::GreaterEqual
        | T::Tilde
        | T::CircumFlex
        | T::LeftShift
        | T::RightShift
        | T::DoubleStar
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
        | T::DoubleSlash
        | T::DoubleSlashEqual
        | T::ColonEqual
        | T::At
        | T::AtEqual
        | T::Rarrow => Weight::One,
    }
}

/// Where the statements at the top of a text start, as its tokens pass.
struct Statements {
    /// Where the statement at the top that holds the token read last starts.
    start: usize,
    /// Whether the next token starts a logical line.
    fresh: bool,
    /// Whether the line at the top read last opens with `@`: the lines
    /// after a decorator, down to its `def` or its `class`, are its
    /// statement's.
    decorated: bool,
}

impl Statements {
    /// Takes a token of `kind` that starts at `offset`, under `blocks`
    /// indented blocks.
    fn take(&mut self, kind: TokenKind, offset: usize, blocks: usize) {
        if matches!(kind, TokenKind::Newline) {
            self.fresh = true;
            return;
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
            return;
        }
        self.fresh = false;
        if blocks > 0 {
            return;
        }
        // A clause of the statement before it starts at the top too.
        let clause = matches!(
            kind,
            TokenKind::Elif | TokenKind::Else | TokenKind::Except | TokenKind::Finally
        );
        if !self.decorated && !clause {
            self.start = offset;
        }
        self.decorated = matches!(kind, TokenKind::At);
    }
}

/// Returns where the first statement at the top of `text` that nests deeper
/// than [`DEPTH`] starts, and nothing where no statement does: the text
/// before that offset is whole statements, none deeper than the bound.
pub(crate) fn too_deep(text: &str) -> Option<usize> {
    let bound = usize::try_from(DEPTH).unwrap_or(usize::MAX);
    let mut lexer = lex(text, Mode::Module);
    let mut nesting = Nesting::new();
    let mut statements = Statements {
        start: 0,
        fresh: true,
        decorated: false,
    };
    // Where the line that the lexer reads starts, and whether a token of it
    // was read: a line end inside a bracket is a token of its own, and a
    // line end inside a string is none, so a line that opens inside a
    // string has no indentation.
    let (mut line, mut opened) = (0, true);
    loop {
        let kind = lexer.next_token();
        let range = lexer.current_range();
        let offset = range.start().to_usize();
        if matches!(kind, TokenKind::EndOfFile) {
            return None;
        }
        statements.take(kind, offset, nesting.blocks);
        if matches!(kind, TokenKind::Newline | TokenKind::NonLogicalNewline) {
            line = range.end().to_usize();
            opened = false;
        } else if !opened && !matches!(kind, TokenKind::Comment) {
            opened = true;
            nesting.indented(offset.saturating_sub(line));
        }
        nesting.take(kind);
        if nesting.depth() > bound {
            return Some(statements.start);
        }
    }
}
