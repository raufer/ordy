// SPDX-License-Identifier: MIT OR Apache-2.0
//! The blocks of a guide as it renders, in order: each heading, paragraph,
//! list item, code block and front matter, with its line, the section it
//! stands under, its text, its code spans, and the bold text it opens with.
//!
//! A block's text is what a reader sees of it: a line break inside a
//! paragraph is one space, a code span is one [`SPAN`], so that the words on
//! either side of it never join, and raw HTML is left out, a block of it
//! and a tag inside a line alike. A code block and the front matter keep
//! their lines as they are written, and a fenced code block the language
//! that it states. The section of a block is the title of the second-level
//! heading above it, whole, and none before the first or after a
//! first-level heading. A list item's text is its first paragraph; what
//! follows in the item is a block of its own.

use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};

use super::{Lines, depth};

/// What stands in a block's text where a code span stood.
pub const SPAN: char = '\u{fffc}';

/// Names what a block is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A heading, with its level.
    Heading(usize),
    /// A paragraph outside a list item's first.
    Paragraph,
    /// A list item: its first paragraph.
    Item,
    /// A code block, fenced or indented.
    Code,
    /// A block of front matter, between two `---` lines.
    Front,
    /// Text that stands in no block of the kinds above.
    Other,
}

/// Holds one block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    /// What it is.
    pub kind: Kind,
    /// The line it opens on, counted from 1.
    pub line: u32,
    /// The title of the second-level heading it stands under; empty when it
    /// stands under none.
    pub section: String,
    /// How many lists it stands in.
    pub depth: usize,
    /// Its text, as it renders.
    pub text: String,
    /// Where each piece of the text starts, with its line.
    pub pieces: Vec<(usize, u32)>,
    /// Each code span, with its line.
    pub spans: Vec<(u32, String)>,
    /// The bold text that the block opens with, when it opens with one.
    pub strong: Option<String>,
    /// The language that a fenced code block states: the first word after
    /// its fence, in small letters, without the `{.` and `}` of pandoc's
    /// form. Empty for a fence that states none, for
    /// an indented code block, and for a block that is no code.
    pub language: String,
}

impl Block {
    /// Returns the line of the byte `at` of the text.
    #[must_use]
    pub fn line_at(&self, at: usize) -> u32 {
        let Some((start, line)) = self.pieces.iter().rev().find(|(start, _)| *start <= at) else {
            return self.line;
        };
        let breaks = self
            .text
            .get(*start..at)
            .map_or(0, |held| held.matches('\n').count());
        line.saturating_add(u32::try_from(breaks).unwrap_or(u32::MAX))
    }

    /// Returns each line of the text with its line number: the lines of a
    /// code block, as they are written.
    #[must_use]
    pub fn lines(&self) -> Vec<(u32, &str)> {
        let mut at = 0;
        let mut found = Vec::new();
        for line in self.text.split_inclusive('\n') {
            found.push((self.line_at(at), line.trim_end_matches(['\n', '\r'])));
            at += line.len();
        }
        found
    }
}

/// Reads the blocks of `text`, with the parser's `options`.
#[must_use]
pub fn read(text: &str, options: Options) -> Vec<Block> {
    let lines = Lines::of(text);
    let mut reader = Reader::default();
    for (event, range) in Parser::new_ext(text, options).into_offset_iter() {
        reader.take(event, lines.number(range.start));
    }
    reader.close();
    reader.blocks
}

/// Holds a guide while its blocks are read.
#[derive(Default)]
struct Reader {
    /// The blocks that are closed.
    blocks: Vec<Block>,
    /// The block that is open.
    open: Option<Block>,
    /// The title of the second-level heading that is in force.
    section: String,
    /// How many lists are open.
    lists: usize,
    /// Whether the bold text that opens the block is being read.
    bold: bool,
}

impl Reader {
    /// Takes one event of the parser, which starts on `line`.
    fn take(&mut self, event: Event<'_>, line: u32) {
        match event {
            Event::Start(tag) => self.start(&tag, line),
            Event::End(tag) => self.end(tag),
            Event::Text(words) => {
                let bold = self.bold;
                let block = self.block(line);
                block.pieces.push((block.text.len(), line));
                block.text.push_str(&words);
                if let (true, Some(strong)) = (bold, &mut block.strong) {
                    strong.push_str(&words);
                }
            }
            Event::Code(span) => {
                let bold = self.bold;
                let block = self.block(line);
                block.pieces.push((block.text.len(), line));
                block.text.push(SPAN);
                if let (true, Some(strong)) = (bold, &mut block.strong) {
                    strong.push(SPAN);
                }
                block.spans.push((line, span.into_string()));
            }
            Event::SoftBreak | Event::HardBreak => {
                if let Some(block) = &mut self.open {
                    block.text.push(' ');
                }
            }
            Event::Html(_)
            | Event::InlineHtml(_)
            | Event::InlineMath(_)
            | Event::DisplayMath(_)
            | Event::FootnoteReference(_)
            | Event::Rule
            | Event::TaskListMarker(_) => {}
        }
    }

    /// Takes the start of `tag`, on `line`.
    fn start(&mut self, tag: &Tag<'_>, line: u32) {
        if let Tag::Heading { level, .. } = tag {
            self.begin(Kind::Heading(depth(*level)), line);
        } else if matches!(tag, Tag::Paragraph) {
            let first_of_item = self.open.as_ref().is_some_and(|block| {
                block.kind == Kind::Item && block.text.is_empty() && block.strong.is_none()
            });
            if !first_of_item {
                self.begin(Kind::Paragraph, line);
            }
        } else if matches!(tag, Tag::Item) {
            self.begin(Kind::Item, line);
        } else if matches!(tag, Tag::List(_)) {
            self.close();
            self.lists += 1;
        } else if let Tag::CodeBlock(kind) = tag {
            self.begin(Kind::Code, line);
            if let (CodeBlockKind::Fenced(info), Some(block)) = (kind, &mut self.open) {
                block.language = stated(info);
            }
        } else if matches!(tag, Tag::MetadataBlock(_)) {
            self.begin(Kind::Front, line);
        } else if matches!(tag, Tag::Strong) {
            if let Some(block) = &mut self.open
                && block.text.is_empty()
                && block.strong.is_none()
            {
                block.strong = Some(String::new());
                self.bold = true;
            }
        } else if !inline(tag) {
            self.close();
        }
    }

    /// Takes the end of `tag`.
    fn end(&mut self, tag: TagEnd) {
        if let TagEnd::Heading(level) = tag {
            let title = self.open.as_ref().map(|block| block.text.trim().to_owned());
            self.close();
            match level {
                HeadingLevel::H1 => self.section.clear(),
                HeadingLevel::H2 => self.section = title.unwrap_or_default(),
                HeadingLevel::H3 | HeadingLevel::H4 | HeadingLevel::H5 | HeadingLevel::H6 => {}
            }
        } else if matches!(tag, TagEnd::Strong) {
            self.bold = false;
        } else if matches!(tag, TagEnd::List(_)) {
            self.close();
            self.lists = self.lists.saturating_sub(1);
        } else if !matches!(
            tag,
            TagEnd::Emphasis
                | TagEnd::Link
                | TagEnd::Image
                | TagEnd::Strikethrough
                | TagEnd::Superscript
                | TagEnd::Subscript
        ) {
            self.close();
        }
    }

    /// Opens a block of `kind` on `line`, after closing the open one.
    fn begin(&mut self, kind: Kind, line: u32) {
        self.close();
        self.open = Some(self.fresh(kind, line));
    }

    /// Returns the open block, or opens one for text that stands in none.
    fn block(&mut self, line: u32) -> &mut Block {
        let fresh = self.fresh(Kind::Other, line);
        self.open.get_or_insert(fresh)
    }

    /// A block of `kind` on `line` that holds nothing, where the reader stands.
    fn fresh(&self, kind: Kind, line: u32) -> Block {
        Block {
            kind,
            line,
            section: self.section.clone(),
            depth: self.lists,
            text: String::new(),
            pieces: Vec::new(),
            spans: Vec::new(),
            strong: None,
            language: String::new(),
        }
    }

    /// Closes the open block, if any.
    fn close(&mut self) {
        self.bold = false;
        self.blocks.extend(self.open.take());
    }
}

/// The language that a fence states in `info`, what stands after it: its
/// first word, which white space or a `,` ends, in small letters, without
/// the `{.` and the `}` that pandoc's form puts around it.
fn stated(info: &str) -> String {
    let word = info
        .split(|character: char| character.is_whitespace() || character == ',')
        .next()
        .unwrap_or_default();
    let word = word.strip_prefix("{.").unwrap_or(word);
    word.strip_suffix('}').unwrap_or(word).to_ascii_lowercase()
}

/// Whether `tag` stands inside a block's text, and opens no block.
const fn inline(tag: &Tag<'_>) -> bool {
    matches!(
        tag,
        Tag::Emphasis
            | Tag::Link { .. }
            | Tag::Image { .. }
            | Tag::Strikethrough
            | Tag::Superscript
            | Tag::Subscript
    )
}

#[cfg(test)]
mod tests;
