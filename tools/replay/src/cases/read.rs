// SPDX-License-Identifier: MIT OR Apache-2.0
//! A case's two layers, each the one fenced block of its info string, with the line where its text starts.

use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd};

/// Names a layer of a case.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    /// A graph and its rules, with the verdicts and breaches expected.
    First,
    /// A tree and its command lines, with the words and answers expected.
    Second,
}

impl Layer {
    /// Returns the layer whose block carries `info` as its info string, with
    /// no white space at either end; `None` for any other block.
    #[must_use]
    pub fn of(info: &str) -> Option<Self> {
        match info.trim() {
            "toml layer-1" => Some(Self::First),
            "toml layer-2" => Some(Self::Second),
            _ => None,
        }
    }
}

/// The text of one layer's block, and the line of the case where it starts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    /// The block's text, as the parser gives it.
    pub text: String,
    /// The line of the case, from 1, that holds the block's first line.
    pub line: usize,
}

/// A case, read into its two layers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Case {
    /// The block of the first layer.
    pub first: Block,
    /// The block of the second layer.
    pub second: Block,
}

/// Why a case could not be read into its two layers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unread {
    /// The case holds nothing but white space.
    Empty,
    /// The case holds no block of this layer.
    Missing(Layer),
    /// The case holds a second block of this layer, at this line.
    Twice(Layer, usize),
}

/// Returns the two layers of the case `text`.
///
/// # Errors
///
/// Returns [`Unread`] for a case that holds nothing, that lacks the block of
/// either layer, or that holds a second block of one, the first fault met.
pub fn read(text: &str) -> Result<Case, Unread> {
    if text.trim().is_empty() {
        return Err(Unread::Empty);
    }
    let mut first = None;
    let mut second = None;
    // The open block of a layer: the layer, the line its text starts on, and
    // its text so far.
    let mut open: Option<(Layer, usize, String)> = None;
    for (event, range) in Parser::new_ext(text, Options::empty()).into_offset_iter() {
        match event {
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info))) => {
                open = Layer::of(&info)
                    .map(|layer| (layer, line_of(text, range.start) + 1, String::new()));
            }
            Event::Text(words) => {
                if let Some((_, _, block)) = &mut open {
                    block.push_str(&words);
                }
            }
            Event::End(TagEnd::CodeBlock) => {
                if let Some((layer, line, block)) = open.take() {
                    let slot = match layer {
                        Layer::First => &mut first,
                        Layer::Second => &mut second,
                    };
                    if slot.is_some() {
                        return Err(Unread::Twice(layer, line - 1));
                    }
                    *slot = Some(Block { text: block, line });
                }
            }
            Event::Start(_)
            | Event::End(_)
            | Event::Code(_)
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
    let first = first.ok_or(Unread::Missing(Layer::First))?;
    let second = second.ok_or(Unread::Missing(Layer::Second))?;
    Ok(Case { first, second })
}

/// Returns the line, from 1, of the byte `at` of `text`.
pub(super) fn line_of(text: &str, at: usize) -> usize {
    text.get(..at)
        .map_or(0, |before| before.matches('\n').count())
        + 1
}
