// SPDX-License-Identifier: MIT OR Apache-2.0
//! A tree read into the codebase as read: the tree read through its links, each file of the codebase by each path at which it stands, with its facts, and what the tree holds and the codebase leaves out.

use std::collections::{BTreeMap, BTreeSet};

use facts::{Facts, ParseStatus};
use graph::TOP;
use ports::{
    Beside, Cache, NotATree, Parser, Projects, ReadThrough, Reading, Standing, Tree, TreeError,
    TreePath, read_through,
};

use super::facts::ahead;
use super::threads::Threads;
use crate::profile::{LeftOut, NotThrough};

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
    /// Each file of the codebase, by the path at which it stands, its own or a path through a link, with what it says.
    pub(crate) files: Vec<(String, Facts)>,
    /// Each file of the codebase with the path of the file whose bytes it holds: its own, for a file that the tree lists (1.69 of `docs/spec/graph.md`), in the order of `files`.
    pub(crate) bytes_of: Vec<(String, TreePath)>,
    /// What the tree holds and the codebase leaves out.
    pub(crate) left_out: LeftOut,
    /// Whether the reading of the tree through its links is cut at the bound, as that reading says it (1.73 there).
    pub(crate) cut: bool,
    /// Each project, a folder in which the tree lists a file `pyproject.toml`, with what its file states of its roots, in the order of the paths of those files.
    pub(crate) projects: Vec<Stated>,
    /// Each `pyproject.toml` at a path through a link, which founds no project, with the path at which the tree lists the file whose bytes it holds (1.76 there), in the order of their paths.
    pub(crate) unfounded: Vec<(TreePath, TreePath)>,
}

/// Says why a tree is not read into a codebase.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum NotRead {
    /// The tree refused: its entries, or the bytes of a file, cannot be read.
    Tree(TreeError),
    /// The entries that the tree lists are no tree's (1.74 of `docs/spec/graph.md`).
    NotATree(NotATree),
}

impl From<TreeError> for NotRead {
    fn from(refused: TreeError) -> Self {
        Self::Tree(refused)
    }
}

impl From<NotATree> for NotRead {
    fn from(refused: NotATree) -> Self {
        Self::NotATree(refused)
    }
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

    /// Returns how many files of the codebase stand at paths through links: those that hold the bytes of a file at another path (1.57 and 1.58 of `docs/spec/graph.md`).
    pub(crate) fn through_links(&self) -> usize {
        self.bytes_of
            .iter()
            .filter(|(path, of)| path.as_bytes() != of.as_bytes())
            .count()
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

/// Returns what stands beside the file of the project at `folder` once the tree is read through its links, as `read` gives it: each file that stands in that folder itself, of any ending, at its own path or at a path at which a link is read through, as a file, and each link that is left out there, as a link, each by its name where that is text, in the order of the names; the project's own file is left aside. A nested tree is neither, and nor is a link that is read through to a folder; what stands in a folder of the project's is not beside its file (1.31 and 1.78 of `docs/spec/graph.md`).
fn beside(read: &ReadThrough<'_>, folder: &str) -> Vec<Beside> {
    let named = |path: &TreePath| -> Option<String> {
        let path = path.text()?;
        let (within, name) = path.rsplit_once('/').unwrap_or((TOP, path));
        (within == folder && name != PYPROJECT).then(|| name.to_owned())
    };
    let files = read.files.iter().filter_map(|file| named(&file.path));
    let links = read.left_out.iter().filter_map(|left| named(&left.path));
    let mut beside: Vec<(String, bool)> = files
        .map(|name| (name, true))
        .chain(links.map(|name| (name, false)))
        .collect();
    beside.sort();
    beside
        .into_iter()
        .map(|(name, file)| {
            if file {
                Beside::File(name)
            } else {
                Beside::Link(name)
            }
        })
        .collect()
}

/// Returns `why`, why the reading leaves a link out at a path, in the engine's own word for it.
const fn not_through(why: ports::NotThrough) -> NotThrough {
    match why {
        ports::NotThrough::Outside => NotThrough::Outside,
        ports::NotThrough::Nothing => NotThrough::Nothing,
        ports::NotThrough::Loop => NotThrough::Loop,
        ports::NotThrough::Bound => NotThrough::Bound,
    }
}

/// Returns the codebase that `tree` holds, read through its links, each of its files read by `parser` on `threads` threads, or taken from `cache` where one is given and holds it, and each project's file by `projects`.
///
/// The tree's entries are read through their links by
/// [`read_through`], from the entries alone (1.33 of
/// `docs/spec/graph.md`), and the codebase is what then stands (1.12).
/// Its files are the files that stand, each at each path at which it
/// stands, whose name there ends in `.py` and holds one character at least
/// before it, and whose path is text (1.13, 1.67); each is kept with the
/// path of the file whose bytes it holds (1.69). A link that the reading
/// leaves out, with why, a nested tree, and such a file whose path is no
/// text are left out, each at each path at which it stands, by that path
/// as the tree writes a path (1.14, 1.70 to 1.72); every other file is no
/// file of the codebase, and is neither read nor left out. The codebase
/// says whether the reading is cut at the bound (1.73).
///
/// The bytes of a file are asked of the tree by the path at which the
/// tree lists it, never by a path through a link, which no tree answers
/// for; and they are read, and their facts extracted, once for each file
/// whose bytes are held, at however many paths it stands. They are read
/// ahead, on `threads` threads at once, and kept by path: the codebase,
/// and the refusal where one file's bytes cannot be read, are the same
/// however many threads read them, and the refusal is the one for the
/// first such file in the order of the paths, as one thread meets it.
/// Each file's facts are kept in `cache`, those that it gave or those
/// read, so that what is kept is what this codebase holds; and what the
/// cache gives is taken only where it is the parser's, so that the
/// codebase is the same whatever the cache holds.
///
/// A folder in which the tree lists a file `pyproject.toml`, and whose
/// path is text, is a project (1.15, 1.75), and its file is read for what
/// it states of its roots, with the paths that are text of every file
/// that stands, and with what stands beside it in its folder: which of
/// them a reading asks of is the reader's own (1.23 to 1.31, 1.78). A
/// `pyproject.toml` at a path through a link founds no project, is not
/// read, and is kept with the path at which the tree lists the file whose
/// bytes it holds (1.76).
///
/// # Errors
///
/// [`NotRead::Tree`], the tree's own refusal, when its entries, or the
/// bytes of one of the codebase's files or of a project's file, cannot be
/// read; [`NotRead::NotATree`], when the entries that it lists are no
/// tree's (1.74).
pub(crate) fn read(
    tree: &(impl Tree + Sync),
    parser: &(impl Parser + Sync),
    projects: &impl Projects,
    threads: Threads,
    cache: Option<&impl Cache>,
) -> Result<AsRead, NotRead> {
    let entries = tree.entries()?;
    let through = read_through(&entries)?;
    let mut held = BTreeSet::new();
    let codebase = through.files.iter().filter(|file| {
        python(file.path.as_bytes()) && file.path.text().is_some() && held.insert(file.bytes_of)
    });
    let files: Vec<&TreePath> = codebase.map(|file| file.bytes_of).collect();
    let mut ahead = ahead(tree, parser, &files, threads, cache);
    let standing: Vec<String> = through
        .files
        .iter()
        .filter_map(|file| file.path.text().map(str::to_owned))
        .collect();
    // The place in `files` of the first file read that holds the bytes of each listed file: a second path of those bytes takes its facts from there.
    let mut first: BTreeMap<&TreePath, usize> = BTreeMap::new();
    let mut files: Vec<(String, Facts)> = Vec::new();
    let (mut bytes_of, mut not_text) = (Vec::new(), Vec::new());
    let (mut stated, mut unfounded) = (Vec::new(), Vec::new());
    for Standing { path, bytes_of: of } in &through.files {
        if python(path.as_bytes()) {
            let Some(text) = path.text() else {
                not_text.push(path.to_string());
                continue;
            };
            let read = first.get(*of).and_then(|place| files.get(*place));
            let facts = match (read, ahead.remove(*of)) {
                (Some((_, facts)), _) => facts.clone(),
                (None, Some(read)) => read?,
                // Every file that the codebase holds was read ahead; one that was not is read here, as it would be by one thread.
                (None, None) => parser.facts(&tree.bytes(of)?),
            };
            first.entry(*of).or_insert(files.len());
            files.push((text.to_owned(), facts));
            bytes_of.push((text.to_owned(), (*of).clone()));
        } else if name(path.as_bytes()) == PYPROJECT.as_bytes() {
            if path != *of {
                unfounded.push((path.clone(), (*of).clone()));
            } else if let Some((text, folder)) =
                path.text().and_then(|text| Some((text, project(text)?)))
            {
                let beside = beside(&through, &folder);
                let reading = projects.reading(&folder, &tree.bytes(path)?, &standing, &beside);
                stated.push(Stated {
                    folder,
                    file: text.to_owned(),
                    reading,
                });
            }
        }
    }
    let links = through.left_out.iter();
    let links = links.map(|left| (left.path.to_string(), not_through(left.why)));
    let nested = through.nested.iter().map(ToString::to_string);
    Ok(AsRead {
        files,
        bytes_of,
        left_out: LeftOut::new(links, nested, not_text),
        cut: through.cut,
        projects: stated,
        unfounded,
    })
}
