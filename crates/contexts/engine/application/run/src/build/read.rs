// SPDX-License-Identifier: MIT OR Apache-2.0
//! A tree read into the codebase as read: each file of the codebase with its facts, and what the tree holds and the codebase leaves out.

use facts::{Facts, ParseStatus};
use graph::TOP;
use ports::{Beside, Entry, Parser, Projects, Reading, Stands, Tree, TreeError};

use crate::profile::LeftOut;

/// How the name of a codebase's file ends, after one character at least.
const ENDING: &[u8] = b".py";

/// Returns the name of the entry at `path`, its last part.
fn name(path: &[u8]) -> &[u8] {
    path.rsplit(|byte| *byte == b'/').next().unwrap_or(path)
}

/// Returns whether the entry at `path` is named as a codebase's file is: its name ends in `.py` and holds one character at least before it (1.13 of `docs/spec/graph.md`).
fn python(path: &[u8]) -> bool {
    let name = name(path);
    name.len() > ENDING.len() && name.ends_with(ENDING)
}

/// The name of the file that makes its folder a project.
const PYPROJECT: &str = "pyproject.toml";

/// Holds a codebase as read from a tree: each of its files by path, with its facts, in the order of the paths; and what the tree holds and the codebase leaves out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AsRead {
    /// Each file of the codebase, by its path, with what it says.
    pub(crate) files: Vec<(String, Facts)>,
    /// What the tree holds and the codebase leaves out.
    pub(crate) left_out: LeftOut,
    /// Each project, a folder that holds a `pyproject.toml`, with what its file states of its roots, in the order of the paths of those files.
    pub(crate) projects: Vec<Stated>,
}

/// Holds a project of the codebase as read: its folder, the path of its file, and what the file states of its roots.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Stated {
    /// The project's folder, a path from the top: `.` for the top.
    pub(crate) folder: String,
    /// The path of its `pyproject.toml`, from the top.
    pub(crate) file: String,
    /// What the file states of its roots.
    pub(crate) reading: Reading,
}

impl AsRead {
    /// Returns the paths of the files that are not admitted: their bytes are not UTF-8, they declare an encoding other than UTF-8, or the grammar refuses them at one place or more.
    pub(crate) fn not_admitted(&self) -> Vec<String> {
        self.files
            .iter()
            .filter(|(_, facts)| !matches!(facts.header.parse, ParseStatus::Valid))
            .map(|(path, _)| path.clone())
            .collect()
    }

    /// Returns the paths of the capped files, each read but for its part past a cap.
    pub(crate) fn capped(&self) -> Vec<String> {
        self.files
            .iter()
            .filter(|(_, facts)| !facts.header.caps.is_empty())
            .map(|(path, _)| path.clone())
            .collect()
    }
}

/// Returns the folder of the project whose `pyproject.toml` stands at `path`, a text: `.` for the top; none for a file of another name.
fn project(path: &str) -> Option<String> {
    match path.rsplit_once('/') {
        Some((folder, PYPROJECT)) => Some(folder.to_owned()),
        None if path == PYPROJECT => Some(TOP.to_owned()),
        Some(_) | None => None,
    }
}

/// Returns what stands beside the file of the project at `folder` among `entries`: each file and each link that stands in that folder itself and whose name is text, by its name, the project's own file left aside. A nested tree is neither, and what stands in a folder of the project's is not beside its file.
fn beside(entries: &[Entry], folder: &str) -> Vec<Beside> {
    entries
        .iter()
        .filter_map(|entry| {
            let path = entry.path.text()?;
            let (within, name) = path.rsplit_once('/').unwrap_or((TOP, path));
            if within != folder || name == PYPROJECT {
                return None;
            }
            match entry.stands {
                Stands::File => Some(Beside::File(name.to_owned())),
                Stands::Link(_) => Some(Beside::Link(name.to_owned())),
                Stands::Nested => None,
            }
        })
        .collect()
}

/// Returns the codebase that `tree` holds, each of its files read by `parser` and each project's file by `projects`.
///
/// The codebase's files are the tree's files whose name ends in `.py` and
/// holds one character at least before it, and whose path is text. A
/// link, a nested tree, and such a file whose path is no text are left
/// out, each by its path as the tree writes a path; every other file is no
/// file of the codebase, and is neither read nor left out
/// (`docs/spec/graph.md`, 1.12 to 1.14). A folder that holds a
/// `pyproject.toml` whose path is text is a project (1.15), and its file is
/// read for what it states of its roots, with the paths that are text of
/// every file of the tree, and with what stands beside it in its folder,
/// each file and each link by its name: which of them a reading asks of
/// is the reader's own (1.23 to 1.31).
///
/// # Errors
///
/// The tree's own, when its entries, or the bytes of one of the
/// codebase's files or of a project's file, cannot be read.
pub(crate) fn read(
    tree: &impl Tree,
    parser: &impl Parser,
    projects: &impl Projects,
) -> Result<AsRead, TreeError> {
    let entries = tree.entries()?;
    let paths: Vec<String> = entries
        .iter()
        .filter(|entry| match entry.stands {
            Stands::File => true,
            Stands::Link(_) | Stands::Nested => false,
        })
        .filter_map(|entry| entry.path.text().map(str::to_owned))
        .collect();
    let mut files = Vec::new();
    let mut stated = Vec::new();
    let (mut links, mut nested, mut not_text) = (Vec::new(), Vec::new(), Vec::new());
    for Entry { path, stands } in &entries {
        match stands {
            Stands::Link(_) => links.push(path.to_string()),
            Stands::Nested => nested.push(path.to_string()),
            Stands::File if python(path.as_bytes()) => match path.text() {
                Some(text) => files.push((text.to_owned(), parser.facts(&tree.bytes(path)?))),
                None => not_text.push(path.to_string()),
            },
            Stands::File => {
                if let Some((text, folder)) =
                    path.text().and_then(|text| Some((text, project(text)?)))
                {
                    let beside = beside(&entries, &folder);
                    let reading = projects.reading(&folder, &tree.bytes(path)?, &paths, &beside);
                    stated.push(Stated {
                        folder,
                        file: text.to_owned(),
                        reading,
                    });
                }
            }
        }
    }
    Ok(AsRead {
        files,
        left_out: LeftOut::new(links, nested, not_text),
        projects: stated,
    })
}
