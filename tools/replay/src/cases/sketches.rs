// SPDX-License-Identifier: MIT OR Apache-2.0
//! The sketches that a case's prose marks: each strong span that opens with `Sketch, `, read as the page and the number that it cites; and each other text that opens with the word `Sketch`, which no sketch may be written as.

use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

use super::read::line_of;

/// A section or a statement of a page that a sketch of a case's prose cites,
/// and the line of the case that cites it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sketch {
    /// The page and the number, as `graph.md 2.6`.
    pub cited: String,
    /// The line of the case, from 1, that holds the sketch.
    pub line: usize,
}

/// What a case's prose holds of sketches: the sketches written in their
/// one form, and the line of each other text that opens with the word
/// `Sketch`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sketched {
    /// The sketches written as a strong span that opens with `Sketch, `.
    pub cited: Vec<Sketch>,
    /// The lines, from 1, of the texts that open with the word `Sketch` in
    /// any other way: another emphasis, none, another case, or other words
    /// after it.
    pub otherwise: Vec<usize>,
}

/// The words that open a sketch's strong span.
const OPENS: &str = "Sketch, ";

/// Returns the sketches of the case `text`, in the order of the text: each
/// strong span whose whole text, code included and each line break read as
/// one space, opens with `Sketch, `, as `**Sketch, [`graph.md`](../graph.md) 2.6:**`,
/// read as `graph.md 2.6`; and the line of each other text, outside code,
/// that opens with the word `Sketch` in any case: a strong span whose whole
/// text does so otherwise, and a text that opens a block or another span.
#[must_use]
pub fn sketches(text: &str) -> Sketched {
    let mut sketched = Sketched::default();
    // The open strong span: its words so far, and the line it starts on.
    let mut open: Option<(String, usize)> = None;
    // Whether each open tag is a strong span; whether the next text opens a
    // block or a span; and whether a code block is open.
    let mut tags: Vec<bool> = Vec::new();
    let mut opening = false;
    let mut code = false;
    for (event, range) in Parser::new_ext(text, Options::empty()).into_offset_iter() {
        let line = line_of(text, range.start);
        match event {
            Event::Start(Tag::CodeBlock(_)) => code = true,
            Event::End(TagEnd::CodeBlock) => code = false,
            Event::Start(tag) => {
                let strong = matches!(tag, Tag::Strong);
                if strong {
                    open = Some((String::new(), line));
                }
                tags.push(strong);
                opening = true;
            }
            Event::End(end) => {
                tags.pop();
                opening = false;
                if matches!(end, TagEnd::Strong)
                    && let Some((span, line)) = open.take()
                    && opens_with_sketch(&span)
                {
                    match span.strip_prefix(OPENS) {
                        Some(cited) => sketched.cited.push(Sketch {
                            cited: cited.trim_end_matches(':').trim().to_owned(),
                            line,
                        }),
                        None => sketched.otherwise.push(line),
                    }
                }
            }
            Event::Text(words) => {
                if !code {
                    if opening && tags.last() != Some(&true) && opens_with_sketch(&words) {
                        sketched.otherwise.push(line);
                    }
                    if let Some((span, _)) = &mut open {
                        span.push_str(&words);
                    }
                }
                opening = false;
            }
            Event::Code(words) => {
                if let Some((span, _)) = &mut open {
                    span.push_str(&words);
                }
                opening = false;
            }
            Event::SoftBreak | Event::HardBreak => {
                if let Some((span, _)) = &mut open {
                    span.push(' ');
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
    sketched
}

/// Returns whether `words`, less white space at their start, open with the
/// word `sketch` in any case, which no letter or digit follows.
fn opens_with_sketch(words: &str) -> bool {
    let words = words.trim_start();
    words
        .get(..6)
        .is_some_and(|word| word.eq_ignore_ascii_case("sketch"))
        && words.get(6..).is_some_and(|rest| {
            rest.chars()
                .next()
                .is_none_or(|next| !next.is_alphanumeric())
        })
}
