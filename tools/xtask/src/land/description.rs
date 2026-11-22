// SPDX-License-Identifier: MIT OR Apache-2.0
//! What `land` reads of a pull request's description, as a parser of
//! Markdown reads it (`pulldown-cmark`, with no extension): a section is
//! what follows a heading of the second level whose text is its name, up to
//! the next heading of the first or second level; the first such heading
//! wins.

use std::ops::Range;

use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};

/// Returns the text of the section `## <name>` as its source writes it,
/// less each block of raw HTML that is a comment, with no blank line or
/// white space at either end; `None` when the description holds no such
/// section.
#[must_use]
pub fn section(text: &str, name: &str) -> Option<String> {
    let range = bounds(text, name)?;
    let section = text.get(range)?;
    let mut kept = String::new();
    let mut from = 0;
    for (event, range) in Parser::new_ext(section, Options::empty()).into_offset_iter() {
        let comment = matches!(event, Event::Start(Tag::HtmlBlock))
            && section
                .get(range.clone())
                .is_some_and(|block| block.trim_start().starts_with("<!--"));
        if comment {
            kept.push_str(section.get(from..range.start).unwrap_or_default());
            from = range.end;
        }
    }
    kept.push_str(section.get(from..).unwrap_or_default());
    Some(kept.trim().to_owned())
}

/// Returns the first line of each item of the outer lists of the section
/// `## <name>`, as its text renders, with no white space at either end;
/// `None` when the description holds no such section. A list inside an
/// item, and what follows the item's first line, are not read.
#[must_use]
pub fn items(text: &str, name: &str) -> Option<Vec<String>> {
    let range = bounds(text, name)?;
    let section = text.get(range)?;
    let mut depth = 0_usize;
    let mut items = Vec::new();
    // The open item of an outer list: its first line so far, and whether
    // that line is still being read.
    let mut open: Option<(String, bool)> = None;
    for event in Parser::new_ext(section, Options::empty()) {
        match event {
            Event::Start(Tag::List(_)) => {
                if let Some((_, reading)) = &mut open {
                    *reading = false;
                }
                depth += 1;
            }
            Event::End(TagEnd::List(_)) => depth = depth.saturating_sub(1),
            Event::Start(Tag::Item) if depth == 1 => open = Some((String::new(), true)),
            Event::End(TagEnd::Item) if depth == 1 => {
                if let Some((line, _)) = open.take() {
                    items.push(line.trim().to_owned());
                }
            }
            Event::Text(words) | Event::Code(words) => {
                if let Some((line, true)) = &mut open {
                    line.push_str(&words);
                }
            }
            // A line ends at a break, and the item's first block ends with
            // its paragraph.
            Event::SoftBreak | Event::HardBreak | Event::End(TagEnd::Paragraph) => {
                if let Some((_, reading)) = &mut open {
                    *reading = false;
                }
            }
            Event::Start(_)
            | Event::End(_)
            | Event::InlineMath(_)
            | Event::DisplayMath(_)
            | Event::Html(_)
            | Event::InlineHtml(_)
            | Event::FootnoteReference(_)
            | Event::Rule
            | Event::TaskListMarker(_) => {}
        }
    }
    Some(items)
}

/// Returns where the section `## <name>` of `text` lies: from the end of
/// its heading to the start of the next heading of the first or second
/// level, or to the end of the text.
fn bounds(text: &str, name: &str) -> Option<Range<usize>> {
    let mut start = None;
    // The open heading: whether it is of the second level, and its text.
    let mut open: Option<(bool, String)> = None;
    for (event, range) in Parser::new_ext(text, Options::empty()).into_offset_iter() {
        match event {
            Event::Start(Tag::Heading { level, .. }) => {
                if let Some(start) = start
                    && ends(level)
                {
                    return Some(start..range.start);
                }
                open = Some((level == HeadingLevel::H2, String::new()));
            }
            Event::End(TagEnd::Heading(_)) => {
                if let Some((true, words)) = open.take()
                    && start.is_none()
                    && words.trim() == name
                {
                    start = Some(range.end);
                }
            }
            Event::Text(words) | Event::Code(words) => {
                if let Some((_, heading)) = &mut open {
                    heading.push_str(&words);
                }
            }
            Event::Start(_)
            | Event::End(_)
            | Event::InlineMath(_)
            | Event::DisplayMath(_)
            | Event::Html(_)
            | Event::InlineHtml(_)
            | Event::FootnoteReference(_)
            | Event::SoftBreak
            | Event::HardBreak
            | Event::Rule
            | Event::TaskListMarker(_) => {}
        }
    }
    start.map(|start| start..text.len())
}

/// Returns whether a heading of `level` ends a section.
const fn ends(level: HeadingLevel) -> bool {
    match level {
        HeadingLevel::H1 | HeadingLevel::H2 => true,
        HeadingLevel::H3 | HeadingLevel::H4 | HeadingLevel::H5 | HeadingLevel::H6 => false,
    }
}
