// SPDX-License-Identifier: MIT OR Apache-2.0
//! The part of `GUIDE-001` that reads what a guide names as holding a rule:
//! a test, another function, or a lint of the workspace.
//!
//! A guide says what holds a rule after the words `held by`, in either
//! case, or in the column of a table that those words head. On the line
//! where the words stand, each code span after them names a function or a
//! lint when it is one identifier in small letters, digits and `_`, opening
//! with a letter and holding a `_`, with `()` after it or nothing; and so
//! does each such span in a cell of the column ([`named`]). A table is a
//! paragraph whose second line is a rule of `|`, `-` and `:`, as the
//! parser, which reads no extension, gives it; a cell is counted by the
//! `|` before it on its line.
//!
//! A name resolves when a Rust or Python file of the tree holds `fn` or
//! `def` and then that name: a test, or a function that tests call, such
//! as a law or a check of a suite. A file under `upstream/` defines none,
//! since the copies there are other projects'. It resolves too when a
//! table of `[workspace.lints]` in the root manifest names a lint so. A
//! name that ends with `_` is the opening of names, as a guide writes for
//! the tests whose names open alike: it resolves when a function's name
//! opens with it ([`Names`]).
//!
//! Not judged: a span of another form, a path, a lint id, a name with a
//! capital or `::`, or a word with no `_`, which the other parts of the
//! lint read, or none does; a span before the words, on another line than
//! theirs, or in another column than theirs; and anything in a code block
//! or in front matter, which hold no code span. Not told apart: a function
//! that only a comment or a string of a source holds resolves, and a `|`
//! that a cell escapes counts as one that parts two cells. That the test
//! which a guide names does hold the rule is for a review to read.

use std::collections::BTreeSet;
use std::path::Path;

use pulldown_cmark::Options;
use toml::Spanned;
use toml::de::{DeTable, DeValue};

use crate::context::Context;
use crate::finding::Finding;
use crate::stages::guides::class::within;
use crate::stages::guides::markdown::blocks::{self, Block, SPAN};
use crate::stages::guides::tree::Tree;
use crate::system::System;
use crate::upstream;

/// The words after which a guide names what holds a rule, in small letters.
const WORDS: &str = "held by";

/// What a name that resolves to nothing does instead.
const FIX: &str = "Name the test, the function or the lint as its source spells it; where nothing holds the rule, say so in words";

/// Holds the names that a guide may give as holding a rule.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Names {
    /// Each name that follows `fn` in a Rust file of the tree, or `def` in
    /// a Python one, outside `upstream/`.
    pub functions: BTreeSet<String>,
    /// Each lint that a table of `[workspace.lints]` in the root manifest
    /// names.
    pub lints: BTreeSet<String>,
}

impl Names {
    /// Reads the names of the tree of `context`: a file that cannot be
    /// read gives none, and neither does a root manifest that is no TOML.
    #[must_use]
    pub fn read(tree: &Tree, context: &Context, system: &dyn System) -> Self {
        let mut functions = BTreeSet::new();
        for path in &tree.entries {
            let ending = Path::new(path)
                .extension()
                .and_then(|ending| ending.to_str());
            let keyword = if ending == Some("rs") {
                "fn"
            } else if ending == Some("py") || ending == Some("pyi") {
                "def"
            } else {
                continue;
            };
            if within(path, upstream::FOLDER) {
                continue;
            }
            if let Ok(text) = system.read(&context.root.join(path)) {
                functions.extend(defined(&text, keyword));
            }
        }
        let lints = system
            .read(&context.root.join("Cargo.toml"))
            .map_or_else(|_| BTreeSet::new(), |manifest| lints(&manifest));
        Self { functions, lints }
    }

    /// Returns whether `name` is a function's or a lint's; or, when it ends
    /// with `_`, whether a function's name opens with it.
    #[must_use]
    pub fn holds(&self, name: &str) -> bool {
        if name.ends_with('_') {
            return self.functions.iter().any(|held| held.starts_with(name));
        }
        self.functions.contains(name) || self.lints.contains(name)
    }
}

/// Returns each name that `text`, a guide read with the parser's
/// `options`, gives as holding a rule, with its line.
#[must_use]
pub fn named(text: &str, options: Options) -> Vec<(u32, String)> {
    let mut found = Vec::new();
    for block in blocks::read(text, options) {
        // Where the words stand in the block's text, with the line of each.
        let said: Vec<(usize, u32)> = block
            .text
            .to_ascii_lowercase()
            .match_indices(WORDS)
            .filter(|(at, _)| whole(&block.text, *at))
            .map(|(at, _)| (at, block.line_at(at)))
            .collect();
        let headed = column(&block);
        for ((at, _), (line, span)) in block.text.match_indices(SPAN).zip(&block.spans) {
            let after = said.iter().rev().find(|(words, _)| *words < at);
            let on_their_line = after.is_some_and(|(_, on)| on == line);
            let in_their_column =
                headed.is_some_and(|wanted| bars_before(&block, at, *line) == Some(wanted));
            if (on_their_line || in_their_column)
                && let Some(name) = function_name(span)
            {
                found.push((*line, name.to_owned()));
            }
        }
    }
    found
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
/// its text.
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

/// Returns `GUIDE-001`'s findings for the names `asked` of the guide at
/// `path` that `names` does not hold.
#[must_use]
pub fn unmet(path: &str, asked: &[(u32, String)], names: &Names) -> Vec<Finding> {
    asked
        .iter()
        .filter(|(_, name)| !names.holds(name))
        .map(|(line, name)| {
            let message = if name.ends_with('_') {
                format!(
                    "`{name}` is given after `{WORDS}` as the opening of names, and no function's name opens with it in a Rust or Python file of the repository, outside `{}/`",
                    upstream::FOLDER
                )
            } else {
                format!(
                    "`{name}` is named after `{WORDS}`, and nothing of that name is there: no Rust or Python file of the repository, outside `{}/`, defines a function `{name}`, and `[workspace.lints]` of the root `Cargo.toml` names no such lint",
                    upstream::FOLDER
                )
            };
            Finding::new(super::LINT, path, *line, &message, FIX)
        })
        .collect()
}

/// Whether the words at the byte `at` of `text` stand as words of their
/// own: no letter or digit directly before them, and none directly after.
fn whole(text: &str, at: usize) -> bool {
    let before = text.get(..at).and_then(|head| head.chars().next_back());
    let after = text
        .get(at + WORDS.len()..)
        .and_then(|rest| rest.chars().next());
    !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(char::is_alphanumeric)
}

/// Returns the name that a code span holds, when the span has the form of
/// a function's name of two words or more: small letters, digits and `_`,
/// opening with a letter and holding a `_`, with `()` after it or nothing.
fn function_name(span: &str) -> Option<&str> {
    let name = span.trim();
    let name = name.strip_suffix("()").unwrap_or(name);
    let small = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_';
    (name.starts_with(|c: char| c.is_ascii_lowercase())
        && name.contains('_')
        && name.chars().all(small))
    .then_some(name)
}

/// Whether `character` may stand in an identifier.
fn part(character: char) -> bool {
    character.is_alphanumeric() || character == '_'
}

/// Returns each name that follows `keyword`, `fn` or `def`, and white
/// space in `text`, where the keyword stands as a word of its own.
fn defined(text: &str, keyword: &str) -> Vec<String> {
    text.match_indices(keyword)
        .filter_map(|(at, _)| {
            let before = text.get(..at).and_then(|head| head.chars().next_back());
            let rest = text.get(at + keyword.len()..)?;
            let name: String = rest.trim_start().chars().take_while(|c| part(*c)).collect();
            let apart = rest.starts_with(char::is_whitespace) && !before.is_some_and(part);
            (apart && !name.is_empty()).then_some(name)
        })
        .collect()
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
