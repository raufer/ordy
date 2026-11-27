// SPDX-License-Identifier: MIT OR Apache-2.0
//! `WORD-002`: a name in a code span under a hub's `## Language` that has a
//! code name's form is an identifier of the sources that its statement
//! names, so that a hub's words are the code's.
//!
//! A span has a code name's form when it is one identifier, ASCII letters,
//! digits and `_`, not opening with a digit, with `()` after it or nothing,
//! and holds a capital letter or a `_`: `GENERATORS`, `Outcome`,
//! `next_actions`. A plain word in small letters, such as a command, a key
//! of one word or a folder's name, is not judged, since nothing tells it
//! from a word; neither is a path, nor a name with `::`, which `GUIDE-001`
//! resolves.
//!
//! The statement that the name stands in says where it is held
//! ([`Stands`]): under `Owns`, and under no statement, in the part's own
//! sources, the Rust and Python files under the hub's folder, a stub among
//! the Python ones; under `Reads
//! from` or `Translates at`, in a source anywhere in the tree, since the
//! name is another part's; under `Never says` or `Synonyms to avoid`, it is
//! not judged, since it is a name that the part keeps out. A source is a
//! file of the tree, which holds what git holds
//! ([`crate::stages::guides::tree`]), outside the tests ([`of_tests`]). A
//! name resolves when a line of a source that is no comment holds it as a
//! whole identifier: a line that opens with `//`, or with `#` in Python, is
//! not read. Not held apart, until the reader of syntax serves this lint: a
//! name that only a string or a comment after code holds resolves, and so
//! does a name that only a test written inside a source file holds.

use std::path::Path;

use pulldown_cmark::Options;

use crate::context::Context;
use crate::finding::Finding;
use crate::stages::guides::Scope;
use crate::stages::guides::markdown::blocks;
use crate::stages::guides::tree::{Tree, hub_path, of_tests};
use crate::stages::guides::words::{self, Stands};
use crate::system::System;

/// The lint's id.
pub const LINT: &str = "WORD-002";

/// Returns `WORD-002`'s findings over the hubs that `scope` judges.
#[must_use]
pub fn findings(
    tree: &Tree,
    scope: &Scope,
    context: &Context,
    system: &dyn System,
) -> Vec<Finding> {
    let mut found = Vec::new();
    // The sources of the whole tree, read once, when a name asks for them.
    let mut everywhere: Option<Vec<String>> = None;
    for (folder, text) in tree.hubs.iter().filter(|(folder, _)| scope.covers(folder)) {
        let Some(language) = words::read(&blocks::read(text, Options::empty())) else {
            continue;
        };
        let named: Vec<(u32, Stands, &str)> = language
            .spans
            .iter()
            .filter(|(_, stands, _)| *stands != Stands::KeptOut)
            .filter_map(|(line, stands, span)| code_name(span).map(|name| (*line, *stands, name)))
            .collect();
        if named.is_empty() {
            continue;
        }
        let under = if folder.is_empty() {
            String::new()
        } else {
            format!("{folder}/")
        };
        let own = sources(tree, context, system, |path| {
            path.starts_with(&under) && !of_tests(path)
        });
        let path = hub_path(folder);
        let part = if folder.is_empty() {
            "the repository".to_owned()
        } else {
            format!("`{folder}/`")
        };
        for (line, stands, name) in named {
            let (held, lacks) = match stands {
                Stands::Elsewhere => (
                    &*everywhere.get_or_insert_with(|| sources(tree, context, system, |path| !of_tests(path))),
                    "stands where the hub names another part's code, and no source of the repository, outside its tests, holds it as an identifier".to_owned(),
                ),
                Stands::Own | Stands::KeptOut => (
                    &own,
                    format!("and no source of this hub's part, {part} outside its tests, holds it as an identifier"),
                ),
            };
            if !held.iter().any(|source| holds(source, name)) {
                found.push(Finding::new(
                    LINT,
                    &path,
                    line,
                    &format!("`{name}`, under `## Language`, has a code name's form, {lacks}"),
                    "Name the item as the code spells it; or, when the word names no code, write it without the code span",
                ));
            }
        }
    }
    found
}

/// Returns the name that a code span holds, when the span has a code
/// name's form.
#[must_use]
pub fn code_name(span: &str) -> Option<&str> {
    let name = span.trim();
    let name = name.strip_suffix("()").unwrap_or(name);
    let identifier = name
        .chars()
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic() || first == '_')
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    let marked = name.contains('_') || name.chars().any(|c| c.is_ascii_uppercase());
    let lettered = name.chars().any(|c| c.is_ascii_alphabetic());
    (identifier && marked && lettered).then_some(name)
}

/// Returns what opens a comment line in the file at `path`, when its name
/// ends as a source's does: `//` for a Rust file, `#` for a Python file or
/// a stub of one; `None` for any other file.
#[must_use]
pub fn comment_of(path: &str) -> Option<&'static str> {
    let extension = Path::new(path).extension()?;
    if extension == "rs" {
        Some("//")
    } else if extension == "py" || extension == "pyi" {
        Some("#")
    } else {
        None
    }
}

/// Returns the lines that are no comment of every source of the tree that
/// `kept` keeps by its path: one text for each Rust or Python file. A line
/// that opens with its file's comment mark is not read, and a file that
/// cannot be read gives none.
pub fn sources(
    tree: &Tree,
    context: &Context,
    system: &dyn System,
    kept: impl Fn(&str) -> bool,
) -> Vec<String> {
    tree.entries
        .iter()
        .filter(|path| kept(path))
        .filter_map(|path| {
            let comment = comment_of(path)?;
            let text = system.read(&context.root.join(path)).ok()?;
            Some(
                text.lines()
                    .filter(|line| !line.trim_start().starts_with(comment))
                    .collect::<Vec<_>>()
                    .join("\n"),
            )
        })
        .collect()
}

/// Whether `byte` may stand in an identifier: an ASCII letter, a digit or
/// `_`, as [`code_name`] reads a name that a guide gives. The reader of doc
/// tests admits any letter in a name, since it reads the names of Rust's
/// own text, and a guide's code name is ASCII.
const fn of_an_identifier(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

/// Returns each identifier of `text`: a run of ASCII letters, digits and
/// `_`, whole.
pub fn identifiers(text: &str) -> impl Iterator<Item = &str> {
    text.as_bytes()
        .split(|byte| !of_an_identifier(*byte))
        .filter(|word| !word.is_empty())
        .filter_map(|word| std::str::from_utf8(word).ok())
}

/// Returns each identifier of `text` that holds a `_`, in order: those of
/// [`identifiers`], found from the first `_` of each, so that a reader of a
/// whole tree's code looks at the bytes of such identifiers alone.
pub fn underscored(text: &str) -> impl Iterator<Item = &str> {
    let bytes = text.as_bytes();
    let outside = |byte: &u8| !of_an_identifier(*byte);
    let mut read = 0;
    text.match_indices('_').filter_map(move |(at, _)| {
        if at < read {
            // A later `_` of the identifier that was last given.
            return None;
        }
        let start = (bytes.get(..at)?.iter().rposition(outside)).map_or(0, |before| before + 1);
        let end = (bytes.get(at..)?.iter().position(outside)).map_or(bytes.len(), |end| at + end);
        read = end;
        text.get(start..end)
    })
}

/// Whether `text` holds `name` as a whole identifier: one of
/// [`identifiers`] that is the name and no more.
#[must_use]
pub fn holds(text: &str, name: &str) -> bool {
    identifiers(text).any(|word| word == name)
}

#[cfg(test)]
mod tests;
