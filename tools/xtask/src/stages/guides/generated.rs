// SPDX-License-Identifier: MIT OR Apache-2.0
//! The one way a hub's generated lines are written: its first line, and its
//! map, between the markers of [`markdown`]. `cargo xtask gen` writes them
//! through the example `hubs`, and `GUIDE-003` reads the same rendering to
//! find a stale one.
//!
//! A hub's first line is its part's own line ([`Source`]), where the part
//! has one: it takes the place of the hub's first line where the hub opens
//! with a line of text, and is put above what the hub holds where it opens
//! with a blank line, a heading or anything else, so that no line written by
//! hand is lost. A hub that is a symbolic link is never written: the
//! generator stops there and says so. Its map holds one line for each child, the places whose nearest
//! place above is the hub's: ``- [`<child>/`](<child>/AGENTS.md): <line>``,
//! linking the child's hub where it has one, and taking the child's own
//! line, or else the first line of its hub, with its first letter made small
//! where it opens a word of small letters. Text written by hand stands
//! outside the markers.

use crate::context::Context;
use crate::r#gen::command::Mode;
use crate::stages::guides::markdown;
use crate::stages::guides::tree::{HUB, Source, Tree, hub_path};
use crate::system::System;

/// Holds what the hubs' generator reports: one line for each stale hub, and
/// the exit that the lines earn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    /// `wrote <path>` or `stale <path>` for each stale hub, each path from
    /// the top, in the order of the hubs' folders.
    pub lines: Vec<String>,
    /// `1` when a hub was found stale and not written, else `0`.
    pub exit: u8,
}

/// Writes each stale hub of `tree`, or under [`Mode::Check`] writes nothing,
/// and returns what the generator reports to `cargo xtask gen`.
///
/// # Errors
///
/// Returns what happened, as a sentence's body, when a hub cannot be written.
pub fn report(
    tree: &Tree,
    context: &Context,
    system: &dyn System,
    mode: Mode,
) -> Result<Report, String> {
    let mut lines = Vec::new();
    for (folder, text) in stale(tree) {
        let path = hub_path(&folder);
        match mode {
            Mode::Write if tree.links.contains(&folder) => {
                return Err(format!(
                    "the hub `{path}` is a symbolic link, and nothing is written through a link"
                ));
            }
            Mode::Write => {
                system
                    .write(&context.root.join(&path), &text)
                    .map_err(|why| format!("the hub `{path}` cannot be written: {why}"))?;
                lines.push(format!("wrote {path}"));
            }
            Mode::Check => lines.push(format!("stale {path}")),
        }
    }
    let exit = match mode {
        Mode::Check if !lines.is_empty() => 1,
        Mode::Check | Mode::Write => 0,
    };
    Ok(Report { lines, exit })
}

/// Returns the first line of the hub in `folder` as its part gives it;
/// `None` when the part has no line of its own, and the line is written by
/// hand, or when its source holds no line.
#[must_use]
pub fn first_line<'t>(tree: &'t Tree, folder: &str) -> Option<&'t str> {
    tree.sources.get(folder).and_then(Source::line)
}

/// Returns the lines of the map of the hub in `folder`, one for each child.
#[must_use]
pub fn map(tree: &Tree, folder: &str) -> Vec<String> {
    tree.children(folder)
        .iter()
        .map(|child| {
            let name = if folder.is_empty() {
                child.as_str()
            } else {
                child
                    .strip_prefix(folder)
                    .and_then(|rest| rest.strip_prefix('/'))
                    .unwrap_or(child)
            };
            let shown = if tree.hubs.contains_key(child) {
                format!("- [`{name}/`]({name}/{HUB})")
            } else {
                format!("- `{name}/`")
            };
            let line = first_line(tree, child).or_else(|| hub_line(tree, child));
            match line {
                Some(line) => format!("{shown}: {}", small(line)),
                None => shown,
            }
        })
        .collect()
}

/// Returns the hub in `folder` with its generated lines as the tree gives
/// them, or `None` when they already are. The first line is written where
/// the part has a line of its own, and the map where the hub has a child and
/// its markers close; anything else is `GUIDE-003`'s to report.
#[must_use]
pub fn regenerated(tree: &Tree, folder: &str) -> Option<String> {
    let text = tree.hubs.get(folder)?;
    let mut now = text.clone();
    if let Some(line) = first_line(tree, folder) {
        now = with_first_line(&now, line);
    }
    let lines = map(tree, folder);
    if !lines.is_empty() {
        now = markdown::rewritten(&now, &lines).unwrap_or(now);
    }
    (now != *text).then_some(now)
}

/// Returns each hub with a class whose generated lines are stale, by its
/// folder, with its text as `cargo xtask gen` writes it.
#[must_use]
pub fn stale(tree: &Tree) -> Vec<(String, String)> {
    tree.hubs
        .keys()
        .filter(|folder| tree.class(folder).is_some())
        .filter_map(|folder| regenerated(tree, folder).map(|text| (folder.clone(), text)))
        .collect()
}

/// `text` with `line` as its first line. Where `text` opens with a line of
/// text, that line is the header that `line` replaces, and the rest stays as
/// it was. Where it opens with anything else, a blank line or a heading, the
/// line is put above it whole, with one blank line between them.
fn with_first_line(text: &str, line: &str) -> String {
    if !markdown::read(text).opens_with_text {
        let gap = if text.is_empty() || text.starts_with('\n') {
            ""
        } else {
            "\n"
        };
        return format!("{line}\n{gap}{text}");
    }
    match text.split_once('\n') {
        Some((_, rest)) => format!("{line}\n{rest}"),
        None => format!("{line}\n"),
    }
}

/// The first line of the hub in `folder`, where the hub opens with a line
/// of text.
fn hub_line<'t>(tree: &'t Tree, folder: &str) -> Option<&'t str> {
    let text = tree.hubs.get(folder)?;
    markdown::read(text)
        .opens_with_text
        .then(|| text.lines().next())
        .flatten()
}

/// `line` with its first letter made small where it opens a word of small
/// letters, so that it reads after a colon: `The x` gives `the x`, `A y`
/// gives `a y`, and `API` stays.
fn small(line: &str) -> String {
    let mut chars = line.chars();
    let (Some(first), second) = (chars.next(), line.chars().nth(1)) else {
        return line.to_owned();
    };
    if second.is_some_and(|c| c.is_uppercase() || c.is_ascii_digit()) {
        return line.to_owned();
    }
    first.to_lowercase().chain(chars).collect()
}

#[cfg(test)]
mod tests;
