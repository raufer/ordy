// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the lints read of a hub's Markdown, as a parser of Markdown reads it
//! (`pulldown-cmark`, with no extension): its headings, of either form and at
//! any indentation that Markdown admits, the destination of each link and
//! image, whatever the link's form, and of each link definition that no link
//! uses, its code spans, and its text, with nothing of a code block.
//!
//! This file adds only what is the repository's own. A hub is Markdown, so
//! raw HTML in it is reported, save the two markers of the generated map,
//! [`BEGIN`] and [`END`], each flush left on a line of its own, whatever ends
//! the line. The generated map is the first opening marker, the lines it
//! holds, and the closing marker that follows before any heading. A lint id
//! is a word of the form that [`ids_in`] reads, in a block's text as it
//! renders: the text is gathered across an escape, an entity, an emphasis
//! mark and a code span before a word is read from it, so that an id is one
//! word however its source is split, and a line break parts two words.

pub mod blocks;
mod ids;

use std::collections::BTreeSet;
use std::ops::Range;

use pulldown_cmark::{Event, HeadingLevel, LinkType, Options, Parser, Tag, TagEnd};

use self::ids::Gathered;
pub use self::ids::ids_in;

/// The marker that opens a hub's generated map.
pub const BEGIN: &str = "<!-- begin generated map -->";

/// The marker that closes a hub's generated map.
pub const END: &str = "<!-- end generated map -->";

/// Holds one heading.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Heading {
    /// Its level: 1 for the first, as `#` writes it.
    pub level: usize,
    /// Its text; as its source writes it, a code span's backticks and all,
    /// when it holds anything beside plain text, so that it equals no
    /// section's name.
    pub title: String,
    /// Its line, counted from 1.
    pub line: u32,
}

/// Holds what the parser gives of one hub.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Page {
    /// Every heading, in order.
    pub headings: Vec<Heading>,
    /// The destination of each link and image, with its line; a link to an
    /// e-mail address is left out.
    pub links: Vec<(u32, String)>,
    /// The destination of each link definition that no link and no image
    /// uses, with the definition's line. Markdown takes the first definition
    /// of a label, and a later one of the same label is none.
    pub definitions: Vec<(u32, String)>,
    /// Each code span, with its line.
    pub spans: Vec<(u32, String)>,
    /// Each word of a lint id's form in a block's text as it renders, its
    /// code spans among it, with the line where the word starts.
    pub ids: Vec<(u32, String)>,
    /// The line of each piece of raw HTML that is no marker: the first line
    /// of a block, and each line of text that holds a tag.
    pub html: Vec<u32>,
    /// The line of each marker that opens a generated map.
    pub begins: Vec<u32>,
    /// The line of each marker that closes one.
    pub ends: Vec<u32>,
    /// Whether the hub opens with text: a paragraph on its first line.
    pub opens_with_text: bool,
}

/// Holds the generated map, as the hub holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    /// The line of its opening marker, counted from 1.
    pub opens: u32,
    /// The line of its closing marker; `None` when it never closes before
    /// the next heading or the end.
    pub closes: Option<u32>,
}

/// Reads a hub.
#[must_use]
pub fn read(text: &str) -> Page {
    read_with(text, Options::empty())
}

/// Reads a guide with the parser's `options`: a skill's index is read with
/// its front matter as a block of its own, and never as a heading.
#[must_use]
pub fn read_with(text: &str, options: Options) -> Page {
    let mut reader = Reader::of(text);
    let mut events = Parser::new_ext(text, options).into_offset_iter();
    // Where each definition that a link or an image uses starts.
    let mut used = BTreeSet::new();
    while let Some((event, range)) = events.next() {
        if let Some(label) = reader.take(event, range) {
            let definition = events.reference_definitions().get(&label);
            used.extend(definition.map(|held| held.span.start));
        }
    }
    // The parser keeps the definitions in no order: a set gives them theirs.
    let unused: BTreeSet<(u32, String)> = events
        .reference_definitions()
        .iter()
        .filter(|(_, held)| !used.contains(&held.span.start))
        .map(|(_, held)| (reader.lines.number(held.span.start), held.dest.to_string()))
        .collect();
    let mut page = reader.page;
    page.definitions = unused.into_iter().collect();
    page.html.dedup();
    page
}

/// Holds a hub while it is read: what was read of it, and what is open.
struct Reader<'t> {
    /// What was read.
    page: Page,
    /// The hub's text.
    text: &'t str,
    /// Where each of its lines starts.
    lines: Lines<'t>,
    /// The heading that is open, with whether it holds plain text alone.
    open: Option<(Heading, bool)>,
    /// Whether a code block is open.
    fenced: bool,
    /// Whether the open block of raw HTML is reported.
    reported: bool,
    /// The text of the open block, as it renders.
    block: Gathered,
}

impl<'t> Reader<'t> {
    /// Returns a reader of `text` that has read nothing.
    fn of(text: &'t str) -> Self {
        Self {
            page: Page::default(),
            text,
            lines: Lines::of(text),
            open: None,
            fenced: false,
            reported: false,
            block: Gathered::default(),
        }
    }

    /// Takes one event of the parser, which covers `range` of the text.
    /// Returns the label of the definition that the event takes its
    /// destination from, when it is a link or an image by reference.
    fn take(&mut self, event: Event<'_>, range: Range<usize>) -> Option<String> {
        let line = self.lines.number(range.start);
        if bounds(&event) {
            let block = std::mem::take(&mut self.block);
            self.page.ids.extend(block.ids());
        }
        match event {
            Event::Start(Tag::Paragraph) if range.start == 0 => self.page.opens_with_text = true,
            Event::Start(Tag::Heading { level, .. }) => {
                let heading = Heading {
                    level: depth(level),
                    title: String::new(),
                    line,
                };
                self.open = Some((heading, true));
            }
            Event::End(TagEnd::Heading(_)) => self.close(range),
            Event::Start(Tag::Link {
                link_type: LinkType::Email,
                ..
            }) => self.plain_no_more(),
            Event::Start(
                Tag::Link {
                    link_type,
                    dest_url,
                    id,
                    ..
                }
                | Tag::Image {
                    link_type,
                    dest_url,
                    id,
                    ..
                },
            ) => {
                self.plain_no_more();
                self.page.links.push((line, dest_url.into_string()));
                return by_reference(link_type).then(|| id.into_string());
            }
            Event::Start(Tag::HtmlBlock) => self.reported = false,
            Event::Start(Tag::CodeBlock(_)) => self.fenced = true,
            Event::End(TagEnd::CodeBlock) => self.fenced = false,
            Event::Start(_) => self.plain_no_more(),
            Event::Text(words) if !self.fenced => {
                if let Some((heading, _)) = &mut self.open {
                    heading.title.push_str(&words);
                }
                self.block.push(&words, line);
            }
            Event::Code(span) => {
                self.plain_no_more();
                self.block.push(&span, line);
                self.page.spans.push((line, span.into_string()));
            }
            Event::SoftBreak | Event::HardBreak => self.block.part(),
            // Where a line ends `\r\n`, the parser hands its end over apart.
            Event::Html(piece) if piece.trim().is_empty() => {}
            Event::Html(_) => self.html(line),
            Event::InlineHtml(_) => {
                self.plain_no_more();
                self.page.html.push(line);
            }
            Event::End(_)
            | Event::Text(_)
            | Event::InlineMath(_)
            | Event::DisplayMath(_)
            | Event::FootnoteReference(_)
            | Event::Rule
            | Event::TaskListMarker(_) => {}
        }
        None
    }

    /// Closes the open heading, whose source is `range` of the text: one
    /// that holds more than plain text is named as its source writes it.
    fn close(&mut self, range: Range<usize>) {
        if let Some((mut heading, plain)) = self.open.take() {
            if !plain {
                heading.title = written(self.text.get(range).unwrap_or_default());
            }
            self.page.headings.push(heading);
        }
    }

    /// Takes a piece of a block of raw HTML at `line`: a marker of the
    /// generated map, or raw HTML, which is reported once for its block.
    fn html(&mut self, line: u32) {
        match self.lines.at(line) {
            BEGIN => self.page.begins.push(line),
            END => self.page.ends.push(line),
            _ if self.reported => {}
            _ => {
                self.reported = true;
                self.page.html.push(line);
            }
        }
    }

    /// Marks the open heading, if any, as holding more than plain text.
    fn plain_no_more(&mut self) {
        if let Some((_, plain)) = &mut self.open {
            *plain = false;
        }
    }
}

/// Whether `event` opens or closes a block, where the text gathered before
/// it ends: anything that the parser opens or closes but emphasis and a
/// link, which stand inside a block's text. An image parts the text it
/// stands in, as it does where the text renders.
fn bounds(event: &Event<'_>) -> bool {
    match event {
        Event::Start(tag) => !matches!(tag, Tag::Emphasis | Tag::Strong | Tag::Link { .. }),
        Event::End(tag) => !matches!(tag, TagEnd::Emphasis | TagEnd::Strong | TagEnd::Link),
        Event::Text(_)
        | Event::Code(_)
        | Event::InlineMath(_)
        | Event::DisplayMath(_)
        | Event::Html(_)
        | Event::InlineHtml(_)
        | Event::FootnoteReference(_)
        | Event::SoftBreak
        | Event::HardBreak
        | Event::Rule
        | Event::TaskListMarker(_) => false,
    }
}

/// Whether a link of this type takes its destination from a definition.
const fn by_reference(link_type: LinkType) -> bool {
    matches!(
        link_type,
        LinkType::Reference | LinkType::Collapsed | LinkType::Shortcut
    )
}

/// A heading's text as its source writes it, without the `#` that open it:
/// what a heading that holds more than plain text is named by.
fn written(source: &str) -> String {
    source
        .lines()
        .next()
        .unwrap_or_default()
        .trim()
        .trim_start_matches('#')
        .trim()
        .to_owned()
}

/// Returns the generated map of a hub, if it has one: its first opening
/// marker, and the closing marker that follows it before any heading.
#[must_use]
pub fn block(page: &Page) -> Option<Block> {
    let opens = *page.begins.first()?;
    let stops = page
        .headings
        .iter()
        .map(|heading| heading.line)
        .find(|line| *line > opens)
        .unwrap_or(u32::MAX);
    let closes = page
        .ends
        .iter()
        .copied()
        .find(|line| *line > opens && *line < stops);
    Some(Block { opens, closes })
}

/// Returns the line of each marker that is no part of the hub's one map: an
/// opening marker after the first, and a closing marker that closes nothing.
#[must_use]
pub fn stray_markers(page: &Page) -> Vec<u32> {
    let closes = block(page).and_then(|block| block.closes);
    let mut stray: Vec<u32> = page.begins.iter().skip(1).copied().collect();
    stray.extend(
        page.ends
            .iter()
            .copied()
            .filter(|line| Some(*line) != closes),
    );
    stray.sort_unstable();
    stray
}

/// Returns the lines that a closed generated map holds.
#[must_use]
pub fn body<'t>(text: &'t str, block: &Block) -> Vec<&'t str> {
    let Some(closes) = block.closes else {
        return Vec::new();
    };
    text.lines()
        .skip(index(block.opens) + 1)
        .take(index(closes).saturating_sub(index(block.opens) + 1))
        .collect()
}

/// Returns `text` with the lines of its closed generated map replaced by
/// `wanted`, or `None` when it has no such map or the map already holds them.
#[must_use]
pub fn rewritten(text: &str, wanted: &[String]) -> Option<String> {
    let found = block(&read(text))?;
    let closes = found.closes?;
    if body(text, &found) == wanted.iter().map(String::as_str).collect::<Vec<_>>() {
        return None;
    }
    let all: Vec<&str> = text.lines().collect();
    let mut out: Vec<&str> = all.iter().take(index(found.opens) + 1).copied().collect();
    out.extend(wanted.iter().map(String::as_str));
    out.extend(all.iter().skip(index(closes)).copied());
    let mut joined = out.join("\n");
    if text.ends_with('\n') {
        joined.push('\n');
    }
    Some(joined)
}

/// A heading's level as a number.
const fn depth(level: HeadingLevel) -> usize {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

/// The index among a text's lines of the line numbered `line`.
fn index(line: u32) -> usize {
    usize::try_from(line.saturating_sub(1)).unwrap_or(usize::MAX)
}

/// Holds where each line of a text starts, so that a place the parser gives
/// in bytes is a line.
struct Lines<'t> {
    /// The text.
    text: &'t str,
    /// The byte at which each line starts, in order.
    starts: Vec<usize>,
}

impl<'t> Lines<'t> {
    /// Reads where the lines of `text` start.
    fn of(text: &'t str) -> Self {
        let mut starts = vec![0];
        starts.extend(text.match_indices('\n').map(|(at, _)| at + 1));
        Self { text, starts }
    }

    /// The number, counted from 1, of the line that holds the byte `at`.
    fn number(&self, at: usize) -> u32 {
        let before = self.starts.partition_point(|start| *start <= at);
        u32::try_from(before).unwrap_or(u32::MAX)
    }

    /// The line numbered `line`, without its line break.
    fn at(&self, line: u32) -> &'t str {
        let start = self.starts.get(index(line)).copied().unwrap_or(usize::MAX);
        self.text
            .get(start..)
            .and_then(|rest| rest.lines().next())
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests;
