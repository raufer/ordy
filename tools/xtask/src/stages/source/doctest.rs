// SPDX-License-Identifier: MIT OR Apache-2.0
//! The doc tests of a Rust file, read for the word `unsafe` and for what
//! brings code in from another file.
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
//! **A doc test is read as text.** The word `unsafe` is looked for as a
//! word of the block's text ([`lines`]), and so is what brings code in from
//! another file ([`brought`]): a call of `include!`, by any path and in its
//! raw form, a line that rustdoc hides among them; an attribute that names
//! `path` with a value, alone or given by a `cfg_attr`; and a `use` of a
//! path of `core` or `std` that gives `include` another name. No parser of
//! Rust reads a doc's code here, since a second run of ast-grep over every
//! block would be a second command of every run of the stage: so a comment
//! or a string of a doc test that spells one of these is a finding too,
//! and is reworded. `include_str!` and `include_bytes!` bring data, a name
//! `path` that is assigned is no attribute, and neither is found.
//!
//! **A doc test that reads a file** is found the same way ([`reads`]), for
//! what a change affects ([`crate::affected::follow`]): a call of
//! `include_str!` or `include_bytes!`; the name `CARGO_MANIFEST_DIR`; a
//! call of `env!` or `option_env!`, unless it is given one plain string
//! literal, with no escape, that names another variable, since the folder's
//! name may be spelt by an escape or built by a macro; and a `use` of a
//! path of `core` or `std` that gives one of the macros that the reader
//! follows another name.
//!
//! **What a reader of syntax does not see,** and this reading therefore
//! does not hold: a doc written as a block comment or as a `doc` attribute,
//! such a doc's lines between the `///` lines of an item, and a doc
//! included from another file; and what a macro makes of the docs among
//! its tokens.

use std::collections::BTreeMap;

use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag};

use crate::stages::source::fence;
use crate::stages::source::scenario::margined;
use crate::syntax::copy::slice;
use crate::syntax::found::Match;
use crate::syntax::rust::FOLLOWED;

/// What brings code into a doc test from another file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Brought {
    /// A call of `include!`.
    Include,
    /// An attribute that names `path` with a value.
    Path,
    /// A `use` that gives the standard `include` another name.
    Renamed,
}

/// Returns the lines of the file, counted from one, at which a doc test
/// spells `unsafe`, from the matches of the file and its text, in their
/// order.
#[must_use]
pub fn lines(matches: &[Match], source: &str) -> Vec<u32> {
    let mut found: Vec<u32> = blocks(matches, source)
        .iter()
        .flatten()
        .filter(|(_, line)| spells(line))
        .map(|(at, _)| *at)
        .collect();
    found.sort_unstable();
    found
}

/// Returns each place where a doc test of the file brings code in from
/// another file, as its line, counted from one, and what brings it, from
/// the matches of the file and its text, in the order of the lines.
#[must_use]
pub fn brought(matches: &[Match], source: &str) -> Vec<(u32, Brought)> {
    let mut found = Vec::new();
    for block in blocks(matches, source) {
        let held: Vec<&str> = block.iter().map(|(_, line)| line.as_str()).collect();
        let text = held.join("\n");
        let calls = named(&text, "include")
            .filter(|(_, rest)| called(rest))
            .map(|(at, _)| (at, Brought::Include));
        let attributes = pathed(&text).into_iter().map(|at| (at, Brought::Path));
        let renames = renamed(&text, "include")
            .into_iter()
            .map(|at| (at, Brought::Renamed));
        for (at, what) in calls.chain(attributes).chain(renames) {
            let above = text
                .get(..at)
                .map_or(0, |before| before.matches('\n').count());
            if let Some((line, _)) = block.get(above) {
                found.push((*line, what));
            }
        }
    }
    found.sort_unstable();
    found.dedup();
    found
}

/// Returns whether a doc line of `source` spells a name that [`reads`]
/// looks for: one of the macros that the reader follows other than
/// `include`, `env` standing for `option_env` too, or `CARGO_MANIFEST_DIR`.
/// A file of which none does has no doc test that reads, so the lines of
/// its docs need not be asked for.
#[must_use]
pub fn spells_a_read(source: &str) -> bool {
    source
        .lines()
        .map(str::trim_start)
        .filter(|line| line.starts_with("///") || line.starts_with("//!"))
        .any(|line| READ.iter().any(|word| line.contains(word)))
}

/// The names of which a doc test's read spells one.
const READ: [&str; 5] = [
    "include_str",
    "include_bytes",
    "CARGO_MANIFEST_DIR",
    "concat",
    "env",
];

/// Returns the lines of the file, counted from one, at which a doc test
/// reads a file or names the crate's folder, from the matches of the file
/// and its text, in their order, each once: a call of `include_str!` or
/// `include_bytes!`, the name `CARGO_MANIFEST_DIR`, a call of `env!` or
/// `option_env!` that is not given one plain string literal which names
/// another variable, and a `use` that gives a macro that the reader follows
/// another name.
#[must_use]
pub fn reads(matches: &[Match], source: &str) -> Vec<u32> {
    let mut found = Vec::new();
    for block in blocks(matches, source) {
        let held: Vec<&str> = block.iter().map(|(_, line)| line.as_str()).collect();
        let text = held.join("\n");
        let calls = ["include_str", "include_bytes"]
            .into_iter()
            .flat_map(|name| named(&text, name).filter(|(_, rest)| called(rest)))
            .map(|(at, _)| at);
        let folders = named(&text, "CARGO_MANIFEST_DIR").map(|(at, _)| at);
        // A variable of the build that is not plainly another may be the
        // crate's folder, spelt by an escape or built by a macro.
        let variables = ["env", "option_env"]
            .into_iter()
            .flat_map(|name| named(&text, name))
            .filter(|(_, rest)| called(rest) && !names_another_variable(rest))
            .map(|(at, _)| at);
        let renames = FOLLOWED
            .split('|')
            .filter(|name| *name != "include")
            .flat_map(|name| renamed(&text, name));
        for at in calls.chain(folders).chain(variables).chain(renames) {
            let above = text
                .get(..at)
                .map_or(0, |before| before.matches('\n').count());
            if let Some((line, _)) = block.get(above) {
                found.push(*line);
            }
        }
    }
    found.sort_unstable();
    found.dedup();
    found
}

/// Whether what follows the name of `env!` or `option_env!` gives it one
/// plain string literal, with no escape, that names another variable than
/// the crate's folder: `!`, a bracket, the literal, and then a comma or the
/// bracket that closes.
fn names_another_variable(rest: &str) -> bool {
    let given = rest.trim_start().strip_prefix('!').map(str::trim_start);
    let literal = given
        .and_then(|given| given.strip_prefix(['(', '[', '{']))
        .and_then(|inner| inner.trim_start().strip_prefix('"'))
        .and_then(|opened| opened.split_once('"'));
    literal.is_some_and(|(variable, after)| {
        !variable.contains('\\')
            && variable != "CARGO_MANIFEST_DIR"
            && after.trim_start().starts_with([',', ')', ']', '}'])
    })
}

/// The doc tests of the file: each block of a doc that rustdoc compiles,
/// as its lines, each with its line in the file.
fn blocks(matches: &[Match], source: &str) -> Vec<Vec<(u32, String)>> {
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
    docs.iter().flat_map(|doc| compiled(doc)).collect()
}

/// The extensions of Markdown that rustdoc reads a doc with.
fn extensions() -> Options {
    Options::ENABLE_TABLES
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_SMART_PUNCTUATION
}

/// The blocks of one doc that rustdoc compiles, each as its lines: `doc`
/// is the doc's lines in their order, each with its line in the file.
fn compiled(doc: &[(u32, &str)]) -> Vec<Vec<(u32, String)>> {
    let lines: Vec<&str> = doc.iter().map(|(_, text)| *text).collect();
    let text = margined(&lines).join("\n");
    let mut found: Vec<Vec<(u32, String)>> = Vec::new();
    let mut reading = false;
    for (event, range) in Parser::new_ext(&text, extensions()).into_offset_iter() {
        match event {
            Event::Start(Tag::CodeBlock(kind)) => {
                reading = match kind {
                    CodeBlockKind::Indented => true,
                    CodeBlockKind::Fenced(stated) => fence::compiled(&stated),
                };
                if reading {
                    found.push(Vec::new());
                }
            }
            Event::End(_) => reading = false,
            Event::Text(code) => {
                if !reading {
                    continue;
                }
                let above = text
                    .get(..range.start)
                    .map_or(0, |before| before.matches('\n').count());
                for (index, line) in code.lines().enumerate() {
                    if let Some((at, _)) = doc.get(above + index)
                        && let Some(block) = found.last_mut()
                    {
                        block.push((*at, line.to_owned()));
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

/// Whether `letter` may stand in a name.
fn of_a_name(letter: char) -> bool {
    letter.is_alphanumeric() || letter == '_'
}

/// Each place where `text` holds `word` as a whole name, with what follows
/// it: no letter, digit or `_` stands against it. A raw name is the name.
fn named<'t>(text: &'t str, word: &'t str) -> impl Iterator<Item = (usize, &'t str)> {
    text.match_indices(word).filter_map(move |(at, found)| {
        let before = text.get(..at)?.chars().next_back();
        let rest = text.get(at + found.len()..)?;
        let whole = !before.is_some_and(of_a_name) && !rest.starts_with(of_a_name);
        whole.then_some((at, rest))
    })
}

/// Whether what follows a name calls it as a macro: `!`, and not `!=`.
fn called(rest: &str) -> bool {
    let rest = rest.trim_start();
    rest.starts_with('!') && !rest.starts_with("!=")
}

/// Whether what follows a name gives it a value: `=`, and not `==`.
fn assigned(rest: &str) -> bool {
    let rest = rest.trim_start();
    rest.starts_with('=') && !rest.starts_with("==")
}

/// The places where `text` opens an attribute, inner or outer, that names
/// `path` with a value, alone or given by a `cfg_attr`.
fn pathed(text: &str) -> Vec<usize> {
    text.match_indices('#')
        .filter(|(at, mark)| {
            text.get(at + mark.len()..)
                .map(str::trim_start)
                .map(|rest| rest.strip_prefix('!').unwrap_or(rest).trim_start())
                .and_then(|rest| rest.strip_prefix('['))
                .is_some_and(|inside| names_path(enclosed(inside, '[', ']')))
        })
        .map(|(at, _)| at)
        .collect()
}

/// What stands in brackets, from the text after the one that opens them:
/// up to the `close` that closes them, past any pair inside.
fn enclosed(inside: &str, open: char, close: char) -> &str {
    let mut depth = 0_usize;
    for (at, letter) in inside.char_indices() {
        if letter == open {
            depth += 1;
        } else if letter == close {
            if depth == 0 {
                return inside.get(..at).unwrap_or(inside);
            }
            depth -= 1;
        }
    }
    inside
}

/// Whether the attribute whose text is `attribute` names `path` with a
/// value: as its own name, or in what a `cfg_attr` gives, which is every
/// argument after its first comma.
fn names_path(attribute: &str) -> bool {
    let attribute = attribute.trim_start();
    let attribute = attribute.strip_prefix("r#").unwrap_or(attribute);
    if let Some(rest) = attribute.strip_prefix("path")
        && !rest.starts_with(of_a_name)
    {
        return assigned(rest);
    }
    attribute
        .strip_prefix("cfg_attr")
        .and_then(|rest| rest.trim_start().strip_prefix('('))
        .and_then(|arguments| enclosed(arguments, '(', ')').split_once(','))
        .is_some_and(|(_, given)| named(given, "path").any(|(_, rest)| assigned(rest)))
}

/// The places where a `use` of `text` gives the standard macro `word`
/// another name: between a `use` and its `;` stand `core` or `std`, and
/// `word` before an `as`.
fn renamed(text: &str, word: &str) -> Vec<usize> {
    named(text, "use")
        .filter_map(|(at, rest)| {
            let statement = rest
                .split_once(';')
                .map_or(rest, |(statement, _)| statement);
            let standard = named(statement, "core")
                .chain(named(statement, "std"))
                .count()
                > 0;
            let within = named(statement, word).find(|(_, after)| {
                after
                    .trim_start()
                    .strip_prefix("as")
                    .is_some_and(|name| name.starts_with(char::is_whitespace))
            });
            within
                .filter(|_| standard)
                .map(|(inside, _)| at + "use".len() + inside)
        })
        .collect()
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
