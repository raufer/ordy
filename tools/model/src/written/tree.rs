// SPDX-License-Identifier: MIT OR Apache-2.0
//! A tree's entries read into the codebase's files and what is left out (1.12 to 1.14 of `docs/spec/graph.md`).
//!
//! `tree/links.rs` holds the reading of a tree through its links (1.33 to
//! 1.66), which stands beside this reading and which nothing here asks:
//! a link gives its target for that reading alone.

use std::collections::BTreeSet;

use crate::graph::File;

mod links;

pub use links::{NotATree, NotThrough, Through, through};

/// What stands at a place of a tree (1.12).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stands {
    /// A file.
    File,
    /// A link, which is not read through, with its target as the link
    /// holds it (1.34): the codebase's reading asks nothing of the target.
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
    /// It is a link.
    Link,
    /// It is a nested tree.
    Nested,
    /// It is a file that 1.13 would take, whose path is no text.
    NotText,
}

/// A tree as read: the codebase's files, and each entry left out with why,
/// each in the order of its paths (1.13, 1.14).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Held {
    /// The codebase's files: the tree's files whose name ends in `.py` and
    /// holds at least one character before it, and whose path is text.
    pub files: Vec<File>,
    /// Each entry left out, by its path.
    pub left_out: Vec<(Vec<u8>, Left)>,
}

/// Returns `entries` read: the files whose name ends in `.py` and holds at
/// least one character before it, and whose path is text, as the
/// codebase's files (1.13); and each link, each nested tree and each such
/// file whose path is no text, as left out (1.14). A file of another
/// ending, or named `.py` alone, is neither.
#[must_use]
pub fn held(entries: &[Entry]) -> Held {
    let (mut files, mut left_out) = (BTreeSet::new(), BTreeSet::new());
    for Entry { path, stands } in entries {
        let name = path.rsplit(|byte| *byte == b'/').next().unwrap_or(path);
        let python = name.len() > b".py".len() && name.ends_with(b".py");
        match (stands, std::str::from_utf8(path)) {
            (Stands::Link(_), _) => {
                left_out.insert((path.clone(), Left::Link));
            }
            (Stands::Nested, _) => {
                left_out.insert((path.clone(), Left::Nested));
            }
            (Stands::File, Ok(text)) if python => {
                files.insert(text.to_owned());
            }
            (Stands::File, Err(_)) if python => {
                left_out.insert((path.clone(), Left::NotText));
            }
            (Stands::File, Ok(_) | Err(_)) => {}
        }
    }
    Held {
        files: files.into_iter().collect(),
        left_out: left_out.into_iter().collect(),
    }
}
