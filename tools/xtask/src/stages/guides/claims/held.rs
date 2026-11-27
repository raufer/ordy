// SPDX-License-Identifier: MIT OR Apache-2.0
//! The part of `GUIDE-001` that reads what a guide names as holding a rule.
//!
//! It never refuses a line that is true: where it cannot tell what a code
//! span names, it does not read the span. A span that it leaves unread is
//! as it was before this part; a true line refused would be reworded until
//! nothing read it.
//!
//! **Where a holder stands.** A guide says what holds a rule after the
//! words `held by`, in either case, or in the cells of the column of a
//! table that those words head. A sentence holds from those words to its
//! end, which is a full stop, a question mark or an exclamation mark before
//! a space; a cell of that column holds from its start. In what holds, a
//! code span is a holder when it stands directly after the word `by`, as
//! the first after the words does, or first in its cell; when a comma,
//! `and` or `or` joins it to the holder before it; and, as the opening of
//! names, directly after the words `open with`. A span after any other
//! word is given its home by that word, as in the key `…`, the compiler's
//! `…` or the suite's `…`, and is not read; one after `of` is the file of
//! the holder before it, and parts no list. A table is a paragraph whose
//! second line is a rule of `|`, `-` and `:`, as the parser, which reads
//! no extension, gives it, and a cell is counted by the `|` before it on
//! its line.
//!
//! **What is looked up.** A holder is looked up when it is one identifier
//! in small letters, digits and `_`, opening with a letter and holding a
//! `_`, with `()` after it or nothing ([`named`]). A path, a lint id, a
//! name with a capital or with `::`, as a lint written with its tool is,
//! and a word with no `_` are the other parts' to read, or no one's. A
//! holder that stands before `of` and a path that is no Rust or Python
//! file, as a key of a settings file does, is that file's, and is not
//! looked up.
//!
//! **What resolves.** A name resolves when a line that is no comment of a
//! Rust or Python file of the tree, outside `upstream/`, holds it as a
//! whole identifier: a function that is defined so, and a test whose name
//! a macro is given. It resolves too when a table of `[workspace.lints]`
//! in the root manifest names a lint so. An opening resolves when such an
//! identifier opens with it ([`Names`]).
//!
//! **Which guides.** Every guide that the lint reads; and every hub when
//! the change touches a Rust or Python file, since a name that the change
//! removes may be one that the hub of another part gives ([`findings`]).
//!
//! **What it misses.** A holder after another word, after a colon or a
//! semicolon, or in a later sentence than the words'. A name that a string
//! holds, or a second file: it resolves while any line of code holds it, so
//! a test renamed in one file is not found while another file defines its
//! name or a test names it in a text. An opening as short as `a_`. A `|`
//! that a cell escapes, which counts as one that parts two cells. And
//! whether the test that a guide names does hold the rule, which a review
//! reads. One true line is refused: one that names a test whose name a
//! macro builds from parts, which no line of code holds whole.

use std::collections::BTreeSet;
use std::ops::Bound;

use pulldown_cmark::Options;
use toml::Spanned;
use toml::de::{DeTable, DeValue};

use crate::changed::Change;
use crate::context::Context;
use crate::finding::Finding;
use crate::stages::guides::Scope;
use crate::stages::guides::class::within;
use crate::stages::guides::markdown::blocks::{self, Block, SPAN};
use crate::stages::guides::roster::Guide;
use crate::stages::guides::tree::{Tree, hub_path};
use crate::stages::guides::words::names::{code_name, comment_of, sources, underscored};
use crate::system::System;
use crate::upstream;

/// The words after which a guide names what holds a rule, in small letters.
const WORDS: &str = "held by";

/// The word that a holder stands directly after.
const BY: &str = "by";

/// The words that the opening of names stands directly after.
const OPEN_WITH: &str = "open with";

/// The word between a holder and the file that it is a key of.
const OF: &str = "of";

/// What joins a holder to the holder before it.
const JOINS: [&str; 5] = [",", "and", ", and", "or", ", or"];

/// What ends a sentence.
const ENDS: [&str; 3] = [". ", "! ", "? "];

/// What a holder that resolves to nothing does instead.
const FIX: &str = "Name the test, the function or the lint as its source spells it. Write any other holder so that the line says what it is: after its kind, as in the key `…` or the compiler's `…`; with its tool, as `clippy::…`; or before `of` and its file, as a key of a settings file. Where nothing holds the rule, say so in words";

/// Names how a guide gives a holder's name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Given {
    /// Whole.
    Whole,
    /// As the opening of names.
    Opening,
}

/// Holds one name that a guide gives as holding a rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Holder {
    /// The line of the guide that gives it.
    pub line: u32,
    /// The name.
    pub name: String,
    /// How it is given.
    pub given: Given,
}

/// Holds the names of the tree that the guides' holders ask for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Names {
    /// Each identifier that a holder names whole, or that opens with a
    /// holder's opening, and that a line of code holds: a line that is no
    /// comment of a Rust or Python file of the tree, outside `upstream/`.
    pub words: BTreeSet<String>,
    /// Each lint that a table of `[workspace.lints]` in the root manifest
    /// names.
    pub lints: BTreeSet<String>,
}

impl Names {
    /// Reads, of the tree of `context`, the names that `asked` asks for,
    /// in one reading of its code: a file that cannot be read gives none,
    /// and neither does a root manifest that is no TOML.
    #[must_use]
    pub fn read(tree: &Tree, context: &Context, system: &dyn System, asked: &[&Holder]) -> Self {
        let of = |given: Given| -> BTreeSet<&str> {
            let wanted = asked.iter().filter(|holder| holder.given == given);
            wanted.map(|holder| holder.name.as_str()).collect()
        };
        let (whole, openings) = (of(Given::Whole), of(Given::Opening));
        let mut words = BTreeSet::new();
        let ours = |path: &str| !within(path, upstream::FOLDER);
        for source in sources(tree, context, system, ours) {
            for word in underscored(&source) {
                let opened = || openings.iter().any(|opening| word.starts_with(opening));
                if whole.contains(word) || opened() {
                    words.insert(word.to_owned());
                }
            }
        }
        let lints = system
            .read(&context.root.join("Cargo.toml"))
            .map_or_else(|_| BTreeSet::new(), |manifest| lints(&manifest));
        Self { words, lints }
    }

    /// Returns whether the tree holds `holder`: its name whole, as an
    /// identifier or as a lint; or, for an opening, an identifier that opens
    /// with it.
    #[must_use]
    pub fn holds(&self, holder: &Holder) -> bool {
        let name = holder.name.as_str();
        match holder.given {
            Given::Whole => self.words.contains(name) || self.lints.contains(name),
            Given::Opening => self
                .words
                .range::<str, _>((Bound::Included(name), Bound::Unbounded))
                .next()
                .is_some_and(|word| word.starts_with(name)),
        }
    }
}

/// Returns `GUIDE-001`'s findings for what the guides name as holding a
/// rule: over the hubs that `scope` judges, or over every hub when the
/// change touches a Rust or Python file, and over each of `others`. The
/// tree's code is read once, for every holder together, and not at all
/// when no guide names one.
#[must_use]
pub fn findings(
    tree: &Tree,
    scope: &Scope,
    others: &[Guide],
    context: &Context,
    system: &dyn System,
) -> Vec<Finding> {
    let every = touches_code(&context.change);
    let hubs = tree
        .hubs
        .iter()
        .filter(|(folder, _)| every || scope.covers(folder))
        .map(|(folder, text)| Guide::hub(&hub_path(folder), text));
    let asked: Vec<(String, Vec<Holder>)> = hubs
        .chain(others.iter().cloned())
        .map(|guide| (guide.path.clone(), named(&guide.text, guide.options())))
        .filter(|(_, holders)| !holders.is_empty())
        .collect();
    if asked.is_empty() {
        return Vec::new();
    }
    let every: Vec<&Holder> = asked.iter().flat_map(|(_, holders)| holders).collect();
    let names = Names::read(tree, context, system, &every);
    asked
        .iter()
        .flat_map(|(path, holders)| unmet(path, holders, &names))
        .collect()
}

/// Returns each name that `text`, a guide read with the parser's
/// `options`, gives as holding a rule.
#[must_use]
pub fn named(text: &str, options: Options) -> Vec<Holder> {
    blocks::read(text, options)
        .iter()
        .flat_map(holders)
        .collect()
}

/// Returns `GUIDE-001`'s findings for the holders `asked` of the guide at
/// `path` that `names` does not hold.
#[must_use]
pub fn unmet(path: &str, asked: &[Holder], names: &Names) -> Vec<Finding> {
    let folder = upstream::FOLDER;
    asked
        .iter()
        .filter(|holder| !names.holds(holder))
        .map(|holder| {
            let name = &holder.name;
            let message = match holder.given {
                Given::Whole => format!(
                    "`{name}` is given as what holds a rule, and nothing of that name is there: no line of code in a Rust or Python file of the repository, outside `{folder}/`, holds `{name}`, and `[workspace.lints]` of the root `Cargo.toml` names no such lint"
                ),
                Given::Opening => format!(
                    "`{name}` is given as the opening of the names that hold a rule, and no identifier in a line of code in a Rust or Python file of the repository, outside `{folder}/`, opens with it"
                ),
            };
            Finding::new(super::LINT, path, holder.line, &message, FIX)
        })
        .collect()
}

/// Returns whether the change touches a Rust or Python file: one whose
/// name ends as a source's does. Every hub is then asked for its holders.
#[must_use]
pub fn touches_code(change: &Change) -> bool {
    match change {
        Change::Known { paths, .. } => paths
            .iter()
            .any(|changed| comment_of(&changed.path).is_some()),
        Change::Unknown(_) => false,
    }
}

/// Holds where the reading of one block stands.
#[derive(Clone, Copy, Default)]
struct Reading {
    /// Whether the sentence, or the cell, holds.
    holds: bool,
    /// Whether the span to come is the first of its cell.
    opens: bool,
    /// How the span before was given, when it was a holder.
    listed: Option<Given>,
}

impl Reading {
    /// Takes `gap`, the text between the span before and a span, and returns
    /// how the span is given, when it is a holder.
    fn take(&mut self, gap: &str) -> Option<Given> {
        let ended = ENDS
            .iter()
            .filter_map(|end| gap.rfind(end).map(|at| at + end.len()))
            .max();
        if ended.is_some() {
            *self = Self::default();
        }
        let opens = std::mem::take(&mut self.opens);
        let tail = gap.get(ended.unwrap_or(0)..).unwrap_or_default();
        let tail = tail.to_ascii_lowercase();
        self.holds |= said(&tail);
        if after(&tail, OF) {
            // The file of what stands before: a list goes on after it.
            return None;
        }
        let joined = self.listed.filter(|_| JOINS.contains(&tail.trim()));
        self.listed = if !self.holds {
            None
        } else if after(&tail, OPEN_WITH) {
            Some(Given::Opening)
        } else if after(&tail, BY) || (opens && tail.trim().is_empty()) {
            Some(Given::Whole)
        } else {
            joined
        };
        self.listed
    }
}

/// The holders that one block names.
fn holders(block: &Block) -> Vec<Holder> {
    let headed = column(block);
    // Each span with where its mark stands in the block's text.
    let marks: Vec<(usize, u32, &str)> = block
        .text
        .match_indices(SPAN)
        .zip(&block.spans)
        .map(|((at, _), (line, span))| (at, *line, span.as_str()))
        .collect();
    let mut found = Vec::new();
    let mut reading = Reading::default();
    let mut from = 0;
    let mut stood = None;
    for (index, &(at, line, span)) in marks.iter().enumerate() {
        if let Some(wanted) = headed
            && let Some((bars, opens)) = cell(block, at, line)
            && stood != Some((line, bars))
        {
            // The first span of a cell: one of the words' column holds
            // from its start.
            stood = Some((line, bars));
            reading = Reading {
                holds: bars == wanted,
                opens: true,
                listed: None,
            };
            from = opens;
        }
        let gap = block.text.get(from..at).unwrap_or_default();
        from = at + SPAN.len_utf8();
        if let Some(given) = reading.take(gap)
            && let Some(name) = function_name(span)
            && !of_another_file(block, &marks, index)
        {
            found.push(Holder {
                line,
                name: name.to_owned(),
                given,
            });
        }
    }
    found
}

/// Whether `text`, in small letters, holds the words as words of their own:
/// no letter or digit directly before them, and none directly after. The
/// words are prose, so a `_` beside them parts them as any mark does, where
/// it would be a part of a name.
fn said(text: &str) -> bool {
    text.match_indices(WORDS).any(|(at, _)| {
        let before = text.get(..at).and_then(|head| head.chars().next_back());
        let after = text
            .get(at + WORDS.len()..)
            .and_then(|rest| rest.chars().next());
        !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(char::is_alphanumeric)
    })
}

/// Whether `text` ends with `words` as words of their own, whatever white
/// space follows them.
fn after(text: &str, words: &str) -> bool {
    text.trim_end()
        .strip_suffix(words)
        .is_some_and(|before| !before.ends_with(char::is_alphanumeric))
}

/// Whether the span at `index` of `marks` stands before `of` and a span
/// that is a path of no Rust or Python file.
fn of_another_file(block: &Block, marks: &[(usize, u32, &str)], index: usize) -> bool {
    let (Some(&(at, ..)), Some(&(next, _, path))) = (marks.get(index), marks.get(index + 1)) else {
        return false;
    };
    let between = block.text.get(at + SPAN.len_utf8()..next);
    let path = path.trim();
    between.is_some_and(|between| after(between, OF))
        && path.contains(['.', '/'])
        && comment_of(path).is_none()
}

/// Returns the name that a code span holds, when the span has the form of
/// a function's name of two words or more: a code name ([`code_name`])
/// that opens with a small letter and holds no capital.
fn function_name(span: &str) -> Option<&str> {
    code_name(span).filter(|name| {
        name.starts_with(|c: char| c.is_ascii_lowercase())
            && !name.contains(|c: char| c.is_ascii_uppercase())
    })
}

/// Returns the column that the words head, when `block` is a table: how
/// many `|` stand before the cell of its first line that holds the words
/// alone. A table is a block whose second line is a rule of `|`, `-` and
/// `:`.
fn column(block: &Block) -> Option<usize> {
    let rule = row(block, block.line.saturating_add(1))?.0.trim();
    let ruled = rule.contains('-') && rule.chars().all(|c| matches!(c, '|' | '-' | ':' | ' '));
    let heading = row(block, block.line)?.0;
    heading
        .split('|')
        .position(|cell| cell.trim().eq_ignore_ascii_case(WORDS))
        .filter(|_| ruled)
}

/// Returns the cell that the byte `at` of `block`, on `line`, stands in:
/// how many `|` stand before it on its line, and the byte at which the
/// cell's text starts.
fn cell(block: &Block, at: usize, line: u32) -> Option<(usize, usize)> {
    let start = row(block, line)?.1;
    let before = block.text.get(start..at)?;
    let opens = before.rfind('|').map_or(start, |bar| start + bar + 1);
    Some((before.matches('|').count(), opens))
}

/// Returns the text of `block` that stands on `line`, and the byte of the
/// block's text at which it starts.
fn row(block: &Block, line: u32) -> Option<(&str, usize)> {
    let start = block.pieces.iter().find(|(_, on)| *on == line)?.0;
    let end = block
        .pieces
        .iter()
        .find(|(_, on)| *on > line)
        .map_or(block.text.len(), |(at, _)| *at);
    Some((block.text.get(start..end)?, start))
}

/// Returns each lint that a table of `[workspace.lints]` in `manifest`,
/// the root's, names; none when the text is no TOML or holds no such table.
fn lints(manifest: &str) -> BTreeSet<String> {
    let Ok(document) = DeTable::parse(manifest) else {
        return BTreeSet::new();
    };
    let tools = document
        .get_ref()
        .get("workspace")
        .and_then(table)
        .and_then(|workspace| workspace.get("lints"))
        .and_then(table);
    tools
        .into_iter()
        .flat_map(|tools| tools.values())
        .filter_map(table)
        .flat_map(|named| named.keys())
        .map(|key| key.get_ref().to_string())
        .collect()
}

/// Returns the table that `value` is, when it is one.
fn table<'v, 't>(value: &'v Spanned<DeValue<'t>>) -> Option<&'v DeTable<'t>> {
    if let DeValue::Table(table) = value.get_ref() {
        Some(table)
    } else {
        None
    }
}

#[cfg(test)]
mod tests;
