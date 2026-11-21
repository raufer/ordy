// SPDX-License-Identifier: MIT OR Apache-2.0
//! The doc tests of a Rust file, read for the word `unsafe`.
//!
//! rustdoc compiles and runs the code blocks of a doc as tests, and builds
//! each as a crate of its own, which the workspace's lints do not reach: so
//! a doc test may spell `unsafe` under a workspace that denies it. The docs
//! are the runs of `///` lines and of `//!` lines
//! ([`crate::syntax::rust::DOCLINE`]), each read as Markdown by the parser
//! that reads a test's doc, without the margin of its lines. A block is a
//! doc test when rustdoc takes it for Rust and compiles it: an indented
//! block, and a fence that states no language, or `rust`, or only what
//! rustdoc reads as a test's attributes (`should_panic`, `no_run`,
//! `compile_fail`, an edition, an error code). A fence that states another
//! language, as `text` does, and one marked `ignore`, are none.
//!
//! In a doc test the word is looked for as a word of the block's text,
//! whatever stands around it: no parser of Rust reads a doc's code here, so
//! a comment or a string of a doc test that holds the word is a finding
//! too, and is reworded.
//!
//! **What a reader of syntax does not see,** and this reading therefore
//! does not hold: a doc written as a block comment or as a `doc` attribute,
//! and one included from another file.

use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag};

use crate::stages::source::scenario::margined;
use crate::syntax::copy::slice;
use crate::syntax::found::Match;

/// Returns the lines of the file, counted from one, at which a doc test
/// spells `unsafe`, from the matches of the file and its text.
#[must_use]
pub fn lines(matches: &[Match], source: &str) -> Vec<u32> {
    let mut docs: Vec<(u32, bool, &str)> = matches
        .iter()
        .filter(|found| found.is("docline"))
        .map(|found| {
            let text = slice(source, found.start, found.end).trim_end_matches(['\n', '\r']);
            (
                found.line,
                text.starts_with("//!"),
                text.get(3..).unwrap_or_default(),
            )
        })
        .collect();
    docs.sort_by_key(|(line, _, _)| *line);
    let mut found = Vec::new();
    let mut run: Vec<(u32, &str)> = Vec::new();
    let mut inner = false;
    for (line, of_inner, text) in docs {
        let joins = of_inner == inner && run.last().is_some_and(|(last, _)| last + 1 == line);
        if !joins {
            found.extend(spelt(&run));
            run.clear();
        }
        inner = of_inner;
        run.push((line, text));
    }
    found.extend(spelt(&run));
    found
}

/// The lines at which the doc tests of one doc spell the word: `run` is the
/// doc's lines, each with its line in the file.
fn spelt(run: &[(u32, &str)]) -> Vec<u32> {
    let Some((first, _)) = run.first() else {
        return Vec::new();
    };
    let lines: Vec<&str> = run.iter().map(|(_, text)| *text).collect();
    let text = margined(&lines).join("\n");
    let mut found = Vec::new();
    let mut compiled = false;
    for (event, range) in Parser::new_ext(&text, Options::empty()).into_offset_iter() {
        match event {
            Event::Start(Tag::CodeBlock(kind)) => {
                compiled = match kind {
                    CodeBlockKind::Indented => true,
                    CodeBlockKind::Fenced(stated) => runs(&stated),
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
                    if let Ok(at) = u32::try_from(above + index)
                        && spells(line)
                    {
                        found.push(first + at);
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

/// Whether rustdoc compiles a fence that states `stated`: no word of it is
/// `ignore`, and it holds `rust`, or nothing but what rustdoc reads as a
/// test's attributes.
fn runs(stated: &str) -> bool {
    let words: Vec<&str> = stated
        .split(|letter: char| letter == ',' || letter.is_whitespace())
        .filter(|word| !word.is_empty())
        .collect();
    let numbered = |word: &str, opening: &str| {
        word.strip_prefix(opening).is_some_and(|rest| {
            rest.len() == 4 && rest.chars().all(|letter| letter.is_ascii_digit())
        })
    };
    let of_a_test = |word: &&str| {
        matches!(
            *word,
            "should_panic" | "no_run" | "compile_fail" | "test_harness" | "standalone_crate"
        ) || word.starts_with("ignore-")
            || numbered(word, "edition")
            || numbered(word, "E")
    };
    !words.contains(&"ignore") && (words.contains(&"rust") || words.iter().all(of_a_test))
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
