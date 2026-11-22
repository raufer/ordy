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
        let own = sources(tree, context, system, folder);
        let path = hub_path(folder);
        let part = if folder.is_empty() {
            "the repository".to_owned()
        } else {
            format!("`{folder}/`")
        };
        for (line, stands, name) in named {
            let (held, lacks) = match stands {
                Stands::Elsewhere => (
                    &*everywhere.get_or_insert_with(|| sources(tree, context, system, "")),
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

/// The lines that are no comment of every source of the part in `folder`,
/// outside its tests: one text for each Rust or Python file.
fn sources(tree: &Tree, context: &Context, system: &dyn System, folder: &str) -> Vec<String> {
    let under = if folder.is_empty() {
        String::new()
    } else {
        format!("{folder}/")
    };
    tree.entries
        .iter()
        .filter(|path| path.starts_with(&under) && !of_tests(path))
        .filter_map(|path| {
            let extension = Path::new(path.as_str()).extension()?;
            let comment = if extension == "rs" {
                "//"
            } else if extension == "py" || extension == "pyi" {
                "#"
            } else {
                return None;
            };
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

/// Whether `text` holds `name` as a whole identifier: a run of ASCII
/// letters, digits and `_` that is the name and no more.
#[must_use]
pub fn holds(text: &str, name: &str) -> bool {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .any(|word| word == name)
}

#[cfg(test)]
mod tests;
