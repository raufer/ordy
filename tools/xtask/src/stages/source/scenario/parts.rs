// SPDX-License-Identifier: MIT OR Apache-2.0
//! The blocks of a test's doc, as a Markdown parser reads them, and what the
//! doc lacks of its three parts.
//!
//! The doc is never read by hand: a published parser of Markdown gives its
//! blocks, and the judgment is over the blocks at the doc's top alone. So a
//! fence of either kind, of any length, and an indented block are code and
//! hold no label; a block quote and a list item hold none either.

use pulldown_cmark::{Event, Options, Parser, Tag};

/// The label that opens the paragraph of what is set up.
pub const SCENARIO: &str = "Scenario:";

/// The label that opens the list of what must come of it.
pub const EXPECTED: &str = "Expected behavior:";

/// Names what the doc of a test lacks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lack {
    /// Its first block is no paragraph, or opens with a label.
    FirstLine,
    /// No paragraph opens with `Scenario:`.
    Scenario,
    /// No paragraph opens with a line that is `Expected behavior:` alone.
    Expected,
    /// The block after `Expected behavior:` is no list with a `- ` item.
    Item,
    /// `Expected behavior:` stands before `Scenario:`.
    Order,
}

/// Names one block at the top of a doc.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Block<'t> {
    /// A paragraph, with its text as the doc spells it.
    Paragraph(&'t str),
    /// A list, with each of its items as the doc spells it, marker first.
    List(Vec<&'t str>),
    /// Any other block: code, a quote, a heading, a rule, a table, HTML.
    Other,
}

/// Returns the blocks at the top of the Markdown `text`, in their order.
fn blocks(text: &str) -> Vec<Block<'_>> {
    let mut found = Vec::new();
    let mut depth = 0_usize;
    for (event, range) in Parser::new_ext(text, Options::empty()).into_offset_iter() {
        let source = text.get(range).unwrap_or_default();
        match event {
            Event::Start(tag) => {
                match (depth, tag) {
                    (0, Tag::Paragraph) => found.push(Block::Paragraph(source.trim())),
                    (0, Tag::List(_)) => found.push(Block::List(Vec::new())),
                    (0, _) => found.push(Block::Other),
                    (1, Tag::Item) => {
                        if let Some(Block::List(items)) = found.last_mut() {
                            items.push(source);
                        }
                    }
                    (_, _) => {}
                }
                depth += 1;
            }
            Event::End(_) => depth = depth.saturating_sub(1),
            // A rule is a block of its own, with no start and no end.
            Event::Rule if depth == 0 => found.push(Block::Other),
            Event::Rule
            | Event::Text(_)
            | Event::Code(_)
            | Event::InlineMath(_)
            | Event::DisplayMath(_)
            | Event::Html(_)
            | Event::InlineHtml(_)
            | Event::FootnoteReference(_)
            | Event::SoftBreak
            | Event::HardBreak
            | Event::TaskListMarker(_) => {}
        }
    }
    found
}

/// Returns what the doc `lines` lack of the three parts, in the order of
/// the parts. The lines are the doc's own, without the margin that its
/// language gives every line ([`margined`], [`cleaned`]).
#[must_use]
pub fn lacks(lines: &[&str]) -> Vec<Lack> {
    let text = lines.join("\n");
    let blocks = blocks(&text);
    let opens = |block: &Block<'_>, label: &str| matches!(block, Block::Paragraph(text) if text.starts_with(label));
    let scenario = blocks.iter().position(|block| opens(block, SCENARIO));
    // The label stands alone on the first line of its paragraph.
    let expected = blocks.iter().position(|block| {
        matches!(block, Block::Paragraph(text) if text.lines().next().map(str::trim_end) == Some(EXPECTED))
    });
    let mut found = Vec::new();
    let opened = blocks.first().is_some_and(|block| {
        matches!(block, Block::Paragraph(_)) && !opens(block, SCENARIO) && !opens(block, EXPECTED)
    });
    if !opened {
        found.push(Lack::FirstLine);
    }
    if scenario.is_none() {
        found.push(Lack::Scenario);
    }
    match expected {
        None => found.push(Lack::Expected),
        Some(at) => {
            let alone = blocks.get(at) == Some(&Block::Paragraph(EXPECTED));
            let listed = matches!(
                blocks.get(at + 1),
                Some(Block::List(items)) if items.iter().any(|item| item.starts_with("- "))
            );
            if !(alone && listed) {
                found.push(Lack::Item);
            }
        }
    }
    if scenario
        .zip(expected)
        .is_some_and(|(scenario, expected)| expected < scenario)
    {
        found.push(Lack::Order);
    }
    found
}

/// Returns the lines of a Rust doc without the margin that every line of it
/// opens with, as rustdoc reads them: the fewest spaces that a line with
/// text opens with are taken from each line.
#[must_use]
pub fn margined<'t>(lines: &[&'t str]) -> Vec<&'t str> {
    let spaces = |line: &str| line.len() - line.trim_start_matches(' ').len();
    let margin = lines
        .iter()
        .filter(|line| !line.trim().is_empty())
        .map(|line| spaces(line))
        .min()
        .unwrap_or(0);
    lines
        .iter()
        .map(|line| line.get(margin.min(spaces(line))..).unwrap_or_default())
        .collect()
}

/// Returns the lines of a Python docstring as Python's own
/// `inspect.cleandoc` leaves them: each tab is spaces to the next eighth
/// column; the first line loses the spaces it opens with; every other line
/// loses the margin, the fewest spaces that one of them with text opens
/// with; and the empty lines at both ends go.
#[must_use]
pub fn cleaned(docstring: &str) -> Vec<String> {
    let mut lines: Vec<String> = docstring.split('\n').map(expanded).collect();
    let spaces = |line: &str| line.len() - line.trim_start_matches(' ').len();
    let margin = lines
        .iter()
        .skip(1)
        .filter(|line| spaces(line) < line.len())
        .map(|line| spaces(line))
        .min();
    for (at, line) in lines.iter_mut().enumerate() {
        let taken = match (at, margin) {
            (0, _) => spaces(line),
            (_, Some(margin)) => margin.min(line.len()),
            (_, None) => 0,
        };
        line.replace_range(..taken, "");
    }
    while lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    let leading = lines.iter().take_while(|line| line.is_empty()).count();
    lines.split_off(leading)
}

/// Returns `line` with each tab made spaces to the next eighth column.
fn expanded(line: &str) -> String {
    let mut found = String::new();
    for letter in line.chars() {
        if letter == '\t' {
            let width = 8 - found.chars().count() % 8;
            found.extend(std::iter::repeat_n(' ', width));
        } else {
            found.push(letter);
        }
    }
    found
}
