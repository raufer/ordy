// SPDX-License-Identifier: MIT OR Apache-2.0
//! How deep a text nests, counted before the parser reads it, so that
//! neither the parser, nor the end of the tree that it builds, nor the
//! reading of that tree outruns the stack that the reading is given.
//!
//! The count is made in units, each the stack that the cheapest step of
//! nesting takes without optimisation, and it is an upper bound of what the
//! parser does with the text, in two ways.
//!
//! **While the text is well formed,** which its tokens alone show, the count
//! is exact: the depth at a token is the sum of
//!
//! - two for each indentation that a line of the statement at the top of
//!   the file is written with, the file's own first line among them, each
//!   counted once, whatever bracket or block the line stands in: the lexer
//!   opens a block only for an indentation deeper than every one open, so
//!   the blocks open at a line are never more than the indentations seen,
//!   however the parser reads the lines;
//! - four for each bracket open around the token, five for each field of an
//!   f-string or a t-string, and one for each bracket closed since the last
//!   comma of its level, which a call of a call still stands on;
//! - at the level of the statement and of each bracket, since the level's
//!   last comma: one for each operator that takes an operand, for `if`, for
//!   `not` and for `await`; two for `async`; three for `lambda` and for
//!   `yield`.
//!
//! What the parser reads in a loop weighs nothing: a comma, `=`, `or`,
//! `and`, a comparison, the names of an import and the dots of their
//! modules' names, where `dotted.rs` says that the parser reads them so,
//! the clauses of an `if`. A comma starts the count of its level again,
//! since what follows it stands beside what came before, save after a
//! `yield`, whose value it belongs to, and between a `lambda` and its
//! colon.
//!
//! Three forms that the parser reads in a loop weigh one each, since the
//! same tokens nest where the parser reads a text with a syntax error, and
//! the tokens alone do not tell the two readings apart: `|` between the
//! alternatives of a `case` pattern, which outside a `match` block is an
//! operator after the name `case`; the `not` of `not in` and of `is not`,
//! which is the operator `not` where what stands before it is no operand
//! of a comparison, as a parameter of a `lambda` or the target of a `for`
//! is not; and a dot of an import statement that does not start its line,
//! where `import` or `from` may be read as a name and the dots after it as
//! attributes.
//!
//! **Where the text is not well formed,** the parser recovers in ways that
//! no count of tokens follows: it may skip a closing bracket, read the
//! lines inside an open bracket as statements, or read the rest of a string
//! as code. So from the statement at the top of the file that holds the
//! first such place, nothing is taken as closed: each character that could
//! open or continue a nesting weighs what it could weigh, strings and
//! comments among them, to the end of the file; and so does each word that
//! could, a word written against a number too, which the lexer reads apart
//! from it. The text is not well formed
//! where a bracket closes another kind or none, a statement ends with a
//! bracket or a `lambda`'s parameters open, a string or an f-string is not
//! closed, or the lexer refuses a token.
//!
//! A statement at the top whose count passes the bound is left out, from
//! its start to the start of the next statement at the top, and the count
//! starts again there: every statement read is within the bound. From the
//! statement that holds the first place that is not well formed, the rest
//! of the file is one statement, since nothing there is taken as closed;
//! it is left out where it could pass the bound, or where it already has.

use std::collections::BTreeSet;
use std::ops::Range;

use ruff_python_ast::StringFlags;
use ruff_python_ast::token::TokenKind;
use ruff_python_parser::{Mode, lexer::lex};

use super::dotted::Dotted;
use super::top::Statements;
use super::weight::{BLOCK, BRACKET, KEYWORD, Kind, TEXT, Weight, character, weight, word};

/// The deepest that a statement that the extractor reads may nest, in the
/// units that this file counts depth in: 1,024 brackets one inside the
/// other, 2,047 indentations, or 4,096 operators in one expression.
pub const DEPTH: u32 = 4_096;

/// One level of nesting.
struct Level {
    /// What opened it.
    kind: Kind,
    /// What the level counts for itself while it is open.
    own: usize,
    /// What is counted at this level since its last comma.
    run: usize,
    /// How many `lambda` at this level wait for their colon.
    lambdas: usize,
    /// Whether a `yield` at this level takes the commas after it.
    held: bool,
}

impl Level {
    /// Returns a level of `kind` that counts `own` for itself.
    const fn of(kind: Kind, own: usize) -> Self {
        Self {
            kind,
            own,
            run: 0,
            lambdas: 0,
            held: false,
        }
    }
}

/// Whether the next token starts a statement.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Start {
    /// It does: the token before it ended a statement.
    Statement,
    /// It does after `lazy`, which started one.
    Lazy,
    /// It does not.
    Within,
}

/// The nesting at one token of a well-formed text.
struct Nesting<'a> {
    /// The levels, the statement's first.
    levels: Vec<Level>,
    /// The sum of what every level counts: its run, and its own.
    counted: usize,
    /// Each indentation that a line of the statement at the top is written
    /// with, as its bytes.
    indentations: BTreeSet<&'a str>,
    /// Whether the next token starts a statement.
    start: Start,
    /// Where the import statement being read stands, while each of its
    /// tokens is where the grammar of an import puts it.
    dotted: Option<Dotted>,
}

impl<'a> Nesting<'a> {
    /// Returns the nesting before a statement at the top, whose first line
    /// is written with `first`, an indentation or none.
    fn new(first: &'a str) -> Self {
        let mut indentations = BTreeSet::new();
        if !first.is_empty() {
            indentations.insert(first);
        }
        Self {
            levels: vec![Level::of(Kind::Statement, 0)],
            counted: 0,
            indentations,
            start: Start::Statement,
            dotted: None,
        }
    }
}

impl Nesting<'_> {
    /// Takes a token of `kind` into the import statement that it may stand
    /// in, as `dotted.rs` reads one, and returns whether it is a dot that
    /// the parser reads in a loop. A comment, a line end inside brackets
    /// and an indentation's token change nothing.
    fn dotted(&mut self, kind: TokenKind) -> bool {
        let silent = matches!(
            kind,
            TokenKind::Comment
                | TokenKind::NonLogicalNewline
                | TokenKind::Indent
                | TokenKind::Dedent
        );
        if silent {
            return false;
        }
        let opens = self.start != Start::Within;
        self.dotted = if opens && matches!(kind, TokenKind::Import) {
            Some(Dotted::Module)
        } else if opens && matches!(kind, TokenKind::From) {
            Some(Dotted::Level)
        } else {
            self.dotted.and_then(|dotted| dotted.next(kind))
        };
        self.start = if self.start == Start::Statement && matches!(kind, TokenKind::Lazy) {
            Start::Lazy
        } else {
            Start::Within
        };
        matches!(kind, TokenKind::Dot) && self.dotted.is_some()
    }

    /// Returns the depth at the token read last.
    fn depth(&self) -> usize {
        BLOCK * self.indentations.len() + self.counted
    }

    /// Counts `units` in the run of the innermost level.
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
            level.run = 0;
            level.held = false;
        }
    }

    /// Opens a level of `kind`: a field where it opens in an f-string or a
    /// t-string, which counts all of its weight while it is open, since
    /// fields stand side by side; and a bracket otherwise, which counts one
    /// in the run of the level around it for good.
    fn open(&mut self, kind: Kind) {
        let field = self
            .levels
            .last()
            .is_some_and(|level| level.kind == Kind::Text);
        let own = if kind == Kind::Text {
            TEXT
        } else if field {
            BRACKET + 1
        } else {
            self.count(1);
            BRACKET
        };
        self.counted += own;
        self.levels.push(Level::of(kind, own));
    }

    /// Closes the innermost level where `kind` opened it and no `lambda` of
    /// it waits for its colon, and returns whether it did.
    fn close(&mut self, kind: Kind) -> bool {
        let closes = self
            .levels
            .last()
            .is_some_and(|level| level.kind == kind && level.lambdas == 0);
        if closes && let Some(level) = self.levels.pop() {
            self.counted -= level.run + level.own;
        }
        closes
    }

    /// Returns whether the statement's level is the only one open, with no
    /// `lambda` waiting for its colon: whether a statement may end here.
    fn closed(&self) -> bool {
        self.levels.len() == 1 && self.levels.iter().all(|level| level.lambdas == 0)
    }

    /// Takes a token of `kind`, and returns whether the text is still well
    /// formed.
    fn take(&mut self, kind: TokenKind) -> bool {
        if self.dotted(kind) {
            return true;
        }
        match weight(kind) {
            Weight::Nothing => {}
            Weight::Count(units) => self.count(units),
            Weight::Open(kind) => self.open(kind),
            Weight::Close(kind) => return self.close(kind),
            Weight::Comma => {
                let taken = self
                    .levels
                    .last()
                    .is_some_and(|level| level.held || level.lambdas > 0);
                if !taken {
                    self.again();
                }
            }
            Weight::Semicolon => {
                if self.closed() {
                    self.again();
                    self.start = Start::Statement;
                }
            }
            Weight::Line => {
                if !self.closed() {
                    return false;
                }
                self.again();
                self.start = Start::Statement;
            }
            Weight::Lambda => {
                self.count(KEYWORD);
                if let Some(level) = self.levels.last_mut() {
                    level.lambdas += 1;
                }
            }
            Weight::Colon => {
                if let Some(level) = self.levels.last_mut() {
                    level.lambdas = level.lambdas.saturating_sub(1);
                }
            }
            Weight::Yield => {
                self.count(KEYWORD);
                if let Some(level) = self.levels.last_mut() {
                    level.held = true;
                }
            }
            Weight::Refused => return false,
        }
        true
    }
}

/// Returns the indentation that the line starting at `start` is written
/// with, as its bytes: the spaces, the tabs and the form feeds that open
/// it, with each backslash that continues it on the next line. The lexer
/// reads a line's indentation from these bytes and from nothing else.
fn indentation(text: &str, start: usize) -> &str {
    let bytes = text.as_bytes();
    let mut end = start;
    loop {
        match bytes.get(end) {
            Some(b' ' | b'\t' | b'\x0c') => end += 1,
            Some(b'\\') => match (bytes.get(end + 1), bytes.get(end + 2)) {
                (Some(b'\r'), Some(b'\n')) => end += 3,
                (Some(b'\n' | b'\r'), _) => end += 2,
                (Some(_) | None, _) => break,
            },
            Some(_) | None => break,
        }
    }
    text.get(start..end).unwrap_or_default()
}

/// Returns where the first line of `text` starts: after its byte order
/// mark, where it opens with one.
fn first_line(text: &str) -> usize {
    if text.starts_with('\u{feff}') { 3 } else { 0 }
}

/// Returns whether `text`, which is not well formed, could nest deeper than
/// `bound` under any reading of it: with nothing taken as closed, each
/// character and each run of letters and digits weighing what it could,
/// and each indentation of a line counted once, that of its first line
/// among them. A line end inside an indentation follows a backslash that
/// continues the line, in every reading, so it starts no line: the
/// indentation is read once, and the text in one pass.
fn heavy(text: &str, bound: usize) -> bool {
    let bytes = text.as_bytes();
    let mut indentations: BTreeSet<&str> = BTreeSet::new();
    let lead = first_line(text);
    let first = indentation(text, lead);
    if !first.is_empty() {
        indentations.insert(first);
    }
    let mut read_to = lead + first.len();
    let (mut counted, mut opened) = (0_usize, None);
    for (at, byte) in bytes.iter().enumerate() {
        if byte.is_ascii_alphanumeric() || *byte == b'_' {
            opened.get_or_insert(at);
            continue;
        }
        if let Some(start) = opened.take() {
            counted += word(bytes.get(start..at).unwrap_or_default());
        }
        counted += character(*byte);
        if matches!(byte, b'\n' | b'\r') && at >= read_to {
            let written = indentation(text, at + 1);
            read_to = at + 1 + written.len();
            if !written.is_empty() {
                indentations.insert(written);
            }
        }
        if BLOCK * indentations.len() + counted > bound {
            return true;
        }
    }
    let last = opened.map_or(0, |start| word(bytes.get(start..).unwrap_or_default()));
    BLOCK * indentations.len() + counted + last > bound
}

/// Returns whether the line that starts at `start` is written with an
/// indentation, as [`indentation`] reads one, from its first bytes alone.
fn indented(text: &str, start: usize) -> bool {
    let bytes = text.as_bytes();
    match bytes.get(start) {
        Some(b' ' | b'\t' | b'\x0c') => true,
        Some(b'\\') => matches!(bytes.get(start + 1), Some(b'\n' | b'\r')),
        Some(_) | None => false,
    }
}

/// Returns whether no line that starts in `text` after `from` could start a
/// statement at the top: each is blank or written with an indentation, so
/// that a statement read at `from` runs to the end. Each
/// kind of line end is looked for from where the last one was found, so
/// that the text is passed once.
fn runs_to_the_end(text: &str, from: usize) -> bool {
    let bytes = text.as_bytes();
    let find = |end: char, at: usize| {
        text.get(at..)
            .and_then(|rest| rest.find(end))
            .map(|found| at + found)
    };
    let (mut feed, mut carriage) = (find('\n', from), find('\r', from));
    loop {
        let end = match (feed, carriage) {
            (Some(feed), Some(carriage)) => feed.min(carriage),
            (Some(end), None) | (None, Some(end)) => end,
            (None, None) => return true,
        };
        let start = end + 1;
        if feed == Some(end) {
            feed = find('\n', start);
        }
        if carriage == Some(end) {
            carriage = find('\r', start);
        }
        let blank = matches!(bytes.get(start), None | Some(b'\n' | b'\r'));
        if !blank && !indented(text, start) {
            return false;
        }
    }
}

/// Returns the place in `text` of each statement at the top that could nest
/// deeper than [`DEPTH`], in the order of the text: from its start to the
/// start of the next statement at the top, or to the end of the text. What
/// stands outside them is whole statements, none deeper than the bound. A
/// statement past the bound is followed for where it ends alone, its count
/// done; from a string left open in it, it runs to the end of the text.
pub(crate) fn too_deep(text: &str) -> Vec<Range<usize>> {
    let bound = usize::try_from(DEPTH).unwrap_or(usize::MAX);
    let mut lexer = lex(text, Mode::Module);
    let lead = first_line(text);
    let mut nesting = Nesting::new(indentation(text, lead));
    let mut statements = Statements {
        start: 0,
        fresh: true,
        decorated: false,
    };
    // Where the line that the lexer reads starts, where the line is written
    // with no indentation: after a byte order mark, for the first, whose
    // first token stands past that place where the line is indented; and
    // the lexer opens a block for that indentation, as for any other.
    let mut top = Some(lead);
    // The statements left out so far, and whether the one being read is.
    let (mut caps, mut over) = (Vec::new(), false);
    loop {
        let kind = lexer.next_token();
        let range = lexer.current_range();
        let offset = range.start().to_usize();
        let unclosed = matches!(kind, TokenKind::String) && lexer.current_flags().is_unclosed();
        let ends = matches!(kind, TokenKind::EndOfFile);
        let open = !over && ends && !nesting.closed();
        if unclosed || open || (over && ends) {
            let rest = text.get(statements.start..).unwrap_or_default();
            if over || heavy(rest, bound) {
                caps.push(statements.start..text.len());
            }
            return caps;
        }
        if ends {
            return caps;
        }
        let before = statements.start;
        if statements.take(kind, offset, top) {
            nesting.indentations.clear();
            if over {
                caps.push(before..offset);
                nesting = Nesting::new("");
                over = false;
            }
        }
        if matches!(kind, TokenKind::Newline | TokenKind::NonLogicalNewline) {
            let line = range.end().to_usize();
            if over {
                top = (!indented(text, line)).then_some(line);
                continue;
            }
            let written = indentation(text, line);
            top = written.is_empty().then_some(line);
            if !written.is_empty() {
                nesting.indentations.insert(written);
            }
        }
        if over {
            continue;
        }
        if !nesting.take(kind) {
            let rest = text.get(statements.start..).unwrap_or_default();
            if heavy(rest, bound) {
                caps.push(statements.start..text.len());
            }
            return caps;
        }
        over = nesting.depth() > bound;
        if over && runs_to_the_end(text, offset) {
            caps.push(statements.start..text.len());
            return caps;
        }
    }
}
