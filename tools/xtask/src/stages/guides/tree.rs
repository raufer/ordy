// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tree as the lints and the generator read it: every hub on disk, every
//! path, the workspace's crates, where a hub is owed, and the source of each
//! part's own line.
//!
//! The hubs are found by one walk from the top, which leaves out a folder
//! whose name starts with `.`, `target`, `node_modules`, `__pycache__` and
//! the build output. A part's own line is the first paragraph of a file's
//! `//!` text, as one line: a crate's from `src/lib.rs` or else `src/main.rs`,
//! and that of a folder inside a crate from its `mod.rs` or else the file
//! beside it of its name. A row's, a context's and a layer's own line is its
//! `says` line in `crates/map.toml`. A member and the root have none, and
//! their first line is written by hand.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::context::Context;
use crate::finding::ToolFailure;
use crate::map::read;
use crate::map::table::{self, Holds};
use crate::stages::guides::class::{self, Class, within};
use crate::system::System;

/// A hub's file name.
pub const HUB: &str = "AGENTS.md";

/// The folders the walk never enters, beside those whose name starts with `.`.
const SKIPPED: [&str; 3] = ["target", "node_modules", "__pycache__"];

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
        walk(system, context, &context.root, "", &mut tree.entries);
        for path in &tree.entries {
            let Some(folder) = hub_folder(path) else {
                continue;
            };
            let text = system
                .read(&context.root.join(path))
                .map_err(|why| unreadable(path, &why))?;
            tree.hubs.insert(folder.to_owned(), text);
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
    /// for a folder that owes a hub and that the table does not list.
    #[must_use]
    pub fn class(&self, folder: &str) -> Option<Class> {
        class::class(folder, &self.crates)
            .or_else(|| self.owed.contains(folder).then_some(Class::MapHub))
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
    /// tree: one the walk met, or one the system can read or list.
    #[must_use]
    pub fn exists(&self, context: &Context, system: &dyn System, path: &str) -> bool {
        let path = path.trim_end_matches('/');
        path.is_empty()
            || self.entries.contains(path)
            || system.read(&context.root.join(path)).is_ok()
            || !system.list(&context.root.join(path)).is_empty()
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
    /// that holds a hub and has a file that can give one. A crate's line
    /// takes the place of its row's, where the row is that one crate.
    fn read_docs(&mut self, context: &Context, system: &dyn System) {
        let crates = self.crates.iter().map(|home| {
            let files = vec![format!("{home}/src/lib.rs"), format!("{home}/src/main.rs")];
            (home.clone(), files, true)
        });
        let inside = self
            .hubs
            .keys()
            .filter(|folder| {
                class::innermost(folder, &self.crates).is_some_and(|home| home != *folder)
            })
            .map(|folder| {
                let files = vec![format!("{folder}/mod.rs"), format!("{folder}.rs")];
                (folder.clone(), files, false)
            });
        let parts: Vec<(String, Vec<String>, bool)> = crates.chain(inside).collect();
        for (folder, files, always) in parts {
            let read = files.iter().find_map(|file| {
                system
                    .read(&context.root.join(file))
                    .ok()
                    .map(|text| (file, text))
            });
            match (read, files.first()) {
                (Some((file, text)), _) => {
                    let line = first_doc_paragraph(&text);
                    self.sources.insert(
                        folder,
                        Source::Doc {
                            file: file.clone(),
                            line,
                        },
                    );
                }
                (None, Some(file)) if always => {
                    self.sources.insert(
                        folder,
                        Source::Doc {
                            file: file.clone(),
                            line: None,
                        },
                    );
                }
                (None, _) => {}
            }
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

/// Adds every path under `folder` to `entries`, from the top.
fn walk(
    system: &dyn System,
    context: &Context,
    root: &Path,
    folder: &str,
    entries: &mut BTreeSet<String>,
) {
    let here = if folder.is_empty() {
        root.to_path_buf()
    } else {
        root.join(folder)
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
        if name.starts_with('.') || SKIPPED.contains(&name.as_str()) {
            continue;
        }
        let inner = if folder.is_empty() {
            name
        } else {
            format!("{folder}/{name}")
        };
        entries.insert(inner.clone());
        walk(system, context, root, &inner, entries);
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
mod tests {
    use super::{Source, Tree, first_doc_paragraph, hub_folder, hub_path};
    use crate::stages::guides::class::Class;

    fn tree() -> Tree {
        let mut tree = Tree {
            crates: ["crates/formats", "crates/faces/cli", "tools/xtask"]
                .map(str::to_owned)
                .to_vec(),
            ..Tree::default()
        };
        for folder in [
            "",
            "crates",
            "crates/faces",
            "crates/faces/cli",
            "crates/formats",
            "tools",
            "tools/xtask",
            "tools/xtask/src/map",
            "docs",
            "docs/spec",
        ] {
            tree.hubs.insert(folder.to_owned(), String::new());
        }
        tree.owed.insert("crates/hosts".to_owned());
        tree.owed.insert("vendor/kept".to_owned());
        tree.rank.insert("crates/hosts".to_owned(), 0);
        tree.rank.insert("crates/faces".to_owned(), 1);
        tree.rank.insert("crates/formats".to_owned(), 3);
        tree
    }

    /// A part's own line is the first paragraph of its file's `//!` text, joined into one line.
    ///
    /// Scenario: a file whose first paragraph is one line after a licence comment; one whose first paragraph is wrapped over two lines; one whose `//!` text opens with an empty line; one with no `//!` line; and one whose doc text is indented.
    ///
    /// Expected behavior:
    /// - one line is read as it is, and the paragraph after it is left out;
    /// - a wrapped paragraph is joined by one space;
    /// - an empty first line, and no `//!` line, give no line.
    #[test]
    fn a_part_s_own_line_is_the_first_paragraph_of_its_doc_text() {
        assert_eq!(
            first_doc_paragraph("// A licence line.\n//! Reads a thing.\n//!\n//! More.\n"),
            Some("Reads a thing.".to_owned())
        );
        assert_eq!(
            first_doc_paragraph(
                "//! The map lint: holds every crate, from\n//! what the manifests declare.\n//!\n//! More.\n"
            ),
            Some("The map lint: holds every crate, from what the manifests declare.".to_owned())
        );
        assert_eq!(
            first_doc_paragraph("//! One.\n//! Two.\nuse std::io;\n//! Not this.\n"),
            Some("One. Two.".to_owned())
        );
        assert_eq!(first_doc_paragraph("//!\n//! Late.\n"), None);
        assert_eq!(first_doc_paragraph("fn main() {}\n"), None);
        assert_eq!(
            first_doc_paragraph("    //! Indented.\n"),
            Some("Indented.".to_owned())
        );
    }

    /// Each place is the child of the nearest place above it, in the map's order and then by path.
    ///
    /// Scenario: a tree with hubs at the root, `crates`, the row `faces` and its crate, the crate `formats`, `tools`, the tool and a folder inside it, `docs`, and a hub in `docs/spec`, which has no class; `crates/hosts` and `vendor/kept` owe a hub and hold none.
    ///
    /// Expected behavior:
    /// - the root's children are `crates`, `docs`, `tools` and `vendor/kept`, by path, since nothing above `vendor/kept` is a place;
    /// - the children of `crates` are the rows in the map's order, `hosts` first though it holds no hub;
    /// - a folder inside a crate is the crate's child, and a crate with none has none;
    /// - the hub with no class is no place: `docs` has no child.
    #[test]
    fn each_place_is_the_child_of_the_nearest_place_above_it_in_the_map_s_order() {
        let tree = tree();

        assert_eq!(
            tree.children(""),
            ["crates", "docs", "tools", "vendor/kept"]
        );
        assert_eq!(
            tree.children("crates"),
            ["crates/hosts", "crates/faces", "crates/formats"]
        );
        assert_eq!(tree.children("crates/faces"), ["crates/faces/cli"]);
        assert_eq!(tree.children("tools"), ["tools/xtask"]);
        assert_eq!(tree.children("tools/xtask"), ["tools/xtask/src/map"]);
        assert_eq!(tree.children("crates/formats"), Vec::<String>::new());
        assert_eq!(tree.children("docs"), Vec::<String>::new());
    }

    /// A chain is the root and each place down to the folder, and a hub's path is its folder's.
    ///
    /// Scenario: the chains of a folder inside the tool, of a folder that is no place, and of the root are read from the same tree.
    ///
    /// Expected behavior:
    /// - the chain of `tools/xtask/src/map` is the root, `tools`, `tools/xtask` and itself: `src`, no place, is not on it;
    /// - the chain of a folder that is no place ends at the last place above it;
    /// - the root's chain is the root alone.
    #[test]
    fn a_chain_is_the_root_and_each_place_down_to_the_folder() {
        let tree = tree();

        assert_eq!(
            tree.chain("tools/xtask/src/map"),
            ["", "tools", "tools/xtask", "tools/xtask/src/map"]
        );
        assert_eq!(tree.chain("docs/spec"), ["", "docs"]);
        assert_eq!(tree.chain(""), [""]);
        assert_eq!(hub_path(""), "AGENTS.md");
        assert_eq!(hub_path("crates/faces"), "crates/faces/AGENTS.md");
        assert_eq!(hub_folder("AGENTS.md"), Some(""));
        assert_eq!(hub_folder("crates/faces/AGENTS.md"), Some("crates/faces"));
        assert_eq!(hub_folder("crates/faces/NOT-AGENTS.md"), None);
        assert_eq!(hub_folder("crates/faces/README.md"), None);
    }

    /// A folder that owes a hub and that the table does not list is a map hub, and a hub that is not owed there has no class.
    ///
    /// Scenario: `vendor/kept` owes a hub and the table lists no `vendor`; `docs/spec` holds a hub, owes none and is in no crate.
    ///
    /// Expected behavior:
    /// - `vendor/kept` is a map hub;
    /// - `docs/spec` has no class;
    /// - a listed folder keeps the table's class.
    #[test]
    fn an_owed_folder_that_the_table_does_not_list_is_a_map_hub() {
        let tree = tree();

        assert_eq!(tree.class("vendor/kept"), Some(Class::MapHub));
        assert_eq!(tree.class("docs/spec"), None);
        assert_eq!(tree.class("crates/hosts"), Some(Class::Hub));
        assert_eq!(tree.class("tools/xtask"), Some(Class::LanguageHub));
    }

    /// A source names where its line comes from, and gives the line when it has one.
    ///
    /// Scenario: a file with a first paragraph, a file with none, and a `says` line.
    ///
    /// Expected behavior:
    /// - the first gives its line and names its file;
    /// - the second gives no line;
    /// - the third gives the `says` line and names the map.
    #[test]
    fn a_source_names_where_its_line_comes_from() {
        let doc = |line: Option<&str>| Source::Doc {
            file: "crates/formats/src/lib.rs".to_owned(),
            line: line.map(str::to_owned),
        };

        assert_eq!(doc(Some("The language.")).line(), Some("The language."));
        assert_eq!(
            doc(Some("The language.")).named(),
            "the first `//!` paragraph of `crates/formats/src/lib.rs`"
        );
        assert_eq!(doc(None).line(), None);
        let says = Source::Says("The programs.".to_owned());
        assert_eq!(says.line(), Some("The programs."));
        assert_eq!(says.named(), "its `says` line in `crates/map.toml`");
    }
}
