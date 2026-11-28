// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the lines in hand feed on standard input, kept for the calls of
//! `gh` that read it, with a bound on how much of it they read.
//!
//! A line that is read, the command's own or a script given to a shell,
//! adds the texts that it feeds to those of the lines around it by a link
//! and never by a copy, so that a line of many scripts and many texts is
//! not read once for each pair of them. A call of `gh` that reads standard
//! input asks for every text ([`Feeds::read`]); the calls of one judgment
//! are given [`MOST`] characters between them, each text counted once for
//! each call that reads it, and a call that would read past that is told
//! so and is refused as unread. A line that an agent writes feeds a few
//! thousand characters to one call or to a handful.

use std::cell::Cell;

/// How many characters of what a line feeds the calls of `gh` of one
/// judgment read between them, each text counted as its bytes and one more.
pub(super) const MOST: usize = 1 << 20;

/// Holds the texts that one line feeds, those of the lines around it, and
/// how much the calls of the judgment have read.
pub(super) struct Feeds<'a> {
    /// Each text that this line feeds, whichever command it feeds.
    own: &'a [String],
    /// Those of the line that holds this one as a script.
    outer: Option<&'a Feeds<'a>>,
    /// How many characters the calls of `gh` have read so far.
    spent: &'a Cell<usize>,
}

impl<'a> Feeds<'a> {
    /// Returns the feeds around a command's own line: no text, and what
    /// was read kept in `spent`.
    pub(super) const fn outermost(spent: &'a Cell<usize>) -> Self {
        Self {
            own: &[],
            outer: None,
            spent,
        }
    }

    /// Returns these feeds with the texts of a line that they surround.
    pub(super) const fn around(&'a self, own: &'a [String]) -> Self {
        Self {
            own,
            outer: Some(self),
            spent: self.spent,
        }
    }

    /// Returns every text for one call that reads standard input, those of
    /// the outermost line first, or `None` where the calls of the judgment
    /// would then have read more than [`MOST`].
    pub(super) fn read(&self) -> Option<Vec<&'a str>> {
        if self.spent.get() > MOST {
            return None;
        }
        let mut lines = Vec::new();
        let mut next = Some(self);
        while let Some(feeds) = next {
            lines.push(feeds.own);
            next = feeds.outer;
        }
        let texts: Vec<&str> = lines
            .iter()
            .rev()
            .flat_map(|own| own.iter().map(String::as_str))
            .collect();
        let cost: usize = texts.iter().map(|text| text.len().saturating_add(1)).sum();
        let spent = self.spent.get().saturating_add(cost);
        self.spent.set(spent);
        (spent <= MOST).then_some(texts)
    }
}
