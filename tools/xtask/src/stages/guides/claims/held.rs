// SPDX-License-Identifier: MIT OR Apache-2.0
//! The part of `GUIDE-001` that reads what a guide names as holding a rule.
//!
//! **What is read.** A guide says what holds a rule after the words `held
//! by`, in either case, or in the cells of the column of a table that those
//! words head. On the line where the words stand, every code span after
//! them is read, and so is every code span in a cell of that column, when
//! it has the form of a name: one identifier in small letters, digits and
//! `_`, opening with a letter and holding a `_`, with `()` after it or
//! nothing ([`named`]). A name that ends with `_` is the opening of names,
//! as a guide writes for the tests whose names open alike. A path, a lint
//! id, a name with a capital or with `::`, as a lint written with its tool
//! is, and a word with no `_` are the other parts' to read, or no one's. A
//! table is a paragraph whose second line is a rule of `|`, `-` and `:`, as
//! the parser, which reads no extension, gives it, and a cell is counted by
//! the `|` before it on its line.
//!
//! **What is a file's.** A name that stands before `of` and a path that is
//! no Rust or Python file is a key of that file, and so is each name that a
//! comma, `and` or `or` joins to it from before: `root_package` and
//! `containers` of `pyproject.toml`. A key is not looked up at all, in its
//! file or elsewhere: its file is named as the guide's writer names it, by
//! its name alone or from any folder, and a key is spelled as its file's
//! format spells it, so no one reading finds every key that is there.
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
//! **What is refused though it is true,** each with the way to write it. A
//! name after the words, on their line, that is no code, no lint of the
//! table and no key with its file, such as a setting's name in the
//! sentence after: it is written before `of` and its file, on a line of its
//! own, or with no code span. A lint that only a group or the compiler
//! denies: it is written with its tool, as `clippy::…`, or named in the
//! table. A test whose name a macro builds from parts, which no line of
//! code holds whole: the guide names the file of the macro's tests.
//!
//! **What it misses.** A holder on another line than the words', or
//! before them. A test that is joined, from before, to a key and its file.
//! A name that a string holds, or a second file: it resolves while any
//! line of code holds it, so a test renamed in one file is not found while
//! another file defines its name or a test names it in a text. An opening
//! as short as `a_`. A `|` that a cell escapes, which counts as one that
//! parts two cells. And whether the test that a guide names does hold the
//! rule, which a review reads.

use std::collections::BTreeSet;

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

/// The word between a key and the file that it is a key of.
const OF: &str = "of";

/// What joins a key to the key after it.
const JOINS: [&str; 5] = [",", "and", ", and", "or", ", or"];

/// What a holder that resolves to nothing does instead.
const FIX: &str = "Name the test, the function or the lint as its source spells it. Write a key or a setting before `of` and its file, as a key of `pyproject.toml`; a lint that the table does not name, with its tool, as `clippy::…`; and a name that is no code, on a line of its own or with no code span. Where nothing holds the rule, say so in words";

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

/// Holds what the tree answers to the guides' holders.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Names {
    /// Each name that a holder gives whole and that a line of code holds:
    /// a line that is no comment of a Rust or Python file of the tree,
    /// outside `upstream/`.
    pub whole: BTreeSet<String>,
    /// Each opening that a holder gives and that an identifier of such a
    /// line opens with.
    pub opened: BTreeSet<String>,
    /// Each lint that a table of `[workspace.lints]` in the root manifest
    /// names.
    pub lints: BTreeSet<String>,
}

impl Names {
    /// Reads, of the tree of `context`, what `asked` asks for, in one
    /// reading of its code: a file that cannot be read answers nothing, and
    /// neither does a root manifest that is no TOML.
    #[must_use]
    pub fn read(tree: &Tree, context: &Context, system: &dyn System, asked: &[&Holder]) -> Self {
        let of = |given: Given| -> BTreeSet<&str> {
            let wanted = asked.iter().filter(|holder| holder.given == given);
            wanted.map(|holder| holder.name.as_str()).collect()
        };
        let (wholes, openings) = (of(Given::Whole), of(Given::Opening));
        let (mut whole, mut opened) = (BTreeSet::new(), BTreeSet::new());
        let ours = |path: &str| !within(path, upstream::FOLDER);
        for source in sources(tree, context, system, ours) {
            for word in underscored(&source) {
                if wholes.contains(word) {
                    whole.insert(word.to_owned());
                }
                let opens = openings
                    .iter()
                    .filter(|opening| word.starts_with(**opening));
                opened.extend(opens.map(|opening| (*opening).to_owned()));
            }
        }
        let lints = system
            .read(&context.root.join("Cargo.toml"))
            .map_or_else(|_| BTreeSet::new(), |manifest| lints(&manifest));
        Self {
            whole,
            opened,
            lints,
        }
    }

    /// Returns whether the tree holds `holder`: its name whole, as an
    /// identifier or as a lint; or, for an opening, an identifier that opens
    /// with it.
    #[must_use]
    pub fn holds(&self, holder: &Holder) -> bool {
        let name = holder.name.as_str();
        match holder.given {
            Given::Whole => self.whole.contains(name) || self.lints.contains(name),
            Given::Opening => self.opened.contains(name),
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
                    "`{name}` stands where the guide says what holds a rule, and nothing of that name is there: no line of code in a Rust or Python file of the repository, outside `{folder}/`, holds `{name}`, and `[workspace.lints]` of the root `Cargo.toml` names no such lint"
                ),
                Given::Opening => format!(
                    "`{name}` stands where the guide says what holds a rule, as the opening of names, and no identifier in a line of code in a Rust or Python file of the repository, outside `{folder}/`, opens with it"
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

/// The holders that one block names.
fn holders(block: &Block) -> Vec<Holder> {
    let headed = column(block);
    let lowered = block.text.to_ascii_lowercase();
    // Where the words stand in the block's text, with the line of each.
    let said: Vec<(usize, u32)> = lowered
        .match_indices(WORDS)
        .filter(|(at, _)| whole(&lowered, *at))
        .map(|(at, _)| (at, block.line_at(at)))
        .collect();
    // Each span with where its mark stands in the block's text.
    let marks: Vec<(usize, u32, &str)> = block
        .text
        .match_indices(SPAN)
        .zip(&block.spans)
        .map(|((at, _), (line, span))| (at, *line, span.as_str()))
        .collect();
    let mut found = Vec::new();
    for (index, &(at, line, span)) in marks.iter().enumerate() {
        let after_the_words = said.iter().any(|(words, on)| *words < at && *on == line);
        let in_their_column = headed.is_some() && headed == bars_before(block, at, line);
        if (after_the_words || in_their_column)
            && let Some(name) = function_name(span)
            && !of_a_file(block, &marks, index)
        {
            let given = if name.ends_with('_') {
                Given::Opening
            } else {
                Given::Whole
            };
            found.push(Holder {
                line,
                name: name.to_owned(),
                given,
            });
        }
    }
    found
}

/// Whether the words at the byte `at` of `text` stand as words of their
/// own: no letter or digit directly before them, and none directly after.
/// The words are prose, so a `_` beside them parts them as any mark does,
/// where it would be a part of a name.
fn whole(text: &str, at: usize) -> bool {
    let before = text.get(..at).and_then(|head| head.chars().next_back());
    let after = text
        .get(at + WORDS.len()..)
        .and_then(|rest| rest.chars().next());
    !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(char::is_alphanumeric)
}

/// Whether the span at `index` of `marks` is a key of a file: it stands
/// before `of` and a span that is a path of no Rust or Python file, or a
/// comma, `and` or `or` joins it to a span that is such a key.
fn of_a_file(block: &Block, marks: &[(usize, u32, &str)], index: usize) -> bool {
    let mut at = index;
    while let (Some(&(here, ..)), Some(&(next, _, path))) = (marks.get(at), marks.get(at + 1)) {
        let between = block.text.get(here + SPAN.len_utf8()..next);
        let between = between.unwrap_or_default();
        let before_of = between
            .trim_end()
            .strip_suffix(OF)
            .is_some_and(|before| !before.ends_with(char::is_alphanumeric));
        if before_of {
            let path = path.trim();
            return path.contains(['.', '/']) && comment_of(path).is_none();
        }
        if !JOINS.contains(&between.trim()) {
            return false;
        }
        at += 1;
    }
    false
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

/// Returns how many `|` stand on `line` of `block` before the byte `at` of
/// its text: the cell that the byte stands in.
fn bars_before(block: &Block, at: usize, line: u32) -> Option<usize> {
    let start = row(block, line)?.1;
    Some(block.text.get(start..at)?.matches('|').count())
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
