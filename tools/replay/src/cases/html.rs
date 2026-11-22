// SPDX-License-Identifier: MIT OR Apache-2.0
//! The raw HTML of a case, which a case never holds, since a reader of its Markdown would take it otherwise than the text around it.

use pulldown_cmark::{Event, Options, Parser};

use super::read::line_of;

/// Returns the line, from 1, of each block or inline span of raw HTML of the
/// case `text`, each line once, in the order of the text.
#[must_use]
pub fn raw_html(text: &str) -> Vec<usize> {
    let mut lines: Vec<usize> = Parser::new_ext(text, Options::empty())
        .into_offset_iter()
        .filter(|(event, _)| matches!(event, Event::Html(_) | Event::InlineHtml(_)))
        .map(|(_, range)| line_of(text, range.start))
        .collect();
    lines.dedup();
    lines
}
