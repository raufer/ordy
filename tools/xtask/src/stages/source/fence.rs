// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which fence of a doc is a doc test, by the words that the fence states:
//! rustdoc's own rule, ported from the release that the workspace pins,
//! 1.100.0 (`TagIterator` and `LangString::parse`, in
//! `src/librustdoc/html/markdown.rs`), as a stable compiler applies it.
//!
//! **The words.** rustdoc parts a fence's words at commas, spaces and tabs.
//! A word is bare, or stands in double quotes; a comment stands in round
//! brackets and is passed over; braces hold classes (`.name`) and pairs
//! (`key=value`), which say nothing about the language. A bare word that
//! runs into an opening brace is dropped, as rustdoc drops it. Words that
//! rustdoc reports as malformed, as an unclosed quote or brace is, make the
//! block no Rust.
//!
//! **The language.** A block is Rust until a word says otherwise, read in
//! their order ([`read`]):
//!
//! - `rust` marks it Rust, and `custom` makes it none, whatever else
//!   stands;
//! - `should_panic`, `no_run`, `ignore` and `ignore-<target>` mark it Rust
//!   when no word of another language stands before them, and take the
//!   mark back when one does;
//! - `test_harness`, `compile_fail` and `standalone_crate` mark it Rust
//!   when no word of another language stands before them, and never take
//!   the mark back;
//! - a word that opens with `edition`, and `rust` with an edition after
//!   it, as `rust2018` is, change nothing;
//! - any other word is a word of another language: the block is Rust only
//!   with the mark. An error code, as `E0133` is, is such a word to a
//!   stable compiler, and a word of Rust only to a nightly one, which the
//!   workspace does not run.
//!
//! **Compiled.** rustdoc compiles a block of Rust unless it ignores it on
//! every target: `ignore` with no `ignore-<target>` beside it, which
//! overrides it, or an `ignore-` that names nothing, which every target's
//! name holds ([`compiled`]). A block ignored on some targets is compiled
//! on the others, and is read.

use std::iter::Peekable;
use std::str::CharIndices;

/// What the words of a fence make of its block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Block {
    /// Whether rustdoc takes the block for Rust, and so lists it as a test.
    pub rust: bool,
    /// Whether rustdoc ignores the test on every target.
    pub ignored: bool,
}

/// Returns whether rustdoc compiles the block of a fence that states
/// `stated`: it takes the block for Rust, and does not ignore it on every
/// target.
#[must_use]
pub fn compiled(stated: &str) -> bool {
    let block = read(stated);
    block.rust && !block.ignored
}

/// Returns what rustdoc makes of the block of a fence that states `stated`.
#[must_use]
pub fn read(stated: &str) -> Block {
    let mut words = Words::new(stated);
    let (mut marked, mut other, mut custom) = (false, false, false);
    let (mut ignore, mut targets, mut nowhere) = (false, false, false);
    for word in words.by_ref() {
        match word {
            "should_panic" | "no_run" => marked = !other,
            "ignore" => {
                ignore = true;
                marked = !other;
            }
            "rust" => marked = true,
            "custom" => custom = true,
            "test_harness" | "compile_fail" | "standalone_crate" => marked = !other || marked,
            _ => {
                if let Some(target) = word.strip_prefix("ignore-") {
                    targets = true;
                    nowhere |= target.is_empty();
                    marked = !other;
                } else if !word.starts_with("edition") && !of_an_edition(word) {
                    other = true;
                }
            }
        }
    }
    Block {
        rust: !custom && (!other || marked) && !words.malformed,
        ignored: if targets { nowhere } else { ignore },
    }
}

/// Whether `word` is `rust` with an edition after it, which rustdoc reports
/// as an attribute it does not know and reads as no word of a language.
fn of_an_edition(word: &str) -> bool {
    word.strip_prefix("rust")
        .is_some_and(|edition| matches!(edition, "2015" | "2018" | "2021" | "2024" | "future"))
}

/// Whether rustdoc parts a fence's words at `letter`.
const fn parts(letter: char) -> bool {
    matches!(letter, ' ' | ',' | '\t')
}

/// Whether a bare word may open with `letter`.
const fn opens(letter: char) -> bool {
    matches!(letter, '_' | '-' | ':') || letter.is_ascii_alphanumeric()
}

/// Whether a bare word may hold `letter` after its first.
fn holds(letter: char) -> bool {
    opens(letter) || ".!#$%&*+/;<>?@^|~".contains(letter)
}

/// What one step of the reader found.
enum Step<'a> {
    /// A bare or quoted word.
    Word(&'a str),
    /// Nothing that says a language: the reader goes on.
    Passed,
    /// The words are malformed, or at their end.
    Stopped,
}

/// Reads the bare and quoted words of a fence, in their order, as rustdoc's
/// `TagIterator` gives them, and says whether the words were malformed.
struct Words<'a> {
    /// What is left to read, each letter with its place.
    rest: Peekable<CharIndices<'a>>,
    /// The fence's words, whole.
    stated: &'a str,
    /// Whether the reader stands inside braces.
    braced: bool,
    /// Whether rustdoc reports the words as malformed.
    malformed: bool,
}

impl<'a> Words<'a> {
    /// A reader at the first of the words that a fence states.
    fn new(stated: &'a str) -> Self {
        Self {
            rest: stated.char_indices().peekable(),
            stated,
            braced: false,
            malformed: false,
        }
    }

    /// Marks the words as malformed, and stops.
    fn refused(&mut self) -> Step<'a> {
        self.malformed = true;
        Step::Stopped
    }

    /// The text from `start` to `end`, which are places of letters.
    fn between(&self, start: usize, end: usize) -> &'a str {
        self.stated.get(start..end).unwrap_or_default()
    }

    /// Reads to the quote that closes the one at `start`, and returns where
    /// the quoted text starts and ends; none when no quote closes it.
    fn quoted(&mut self, start: usize) -> Option<(usize, usize)> {
        self.rest
            .by_ref()
            .find(|(_, letter)| *letter == '"')
            .map(|(end, _)| (start + 1, end))
    }

    /// Reads a bare word from `start`, and returns where it starts and
    /// ends; none when the words end with it, inside braces.
    fn bare(&mut self, start: usize) -> Option<(usize, usize)> {
        while let Some((at, letter)) = self.rest.peek().copied() {
            if !holds(letter) {
                return Some((start, at));
            }
            self.rest.next();
        }
        None
    }

    /// Whether what follows a class or a pair may follow it: a brace that
    /// closes, a place where words part, a comment, or the end, which the
    /// next step refuses.
    fn closed(&mut self) -> bool {
        self.rest
            .peek()
            .is_none_or(|(_, letter)| *letter == '}' || parts(*letter) || *letter == '(')
    }

    /// Reads a class, whose dot stands at `start`.
    fn class(&mut self, start: usize) -> Step<'a> {
        while self.rest.peek().is_some_and(|(_, letter)| holds(*letter)) {
            self.rest.next();
        }
        let end = self.rest.peek().map_or(self.stated.len(), |(at, _)| *at);
        if end == start + 1 || !self.closed() {
            return self.refused();
        }
        Step::Passed
    }

    /// Reads a pair, whose key opens with `first` at `start`.
    fn pair(&mut self, first: char, start: usize) -> Step<'a> {
        let key = if first == '"' {
            self.quoted(start)
        } else {
            self.bare(start)
        };
        if key.is_none_or(|(from, to)| from == to)
            || self.rest.next().is_none_or(|(_, letter)| letter != '=')
        {
            return self.refused();
        }
        let value = match self.rest.next() {
            Some((at, '"')) => self.quoted(at),
            Some((at, letter)) if holds(letter) => self.bare(at),
            Some(_) | None => None,
        };
        if value.is_none_or(|(from, to)| from == to) || !self.closed() {
            return self.refused();
        }
        Step::Passed
    }

    /// Reads one thing inside braces: the brace that closes them, a class
    /// or a pair.
    fn inside(&mut self) -> Step<'a> {
        match self.rest.next() {
            Some((_, '}')) => {
                self.braced = false;
                Step::Passed
            }
            Some((at, '.')) => self.class(at),
            Some((at, letter)) if letter == '"' || opens(letter) => self.pair(letter, at),
            Some(_) | None => self.refused(),
        }
    }

    /// Reads one thing outside braces, from `start`: a quoted word, a bare
    /// word, a comment, or the brace that opens a list.
    fn outside(&mut self, start: usize) -> Step<'a> {
        while let Some((at, letter)) = self.rest.next() {
            match letter {
                '"' => {
                    let Some((from, to)) = self.quoted(at).filter(|_| at == start) else {
                        return self.refused();
                    };
                    let followed = self
                        .rest
                        .peek()
                        .is_none_or(|(_, next)| *next == '{' || parts(*next) || *next == '(');
                    if !followed {
                        return self.refused();
                    }
                    return Step::Word(self.between(from, to));
                }
                '{' => {
                    self.braced = true;
                    return Step::Passed;
                }
                '(' => {
                    if !self.rest.by_ref().any(|(_, close)| close == ')') {
                        return self.refused();
                    }
                    return self.word_or_nothing(start, at);
                }
                _ if parts(letter) => return self.word_or_nothing(start, at),
                _ => {
                    let admitted = if at == start {
                        opens(letter)
                    } else {
                        holds(letter)
                    };
                    if !admitted {
                        return self.refused();
                    }
                }
            }
        }
        Step::Word(self.between(start, self.stated.len()))
    }

    /// The bare word from `start` to `end`, or nothing when no letter
    /// stands between the two.
    fn word_or_nothing(&self, start: usize, end: usize) -> Step<'a> {
        if start == end {
            Step::Passed
        } else {
            Step::Word(self.between(start, end))
        }
    }
}

impl<'a> Iterator for Words<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        while !self.malformed {
            while self.rest.peek().is_some_and(|(_, letter)| parts(*letter)) {
                self.rest.next();
            }
            let Some((start, _)) = self.rest.peek().copied() else {
                self.malformed = self.braced;
                return None;
            };
            let step = if self.braced {
                self.inside()
            } else {
                self.outside(start)
            };
            match step {
                Step::Word(word) => return Some(word),
                Step::Passed => {}
                Step::Stopped => return None,
            }
        }
        None
    }
}

#[cfg(test)]
mod tests;
