// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the lints read of a hub's Markdown, as a parser of Markdown reads it
//! (`pulldown-cmark`, with no extension): its headings, of either form and at
//! any indentation that Markdown admits, the destination of each link and
//! image, whatever the link's form, its code spans, and its text, with
//! nothing of a code block.
//!
//! This file adds only what is the repository's own. A hub is Markdown, so
//! raw HTML in it is reported, save the two markers of the generated map,
//! [`BEGIN`] and [`END`], each flush left on a line of its own. The generated
//! map is the first opening marker, the lines it holds, and the closing
//! marker that follows before any heading. A lint id is a word of the form
//! that [`ids_in`] reads.

use pulldown_cmark::{Event, HeadingLevel, LinkType, Options, Parser, Tag, TagEnd};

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
    /// Each code span, with its line.
    pub spans: Vec<(u32, String)>,
    /// Each word of a lint id's form, in the text and in the code spans, with
    /// its line.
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
    let mut page = Page::default();
    let lines = Lines::of(text);
    // The heading that is open, with whether it holds plain text alone.
    let mut open: Option<(Heading, bool)> = None;
    let (mut fenced, mut reported) = (false, false);
    let events = Parser::new_ext(text, Options::empty()).into_offset_iter();
    for (index, (event, range)) in events.enumerate() {
        let line = lines.number(range.start);
        match event {
            Event::Start(Tag::Paragraph) if index == 0 && range.start == 0 => {
                page.opens_with_text = true;
            }
            Event::Start(Tag::Heading { level, .. }) => {
                let heading = Heading {
                    level: depth(level),
                    title: String::new(),
                    line,
                };
                open = Some((heading, true));
            }
            Event::End(TagEnd::Heading(_)) => {
                if let Some((mut heading, plain)) = open.take() {
                    if !plain {
                        heading.title = written(text.get(range).unwrap_or_default());
                    }
                    page.headings.push(heading);
                }
            }
            Event::Start(Tag::Link {
                link_type: LinkType::Email,
                ..
            }) => plain_no_more(&mut open),
            Event::Start(Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. }) => {
                plain_no_more(&mut open);
                page.links.push((line, dest_url.into_string()));
            }
            Event::Start(Tag::HtmlBlock) => reported = false,
            Event::Start(Tag::CodeBlock(_)) => fenced = true,
            Event::End(TagEnd::CodeBlock) => fenced = false,
            Event::Start(_) => plain_no_more(&mut open),
            Event::Text(words) if !fenced => {
                if let Some((heading, _)) = &mut open {
                    heading.title.push_str(&words);
                }
                page.ids
                    .extend(ids_in(&words).into_iter().map(|id| (line, id)));
            }
            Event::Code(span) => {
                plain_no_more(&mut open);
                page.ids
                    .extend(ids_in(&span).into_iter().map(|id| (line, id)));
                page.spans.push((line, span.into_string()));
            }
            Event::Html(_) => match lines.at(line) {
                BEGIN => page.begins.push(line),
                END => page.ends.push(line),
                _ if reported => {}
                _ => {
                    reported = true;
                    page.html.push(line);
                }
            },
            Event::InlineHtml(_) => {
                plain_no_more(&mut open);
                page.html.push(line);
            }
            Event::End(_)
            | Event::Text(_)
            | Event::InlineMath(_)
            | Event::DisplayMath(_)
            | Event::FootnoteReference(_)
            | Event::SoftBreak
            | Event::HardBreak
            | Event::Rule
            | Event::TaskListMarker(_) => {}
        }
    }
    page.html.dedup();
    page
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

/// Returns each word of a lint id's form in a piece of text: a capital, then
/// capitals or digits, a `-` and three digits, standing alone.
#[must_use]
pub fn ids_in(text: &str) -> Vec<String> {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'))
        .filter(|token| is_id(token))
        .map(str::to_owned)
        .collect()
}

/// Whether `token` has the form of a lint id.
fn is_id(token: &str) -> bool {
    let Some((name, digits)) = token.split_once('-') else {
        return false;
    };
    name.chars().next().is_some_and(|c| c.is_ascii_uppercase())
        && name
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
        && digits.len() == 3
        && digits.chars().all(|c| c.is_ascii_digit())
}

/// Marks the open heading, if any, as holding more than plain text.
fn plain_no_more(open: &mut Option<(Heading, bool)>) {
    if let Some((_, plain)) = open {
        *plain = false;
    }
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
