// SPDX-License-Identifier: MIT OR Apache-2.0
//! The doc tests of a Rust file, read for the word `unsafe`.
//!
//! rustdoc compiles and runs the code blocks of a doc as tests, and builds
//! each as a crate of its own, which the workspace's lints do not reach: so
//! a doc test may spell `unsafe` under a workspace that denies it.
//!
//! **A doc** is every `///` line of one item, and after them every `//!`
//! line at the head of its body, whatever comment, empty line or attribute
//! stands between two of them ([`crate::syntax::rust::DOCLINE`], which
//! gives each line the line before it). So the `//!` lines of a file and
//! the `///` lines of its first item are two docs, and a fence that the
//! `///` lines of a `mod` open goes on in the `//!` lines of its body.
//!
//! **A doc test** is a block of a doc that rustdoc takes for Rust and
//! compiles. The doc is read as Markdown by the parser that reads a test's
//! doc, with the extensions that rustdoc turns on, and without the margin
//! of its lines; an indented block is Rust, and a fence is what its words
//! make it, by rustdoc's own rule ([`crate::stages::source::fence`]).
//!
//! In a doc test the word is looked for as a word of the block's text,
//! whatever stands around it: no parser of Rust reads a doc's code here, so
//! a comment or a string of a doc test that holds the word is a finding
//! too, and is reworded.
//!
//! **What a reader of syntax does not see,** and this reading therefore
//! does not hold: a doc written as a block comment or as a `doc` attribute,
//! such a doc's lines between the `///` lines of an item, and a doc
//! included from another file; what a macro makes of the docs among its
//! tokens; and code that a doc test brings from a file with `include!`.

use std::collections::BTreeMap;

use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag};

use crate::stages::source::fence;
use crate::stages::source::scenario::margined;
use crate::syntax::copy::slice;
use crate::syntax::found::Match;

/// Returns the lines of the file, counted from one, at which a doc test
/// spells `unsafe`, from the matches of the file and its text, in their
/// order.
#[must_use]
pub fn lines(matches: &[Match], source: &str) -> Vec<u32> {
    let mut lines: Vec<&Match> = matches.iter().filter(|found| found.is("docline")).collect();
    lines.sort_by_key(|found| found.start);
    // The lines of each doc, and the doc of each line by where the line
    // starts: a line joins the doc of the line that the rule names before it.
    let mut docs: Vec<Vec<(u32, &str)>> = Vec::new();
    let mut joined: BTreeMap<u64, usize> = BTreeMap::new();
    for found in lines {
        let text = slice(source, found.start, found.end).trim_end_matches(['\n', '\r']);
        let index = found
            .item
            .and_then(|(before, _)| joined.get(&before).copied())
            .unwrap_or(docs.len());
        if index == docs.len() {
            docs.push(Vec::new());
        }
        joined.insert(found.start, index);
        if let Some(held) = docs.get_mut(index) {
            held.push((found.line, text.get(3..).unwrap_or_default()));
        }
    }
    let mut found: Vec<u32> = docs.iter().flat_map(|doc| spelt(doc)).collect();
    found.sort_unstable();
    found
}

/// The extensions of Markdown that rustdoc reads a doc with.
fn extensions() -> Options {
    Options::ENABLE_TABLES
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_SMART_PUNCTUATION
}

/// The lines at which the doc tests of one doc spell the word: `doc` is the
/// doc's lines in their order, each with its line in the file.
fn spelt(doc: &[(u32, &str)]) -> Vec<u32> {
    let lines: Vec<&str> = doc.iter().map(|(_, text)| *text).collect();
    let text = margined(&lines).join("\n");
    let mut found = Vec::new();
    let mut compiled = false;
    for (event, range) in Parser::new_ext(&text, extensions()).into_offset_iter() {
        match event {
            Event::Start(Tag::CodeBlock(kind)) => {
                compiled = match kind {
                    CodeBlockKind::Indented => true,
                    CodeBlockKind::Fenced(stated) => fence::compiled(&stated),
                };
            }
            Event::End(_) => compiled = false,
            Event::Text(code) => {
                if !compiled {
                    continue;
                }
                let above = text
                    .get(..range.start)
                    .map_or(0, |before| before.matches('\n').count());
                for (index, line) in code.lines().enumerate() {
                    if let Some((at, _)) = doc.get(above + index)
                        && spells(line)
                    {
                        found.push(*at);
                    }
                }
            }
            Event::Start(_)
            | Event::Rule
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

/// Whether `line` holds `unsafe` as a word: with no letter, digit or `_`
/// against it, and not as a raw name.
fn spells(line: &str) -> bool {
    let of_a_name = |letter: char| letter.is_alphanumeric() || letter == '_';
    line.match_indices("unsafe").any(|(at, word)| {
        let before = line.get(..at).and_then(|text| text.chars().next_back());
        let after = line
            .get(at + word.len()..)
            .and_then(|text| text.chars().next());
        before != Some('#') && !before.is_some_and(of_a_name) && !after.is_some_and(of_a_name)
    })
}
