// SPDX-License-Identifier: MIT OR Apache-2.0
//! The sketches that a case's prose marks: each strong span that opens with `Sketch, `, read as the page and the number that it cites.

use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

/// A section or a statement of a page that a sketch of a case's prose cites,
/// and the line of the case that cites it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sketch {
    /// The page and the number, as `graph.md 2.6`.
    pub cited: String,
    /// The line of the case, from 1, that holds the sketch.
    pub line: usize,
}

/// The words that open a sketch's strong span.
const OPENS: &str = "Sketch, ";

/// Returns each sketch of the case `text`, in the order of the text: a strong
/// span whose words, code included, open with `Sketch, `, as
/// `**Sketch, [`graph.md`](../graph.md) 2.6:**`, read as `graph.md 2.6`.
#[must_use]
pub fn sketches(text: &str) -> Vec<Sketch> {
    let mut found = Vec::new();
    // The open strong span: its words so far, and the line it starts on.
    let mut open: Option<(String, usize)> = None;
    for (event, range) in Parser::new_ext(text, Options::empty()).into_offset_iter() {
        match event {
            Event::Start(Tag::Strong) => {
                let line = text
                    .get(..range.start)
                    .map_or(0, |before| before.matches('\n').count())
                    + 1;
                open = Some((String::new(), line));
            }
            Event::Text(words) | Event::Code(words) => {
                if let Some((span, _)) = &mut open {
                    span.push_str(&words);
                }
            }
            Event::End(TagEnd::Strong) => {
                if let Some((span, line)) = open.take()
                    && let Some(cited) = span.strip_prefix(OPENS)
                {
                    found.push(Sketch {
                        cited: cited.trim_end_matches(':').trim().to_owned(),
                        line,
                    });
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
    found
}
