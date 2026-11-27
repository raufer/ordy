// SPDX-License-Identifier: MIT OR Apache-2.0
//! The guides that are no hub: each skill's index and its references, the
//! patterns, and the rule cards, found by their place in the walk of the
//! tree.
//!
//! A skill is a folder of `.agents/skills/`. Its index is the file
//! `SKILL.md` directly in it, and every other Markdown file under it is a
//! reference, wherever it lies. A pattern is a Markdown file under
//! `.agents/patterns/`, and a rule card one under `.claude/rules/`. A
//! Markdown file is one whose name ends `.md`. A file directly in
//! `.agents/skills/` belongs to no skill, and is no guide.
//!
//! The project's own files at the top ([`TOP_FILES`]) are no guide either,
//! and are read beside the guides for `GUIDE-001` alone ([`top_files`]):
//! what such a file names resolves as a guide's does, and no other lint on
//! a guide judges one.

use pulldown_cmark::Options;

use crate::context::Context;
use crate::finding::ToolFailure;
use crate::stages::guides::tree::Tree;
use crate::system::System;

/// The folder of the skills, from the top.
pub const SKILLS: &str = ".agents/skills";

/// The folder of the patterns, from the top.
pub const PATTERNS: &str = ".agents/patterns";

/// The folder of the rule cards, from the top.
pub const CARDS: &str = ".claude/rules";

/// The name of a skill's index.
pub const INDEX: &str = "SKILL.md";

/// The project's own files at the top, which `GUIDE-001` reads.
pub const TOP_FILES: [&str; 5] = [
    "CONTRIBUTING.md",
    "GOVERNANCE.md",
    "README.md",
    "REVIEW.md",
    "SECURITY.md",
];

/// What a file's name ends with when it is Markdown.
pub const MARKDOWN: &str = ".md";

/// Names what a guide is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A hub.
    Hub,
    /// A skill's index.
    Index,
    /// A reference of a skill.
    Reference,
    /// A pattern.
    Pattern,
    /// A rule card.
    Card,
    /// A file of the project at the top, read by `GUIDE-001` alone.
    TopFile,
}

/// Holds one guide.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Guide {
    /// Its path, from the top.
    pub path: String,
    /// What it is.
    pub kind: Kind,
    /// Its text.
    pub text: String,
}

impl Guide {
    /// Returns a hub, at `path`, as a guide.
    #[must_use]
    pub fn hub(path: &str, text: &str) -> Self {
        Self {
            path: path.to_owned(),
            kind: Kind::Hub,
            text: text.to_owned(),
        }
    }

    /// Returns the options that the parser reads this guide with: an index
    /// opens with front matter, and no other guide has any.
    #[must_use]
    pub fn options(&self) -> Options {
        match self.kind {
            Kind::Index => Options::ENABLE_YAML_STYLE_METADATA_BLOCKS,
            Kind::Hub | Kind::Reference | Kind::Pattern | Kind::Card | Kind::TopFile => {
                Options::empty()
            }
        }
    }

    /// Returns the folder that the guide lies in, from the top.
    #[must_use]
    pub fn folder(&self) -> &str {
        self.path.rsplit_once('/').map_or("", |(folder, _)| folder)
    }

    /// Returns the name of the skill that the guide is part of, when it is
    /// an index or a reference.
    #[must_use]
    pub fn skill(&self) -> Option<&str> {
        skill_of(&self.path)
    }
}

/// Returns the name of the skill whose folder holds `path`.
#[must_use]
pub fn skill_of(path: &str) -> Option<&str> {
    folder_of(path, SKILLS)
}

/// Returns the name of the folder directly in `root` that holds `path`.
#[must_use]
pub fn folder_of<'path>(path: &'path str, root: &str) -> Option<&'path str> {
    inside(path, root)?
        .split_once('/')
        .map(|(folder, _)| folder)
}

/// Returns the kind of the guide at `path`, from the top, when a file there
/// is a guide that is no hub.
#[must_use]
pub fn kind(path: &str) -> Option<Kind> {
    if !path.ends_with(MARKDOWN) {
        return None;
    }
    let under = |folder: &str| inside(path, folder).is_some();
    if let Some(skill) = skill_of(path) {
        let index = format!("{SKILLS}/{skill}/{INDEX}");
        Some(if path == index {
            Kind::Index
        } else {
            Kind::Reference
        })
    } else if under(PATTERNS) {
        Some(Kind::Pattern)
    } else if under(CARDS) {
        Some(Kind::Card)
    } else {
        None
    }
}

/// Returns whether a change to `path` is a change to what this file reads:
/// anything under the folders of the skills, the patterns and the cards,
/// and a file of [`TOP_FILES`].
#[must_use]
pub fn watched(path: &str) -> bool {
    TOP_FILES.contains(&path)
        || [SKILLS, PATTERNS, CARDS]
            .iter()
            .any(|folder| inside(path, folder).is_some())
}

/// Returns what follows `folder` and its `/` in `path`, when `path` lies
/// under that folder; `None` for the folder itself and for any other path.
#[must_use]
pub fn inside<'path>(path: &'path str, folder: &str) -> Option<&'path str> {
    path.strip_prefix(folder)?.strip_prefix('/')
}

/// Returns whether `path` is a folder of the tree: one that holds entries.
/// A folder may be named as a file is, with an ending.
#[must_use]
pub fn holds(tree: &Tree, path: &str) -> bool {
    let folder = format!("{path}/");
    tree.entries
        .range(folder.clone()..)
        .next()
        .is_some_and(|next| next.starts_with(&folder))
}

/// Returns the text of the file at `path`, from the top.
fn text_of(path: &str, context: &Context, system: &dyn System) -> Result<String, ToolFailure> {
    system.read(&context.root.join(path)).map_err(|why| {
        ToolFailure::new(
            "xtask",
            &format!("The file `{path}` cannot be read: {why}"),
            &format!("Make `{path}` readable, and run `cargo xtask verify` again"),
        )
    })
}

/// Reads each file of [`TOP_FILES`] that the tree holds, in that order.
///
/// # Errors
///
/// Returns this tool's failure when such a file cannot be read.
pub fn top_files(
    tree: &Tree,
    context: &Context,
    system: &dyn System,
) -> Result<Vec<Guide>, ToolFailure> {
    let mut found = Vec::new();
    for path in TOP_FILES
        .iter()
        .filter(|path| tree.entries.contains(**path))
    {
        found.push(Guide {
            path: (*path).to_owned(),
            kind: Kind::TopFile,
            text: text_of(path, context, system)?,
        });
    }
    Ok(found)
}

/// Reads every guide of the tree that is no hub, in the order of their
/// paths.
///
/// # Errors
///
/// Returns this tool's failure when a guide cannot be read.
pub fn read(
    tree: &Tree,
    context: &Context,
    system: &dyn System,
) -> Result<Vec<Guide>, ToolFailure> {
    let mut guides = Vec::new();
    for path in &tree.entries {
        let Some(kind) = kind(path) else {
            continue;
        };
        // A folder whose name ends like a Markdown file's holds entries.
        if holds(tree, path) {
            continue;
        }
        let text = text_of(path, context, system)?;
        guides.push(Guide {
            path: path.clone(),
            kind,
            text,
        });
    }
    Ok(guides)
}

/// Returns the name of every skill of the tree: each folder directly in
/// `.agents/skills/` that holds anything.
#[must_use]
pub fn skills(tree: &Tree) -> Vec<String> {
    folders(tree, SKILLS)
}

/// Returns the name of every folder directly in `root` that holds anything,
/// in the order of the names.
#[must_use]
pub fn folders(tree: &Tree, root: &str) -> Vec<String> {
    let mut found: Vec<String> = tree
        .entries
        .iter()
        .filter_map(|path| folder_of(path, root))
        .map(str::to_owned)
        .collect();
    found.sort();
    found.dedup();
    found
}

#[cfg(test)]
mod tests;
