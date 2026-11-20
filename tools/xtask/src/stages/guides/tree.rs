// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tree as the lints and the generator read it: every hub on disk, every
//! path, the workspace's crates, where a hub is owed, and the source of each
//! part's own line.
//!
//! The hubs are found by one walk from the top, which enters every folder,
//! one whose name opens with a dot too, save git's own store, `target`,
//! `node_modules`, `__pycache__` and the build output. A name is compared as
//! a listing of its folder spells it, never through the file system's own
//! lookup, which folds case on some machines. A hub is a file of its own: one
//! that is a symbolic link is named in [`Tree::links`], and is read through
//! the link, as an agent reads it. A part's own line is the first paragraph of a file's
//! `//!` text, as one line: a crate's from `src/lib.rs` or else `src/main.rs`,
//! and that of a folder inside a crate from its `mod.rs` or else the file
//! beside it of its name. A row's, a context's and a layer's own line is its
//! `says` line in `crates/map.toml`. A member and the root have none, and
//! their first line is written by hand.

use crate::context::Context;
use crate::finding::ToolFailure;
use crate::map::read;
use crate::map::table::{self, Holds};
use crate::stages::guides::class::{self, CONTEXTS, Class, within};
use crate::system::System;
use std::collections::{BTreeMap, BTreeSet};

/// A hub's file name.
pub const HUB: &str = "AGENTS.md";

/// The folders the walk never enters: git's own store, and what a build or
/// a run leaves behind.
const SKIPPED: [&str; 4] = [".git", "target", "node_modules", "__pycache__"];

/// How deep the walk goes, so that a loop of links ends.
const DEPTH: usize = 32;

/// Names where a part's own line comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    /// The first paragraph of a file's `//!` text; `None` when the file has
    /// none.
    Doc {
        /// The file, from the top.
        file: String,
        /// Its first paragraph, as one line.
        line: Option<String>,
    },
    /// A `says` line of the map.
    Says(String),
}

impl Source {
    /// Returns the line, when there is one.
    #[must_use]
    pub fn line(&self) -> Option<&str> {
        match self {
            Self::Doc { line, .. } => line.as_deref(),
            Self::Says(line) => Some(line),
        }
    }

    /// Returns where the line comes from, as a finding names it.
    #[must_use]
    pub fn named(&self) -> String {
        match self {
            Self::Doc { file, .. } => format!("the first `//!` paragraph of `{file}`"),
            Self::Says(_) => format!("its `says` line in `{}`", table::PATH),
        }
    }
}

/// Holds what the lints and the generator read of the tree.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tree {
    /// Each hub's text, by its folder from the top, `""` for the root.
    pub hubs: BTreeMap<String, String>,
    /// Every file and folder the walk met, from the top.
    pub entries: BTreeSet<String>,
    /// The folder of each crate of the workspace, from the top.
    pub crates: Vec<String>,
    /// Every folder that owes a hub.
    pub owed: BTreeSet<String>,
    /// The source of each part's own line, by its folder.
    pub sources: BTreeMap<String, Source>,
    /// The place of each row, context and layer in the map's lists.
    pub rank: BTreeMap<String, usize>,
    /// The folder of each hub that is a symbolic link.
    pub links: BTreeSet<String>,
}

impl Tree {
    /// Reads the tree of the repository that `context` describes.
    ///
    /// # Errors
    ///
    /// Returns this tool's failure when a hub cannot be read, or when the
    /// map, which gives the rows', contexts' and layers' lines, has a fault.
    pub fn read(context: &Context, system: &dyn System) -> Result<Self, ToolFailure> {
        let mut tree = Self::default();
        walk(system, context, "", DEPTH, &mut tree.entries);
        for path in &tree.entries {
            let Some(folder) = hub_folder(path) else {
                continue;
            };
            let text = system
                .read(&context.root.join(path))
                .map_err(|why| unreadable(path, &why))?;
            tree.hubs.insert(folder.to_owned(), text);
            if system.is_link(&context.root.join(path)) {
                tree.links.insert(folder.to_owned());
            }
        }
        tree.crates = context
            .packages
            .iter()
            .filter_map(|package| package.manifest.strip_suffix("/Cargo.toml"))
            .map(str::to_owned)
            .collect();
        // Every folder that holds anything is the parent of an entry.
        let folders: BTreeSet<String> = tree
            .entries
            .iter()
            .filter_map(|path| path.rsplit_once('/').map(|(folder, _)| folder.to_owned()))
            .collect();
        tree.owed = class::owed(&tree.crates, &folders);
        tree.read_map(context, system)?;
        tree.read_docs(context, system);
        Ok(tree)
    }

    /// Returns the class of the hub in `folder`: the table's, and a map hub
    /// for a folder that owes a hub and that the table does not list. In
    /// the row of the contexts the table's patterns fit any folder, and only
    /// the row, a context or a layer that the map names, a crate, a folder
    /// inside one, or a folder that owes a hub has a class.
    #[must_use]
    pub fn class(&self, folder: &str) -> Option<Class> {
        let owed = self.owed.contains(folder);
        let free = within(folder, CONTEXTS)
            && class::innermost(folder, &self.crates).is_none()
            && !self.rank.contains_key(folder)
            && !owed;
        if free {
            return None;
        }
        class::class(folder, &self.crates).or_else(|| owed.then_some(Class::MapHub))
    }

    /// Returns every folder that holds a hub with a class, or owes one: the
    /// places.
    #[must_use]
    pub fn places(&self) -> BTreeSet<String> {
        self.hubs
            .keys()
            .filter(|folder| self.class(folder).is_some())
            .chain(&self.owed)
            .cloned()
            .collect()
    }

    /// Returns the places whose nearest place above is `folder`, in the
    /// map's order: rows, contexts and layers as the map lists them, then by
    /// path.
    #[must_use]
    pub fn children(&self, folder: &str) -> Vec<String> {
        let places = self.places();
        let mut found: Vec<String> = places
            .iter()
            .filter(|place| {
                place.as_str() != folder && (folder.is_empty() || within(place, folder))
            })
            .filter(|place| {
                places
                    .iter()
                    .filter(|other| other != place && within(place, other))
                    .max_by_key(|other| other.len())
                    .map_or(folder.is_empty(), |nearest| nearest == folder)
            })
            .cloned()
            .collect();
        found.sort_by_key(|place| {
            (
                self.rank.get(place).copied().unwrap_or(usize::MAX),
                place.clone(),
            )
        });
        found
    }

    /// Returns the places on the way to `folder`, the root first: the root,
    /// each place above it, and `folder` itself when it is one.
    #[must_use]
    pub fn chain(&self, folder: &str) -> Vec<String> {
        let places = self.places();
        let mut chain = vec![String::new()];
        let mut at = String::new();
        for part in folder.split('/').filter(|part| !part.is_empty()) {
            if !at.is_empty() {
                at.push('/');
            }
            at.push_str(part);
            if places.contains(&at) {
                chain.push(at.clone());
            }
        }
        chain
    }

    /// Returns whether `path`, from the top, is a file or folder of the
    /// tree: one the walk met, or, in a folder the walk does not enter, one
    /// that each folder on the way lists by that very name.
    #[must_use]
    pub fn exists(&self, context: &Context, system: &dyn System, path: &str) -> bool {
        let path = path.trim_end_matches('/');
        if path.is_empty() || self.entries.contains(path) {
            return true;
        }
        let mut at = context.root.clone();
        path.split('/').all(|name| {
            let next = at.join(name);
            let listed = system.list(&at).contains(&next);
            at = next;
            listed
        })
    }

    /// Reads the rows', contexts' and layers' lines and places from the map.
    fn read_map(&mut self, context: &Context, system: &dyn System) -> Result<(), ToolFailure> {
        let text = system
            .read(&context.root.join(table::PATH))
            .map_err(|why| unreadable(table::PATH, &why))?;
        let map = read::read(&text).map_err(|_| {
            ToolFailure::new(
                "xtask",
                &format!("The map `{}` has a fault, so the rows', contexts' and layers' lines of the hubs are unknown, and no hub was judged", table::PATH),
                "Correct the `[map]` findings, and run `cargo xtask verify` again",
            )
        })?;
        for (rank, row) in map.rows.iter().enumerate() {
            let folder = format!("crates/{}", row.name);
            self.sources
                .insert(folder.clone(), Source::Says(row.says.clone()));
            self.rank.insert(folder.clone(), rank);
            if row.holds != Holds::Contexts {
                continue;
            }
            for (rank, held) in map.contexts.iter().enumerate() {
                let inner = format!("{folder}/{}", held.name);
                self.sources
                    .insert(inner.clone(), Source::Says(held.says.clone()));
                self.rank.insert(inner.clone(), rank);
                for (rank, layer) in map.layers.iter().enumerate() {
                    let deeper = format!("{inner}/{}", layer.name);
                    self.sources
                        .insert(deeper.clone(), Source::Says(layer.says.clone()));
                    self.rank.insert(deeper, rank);
                }
            }
        }
        Ok(())
    }

    /// Reads the own line of each crate, and of each folder inside a crate
    /// that holds a hub: the first of its files that can be read gives it,
    /// and a part with no such file, or whose file has no `//!` paragraph,
    /// has a source and no line. A crate's source takes the place of its
    /// row's line, where the row is that one crate.
    fn read_docs(&mut self, context: &Context, system: &dyn System) {
        let crates = self.crates.iter().map(|home| {
            let files = [format!("{home}/src/lib.rs"), format!("{home}/src/main.rs")];
            (home.clone(), files)
        });
        let inside = self
            .hubs
            .keys()
            .filter(|folder| {
                class::innermost(folder, &self.crates).is_some_and(|home| home != *folder)
            })
            .map(|folder| {
                let files = [format!("{folder}/mod.rs"), format!("{folder}.rs")];
                (folder.clone(), files)
            });
        let parts: Vec<(String, [String; 2])> = crates.chain(inside).collect();
        for (folder, [first, second]) in parts {
            let read = [&first, &second].into_iter().find_map(|file| {
                system
                    .read(&context.root.join(file))
                    .ok()
                    .map(|text| (file.clone(), first_doc_paragraph(&text)))
            });
            let (file, line) = read.unwrap_or((first, None));
            self.sources.insert(folder, Source::Doc { file, line });
        }
    }
}

/// Returns the first paragraph of a Rust file's `//!` text, as one line: its
/// `//!` lines up to the first that is empty, joined by one space. `None`
/// when the file has no `//!` line, or its first is empty.
#[must_use]
pub fn first_doc_paragraph(text: &str) -> Option<String> {
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim_start)
        .skip_while(|line| !line.starts_with("//!"))
        .map_while(|line| line.strip_prefix("//!"))
        .map(str::trim)
        .take_while(|line| !line.is_empty())
        .collect();
    (!lines.is_empty()).then(|| lines.join(" "))
}

/// Returns the hub's path in `folder`, from the top.
#[must_use]
pub fn hub_path(folder: &str) -> String {
    if folder.is_empty() {
        HUB.to_owned()
    } else {
        format!("{folder}/{HUB}")
    }
}

/// Returns the folder of `path` when it is a hub.
#[must_use]
pub fn hub_folder(path: &str) -> Option<&str> {
    if path == HUB {
        return Some("");
    }
    path.strip_suffix(HUB)?.strip_suffix('/')
}

/// Returns whether the file at `path`, from the top, is one of a part's
/// tests by its place: under a folder named `tests`, or named `tests.rs`.
#[must_use]
pub fn of_tests(path: &str) -> bool {
    let mut parts: Vec<&str> = path.split('/').collect();
    let file = parts.pop().unwrap_or_default();
    parts.contains(&"tests") || file == "tests.rs"
}

/// Adds every path under `folder` to `entries`, from the top, `depth`
/// folders down at most.
fn walk(
    system: &dyn System,
    context: &Context,
    folder: &str,
    depth: usize,
    entries: &mut BTreeSet<String>,
) {
    let here = if folder.is_empty() {
        context.root.clone()
    } else {
        context.root.join(folder)
    };
    for path in system.list(&here) {
        if path == context.target {
            continue;
        }
        let Some(name) = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
        else {
            continue;
        };
        if SKIPPED.contains(&name.as_str()) {
            continue;
        }
        let inner = if folder.is_empty() {
            name
        } else {
            format!("{folder}/{name}")
        };
        entries.insert(inner.clone());
        if depth > 0 {
            walk(system, context, &inner, depth - 1, entries);
        }
    }
}

/// This tool's failure for a file it cannot read.
fn unreadable(path: &str, why: &str) -> ToolFailure {
    ToolFailure::new(
        "xtask",
        &format!("The file `{path}` cannot be read: {why}"),
        &format!("Make `{path}` readable, and run `cargo xtask verify` again"),
    )
}

#[cfg(test)]
mod tests;
