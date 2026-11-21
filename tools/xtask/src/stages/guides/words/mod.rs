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
//! holds a code span, a section with no such statement at all, and a list
//! that has an `Owns` list's form, each of its items opening with bold text
//! and a colon, under any other paragraph than `Owns:`, are forms that the
//! lint cannot read: each is reported. One form owns nothing by rule, and
//! is not reported: an item nested under an item of the list, which says
//! more of the word above it. A word is compared in small letters, with each
//! run of white space as one space. No plural, and no other form of a word,
//! is brought back to it.
//!
//! A code span of the section stands in a statement, which says what the
//! part does with the name ([`Stands`]): the paragraph that opens with
//! `Owns`, `Reads from`, `Translates at`, `Never says` or `Synonyms to
//! avoid`, and the list after it; under no statement, a span is read as the
//! part's own.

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
    /// A list has an `Owns` list's form, and the paragraph before it is not
    /// `Owns:`.
    List,
}

/// Names what the statement that a code span stands in says of a name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stands {
    /// Under `Owns`, or under no statement: a name of the part's own.
    Own,
    /// Under `Reads from` or `Translates at`: a name of another part.
    Elsewhere,
    /// Under `Never says` or `Synonyms to avoid`: a name that the part
    /// keeps out.
    KeptOut,
}

/// What a statement of another part's names opens with.
const ELSEWHERE: [&str; 2] = ["Reads from", "Translates at"];

/// What a statement of the names that the part keeps out opens with.
const KEPT_OUT: [&str; 2] = ["Never says", "Synonyms to avoid"];

/// Holds what a hub's `## Language` says, as the lints read it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Language {
    /// Each owned word, as it is compared, with its line.
    pub owned: Vec<(u32, String)>,
    /// Each form that cannot be read, with its line, in the order of the
    /// lines.
    pub unread: Vec<(u32, Unread)>,
    /// Each code span of the section, with its line and the statement it
    /// stands in.
    pub spans: Vec<(u32, Stands, String)>,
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
    let mut stands = Stands::Own;
    // A list under no `Owns:`: its first line, and whether each of its
    // items so far has the form of an owned one.
    let mut other: Option<(u32, bool)> = None;
    let inside = blocks
        .iter()
        .filter(|block| block.section == SECTION && block.kind != Kind::Heading(2));
    for block in inside {
        let text = block.text.trim();
        if block.depth == 0 {
            language.unread.extend(owning(other.take()));
            stands = stated_by(block, stands);
        }
        let spans = block.spans.iter();
        language
            .spans
            .extend(spans.map(|(line, span)| (*line, stands, span.clone())));
        let item = block.kind == Kind::Item && block.depth == 1;
        if item && (listing || waits.is_some()) {
            (listing, waits) = (true, None);
            match owned(block) {
                Some(word) => language.owned.push((block.line, word)),
                None => language.unread.push((block.line, Unread::Item)),
            }
            continue;
        }
        if block.depth > 0 {
            // What an item holds beyond its first paragraph, an item nested
            // under it too, owns nothing; an item of a list that no `Owns:`
            // opens is read for its form alone.
            if item {
                let so_far = other.is_none_or(|(_, all)| all);
                let line = other.map_or(block.line, |(line, _)| line);
                other = Some((line, so_far && opens_as_owned(block)));
            }
            continue;
        }
        listing = false;
        if let Some(line) = waits.take() {
            language.unread.push((line, Unread::NoList));
        }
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
    language.unread.extend(owning(other));
    if let Some(line) = waits {
        language.unread.push((line, Unread::NoList));
    }
    if !stated {
        language.unread.push((heading.line, Unread::NoStatement));
    }
    language.unread.sort_by_key(|(line, _)| *line);
    Some(language)
}

/// The form that a list under no `Owns:` is reported as, when each of its
/// items has the form of an owned one: at the list's first line.
fn owning(list: Option<(u32, bool)>) -> Option<(u32, Unread)> {
    list.filter(|(_, all)| *all)
        .map(|(line, _)| (line, Unread::List))
}

/// The statement that a block outside every list opens, or leaves in force:
/// a heading opens none, a paragraph the one that its first words name, and
/// any other block leaves `before` as it is.
fn stated_by(block: &Block, before: Stands) -> Stands {
    let text = block.text.trim();
    match block.kind {
        Kind::Paragraph if ELSEWHERE.iter().any(|opens| text.starts_with(opens)) => {
            Stands::Elsewhere
        }
        Kind::Paragraph if KEPT_OUT.iter().any(|opens| text.starts_with(opens)) => Stands::KeptOut,
        Kind::Paragraph | Kind::Heading(_) => Stands::Own,
        Kind::Item | Kind::Code | Kind::Front | Kind::Other => before,
    }
}

/// Whether an item has the form of an owned one: it opens with bold text,
/// and a `:` closes that text or follows it.
fn opens_as_owned(item: &Block) -> bool {
    item.strong.as_deref().is_some_and(|strong| {
        strong.trim_end().ends_with(':')
            || item
                .text
                .strip_prefix(strong)
                .is_some_and(|after| after.starts_with(':'))
    })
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
