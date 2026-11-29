// SPDX-License-Identifier: MIT OR Apache-2.0
//! A tree's entries read into the codebase's files and what is left out (1.12 to 1.14 of `docs/spec/graph.md`).
//!
//! `tree/links.rs` reads the entries' links through (1.33 to 1.57), and
//! this file takes the codebase's files from what then stands.

use std::collections::BTreeSet;

use crate::graph::File;

mod links;

pub use links::{NotThrough, Through, through};

/// What stands at a place of a tree (1.12).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stands {
    /// A file.
    File,
    /// A link, with its target as the link states it (1.33): it is read
    /// through only where it leads inside the tree.
    Link(Vec<u8>),
    /// A nested tree: another repository's tree, which is not entered.
    Nested,
}

/// One entry of a tree: its path from the top, as the tree gives it, and
/// what stands there. A path is bytes, since a name need not be text.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Entry {
    /// The path from the tree's top, its parts joined by `/`.
    pub path: Vec<u8>,
    /// What stands there.
    pub stands: Stands,
}

impl Entry {
    /// Returns the entry at the text `path`, at which `stands` stands.
    #[must_use]
    pub fn at(path: &str, stands: Stands) -> Self {
        Self {
            path: path.as_bytes().to_vec(),
            stands,
        }
    }
}

/// Why an entry is left out of the codebase (1.14).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Left {
    /// It is a link that is not read through, with why (1.56).
    Link(NotThrough),
    /// It is a nested tree.
    Nested,
    /// It is a file that 1.13 would take, whose path is no text.
    NotText,
}

/// A tree as read: the codebase's files, and each entry left out with why,
/// each in the order of its paths (1.13, 1.14).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Held {
    /// The codebase's files: the files that stand in the tree, each at its
    /// own path and at each path that a link read through gives it, whose
    /// name ends in `.py` and holds at least one character before it, and
    /// whose path is text.
    pub files: Vec<File>,
    /// Each entry left out, by its path.
    pub left_out: Vec<(Vec<u8>, Left)>,
    /// Each of the codebase's files that stands at a link's path, with the
    /// path of the file whose bytes it holds (1.51).
    pub at_links: Vec<(File, Vec<u8>)>,
    /// Whether the tree is read whole (1.57).
    pub whole: bool,
}

/// Returns `entries` read, their links read through (1.45 to 1.47): the
/// files that then stand whose name ends in `.py` and holds at least one
/// character before it, and whose path is text, as the codebase's files
/// (1.13); and each link that is not read through, each nested tree and
/// each such file whose path is no text, as left out (1.14). A file of
/// another ending, or named `.py` alone, is neither.
#[must_use]
pub fn held(entries: &[Entry]) -> Held {
    let read = through(entries);
    let (mut files, mut left_out) = (BTreeSet::new(), BTreeSet::new());
    let mut at_links = BTreeSet::new();
    for (path, of) in &read.files {
        let name = path.rsplit(|byte| *byte == b'/').next().unwrap_or(path);
        let python = name.len() > b".py".len() && name.ends_with(b".py");
        match std::str::from_utf8(path) {
            Ok(text) if python => {
                files.insert(text.to_owned());
                if path != of {
                    at_links.insert((text.to_owned(), of.clone()));
                }
            }
            Err(_) if python => {
                left_out.insert((path.clone(), Left::NotText));
            }
            Ok(_) | Err(_) => {}
        }
    }
    left_out.extend(read.nested.iter().map(|path| (path.clone(), Left::Nested)));
    let links = read.left_out.iter();
    left_out.extend(links.map(|(path, why)| (path.clone(), Left::Link(*why))));
    Held {
        files: files.into_iter().collect(),
        left_out: left_out.into_iter().collect(),
        at_links: at_links.into_iter().collect(),
        whole: read.whole,
    }
}
