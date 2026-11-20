// SPDX-License-Identifier: MIT OR Apache-2.0
//! The lints on a hub's words, read from its `## Language`: `WORD-002` and `WORD-003`.
//!
//! [`owner`] is `WORD-003`, a word has one owner, and [`names`] is
//! `WORD-002`, a name under `## Language` is the code's. Both read what this
//! file reads of a hub: a `## Language` section says what its part owns in
//! one form, read from the section's blocks as they render
//! ([`blocks`](crate::stages::guides::markdown::blocks)):
//!
//! - a paragraph that is `Owns:` and nothing else, and directly after it a
//!   list, each item of which opens with the owned word in bold and a `:`
//!   after it; or
//! - a paragraph that is `Owns: no word.`, which owns nothing.
//!
//! A section may hold several such statements, one for each `###` block. Any
//! other paragraph that opens with `Owns`, an `Owns:` that no list follows,
//! an item that does not open with a bold word and a colon, a bold word that
//! holds a code span, and a section with no such statement at all are forms
//! that the lint cannot read: each is reported, never passed over. A word is
//! compared in small letters, with each run of white space as one space. No
//! plural, and no other form of a word, is brought back to it.

pub mod names;
pub mod owner;

use crate::stages::guides::markdown::blocks::{Block, Kind, SPAN};

/// The section that states a part's words.
pub const SECTION: &str = "Language";

/// What an `Owns` statement with a list is, whole.
const OWNS: &str = "Owns:";

/// What an `Owns` statement that owns nothing is, whole.
const NO_WORD: &str = "Owns: no word.";

/// What every `Owns` statement opens with.
const OPENS: &str = "Owns";

/// Names a form of `## Language` that the lints cannot read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unread {
    /// The section holds no `Owns` statement.
    NoStatement,
    /// A paragraph opens with `Owns` and is neither of the two forms.
    Statement,
    /// No list follows an `Owns:`.
    NoList,
    /// An item of the list does not open with a bold word and a `:`.
    Item,
}

/// Holds what a hub's `## Language` says, as the lints read it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Language {
    /// Each owned word, as it is compared, with its line.
    pub owned: Vec<(u32, String)>,
    /// Each form that cannot be read, with its line.
    pub unread: Vec<(u32, Unread)>,
    /// Each code span of the section, with its line.
    pub spans: Vec<(u32, String)>,
}

/// Returns `word` as it is compared: in small letters, each run of white
/// space one space.
#[must_use]
pub fn compared(word: &str) -> String {
    word.split_whitespace()
        .map(str::to_lowercase)
        .collect::<Vec<_>>()
        .join(" ")
}

/// Reads what the `## Language` of a hub says, from the hub's blocks; `None`
/// when the hub has no such section.
#[must_use]
pub fn read(blocks: &[Block]) -> Option<Language> {
    let heading = blocks
        .iter()
        .find(|block| block.kind == Kind::Heading(2) && block.text.trim() == SECTION)?;
    let mut language = Language::default();
    let mut stated = false;
    // The line of an `Owns:` whose list has not opened yet.
    let mut waits: Option<u32> = None;
    let mut listing = false;
    let inside = blocks
        .iter()
        .filter(|block| block.section == SECTION && block.kind != Kind::Heading(2));
    for block in inside {
        language.spans.extend(block.spans.iter().cloned());
        let item = block.kind == Kind::Item && block.depth == 1;
        if item && (listing || waits.is_some()) {
            (listing, waits) = (true, None);
            match owned(block) {
                Some(word) => language.owned.push((block.line, word)),
                None => language.unread.push((block.line, Unread::Item)),
            }
            continue;
        }
        if block.depth > 0 && listing {
            // What an item of the list holds beyond its first paragraph.
            continue;
        }
        listing = false;
        if let Some(line) = waits.take() {
            language.unread.push((line, Unread::NoList));
        }
        let text = block.text.trim();
        if block.kind != Kind::Paragraph || !text.starts_with(OPENS) {
            continue;
        }
        stated = true;
        if text == OWNS {
            waits = Some(block.line);
        } else if text != NO_WORD {
            language.unread.push((block.line, Unread::Statement));
        }
    }
    if let Some(line) = waits {
        language.unread.push((line, Unread::NoList));
    }
    if !stated {
        language.unread.push((heading.line, Unread::NoStatement));
    }
    Some(language)
}

/// The word that an item of an `Owns` list owns: the bold text it opens
/// with, when a `:` follows it and it holds no code span.
fn owned(item: &Block) -> Option<String> {
    let strong = item.strong.as_deref()?;
    let after = item.text.strip_prefix(strong)?;
    let word = compared(strong);
    (after.starts_with(':') && !strong.contains(SPAN) && !word.is_empty()).then_some(word)
}

#[cfg(test)]
mod tests;
