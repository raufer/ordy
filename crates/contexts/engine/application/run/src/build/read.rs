// SPDX-License-Identifier: MIT OR Apache-2.0
//! A tree read into the codebase as read: each file of the codebase with its facts, and what the tree holds and the codebase leaves out.

use facts::{Facts, ParseStatus};
use ports::{Entry, Parser, Stands, Tree, TreeError};

use crate::profile::LeftOut;

/// How the name of a codebase's file ends.
const ENDING: &[u8] = b".py";

/// Holds a codebase as read from a tree: each of its files by path, with its facts, in the order of the paths; and what the tree holds and the codebase leaves out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AsRead {
    /// Each file of the codebase, by its path, with what it says.
    pub(crate) files: Vec<(String, Facts)>,
    /// What the tree holds and the codebase leaves out.
    pub(crate) left_out: LeftOut,
}

impl AsRead {
    /// Returns the paths of the files that the grammar does not admit: their bytes are not UTF-8, or the grammar refuses them at one place or more.
    pub(crate) fn not_admitted(&self) -> Vec<String> {
        self.files
            .iter()
            .filter(|(_, facts)| !matches!(facts.header.parse, ParseStatus::Valid))
            .map(|(path, _)| path.clone())
            .collect()
    }

    /// Returns the paths of the files whose reading stopped at a cap.
    pub(crate) fn capped(&self) -> Vec<String> {
        self.files
            .iter()
            .filter(|(_, facts)| !facts.header.caps.is_empty())
            .map(|(path, _)| path.clone())
            .collect()
    }
}

/// Returns the codebase that `tree` holds, each of its files read by `parser`.
///
/// The codebase's files are the tree's files whose name ends in `.py` and
/// whose path is text. A link, a nested tree, and a file whose name ends in
/// `.py` and whose path is no text are left out, each by its path as the
/// tree writes a path; every other file is no file of the codebase, and is
/// neither read nor left out (`docs/spec/graph.md`, 1.12 to 1.14).
///
/// # Errors
///
/// The tree's own, when its entries, or the bytes of one of the
/// codebase's files, cannot be read.
pub(crate) fn read(tree: &impl Tree, parser: &impl Parser) -> Result<AsRead, TreeError> {
    let mut files = Vec::new();
    let (mut links, mut nested, mut not_text) = (Vec::new(), Vec::new(), Vec::new());
    for Entry { path, stands } in tree.entries()? {
        match stands {
            Stands::Link(_) => links.push(path.to_string()),
            Stands::Nested => nested.push(path.to_string()),
            Stands::File if path.as_bytes().ends_with(ENDING) => match path.text() {
                Some(text) => files.push((text.to_owned(), parser.facts(&tree.bytes(&path)?))),
                None => not_text.push(path.to_string()),
            },
            Stands::File => {}
        }
    }
    Ok(AsRead {
        files,
        left_out: LeftOut::new(links, nested, not_text),
    })
}
