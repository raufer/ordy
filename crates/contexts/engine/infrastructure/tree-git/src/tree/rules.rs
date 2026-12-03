// SPDX-License-Identifier: MIT OR Apache-2.0
//! A working tree's exclude rules, the repository's own alone, as git
//! orders them: the exclude file that the repository's own configuration
//! states, by a path from the working tree's top, then the
//! repository's own `info/exclude`, then each folder's `.gitignore` from
//! the top down, a later one before an earlier, and in one file a later
//! rule before an earlier.
//!
//! The first two are judged and read when a tree is made, each by a way
//! that starts at a folder of the repository's and stays under it, as
//! `place.rs` says: one whose way leaves is not read, and refuses
//! nothing. A folder's own rules are
//! handed over by the walk, which reads them under the name that the
//! folder listed, and are held under the folder's path as the repository
//! holds it: the library only parses the rules and matches a path against
//! them, and reads no file of the working tree itself.
//!
//! One file of rules holds [`MOST`] bytes at most. A larger one is not
//! read: it refuses the working tree by its name, where it stands
//! outside the folders, and fails the listing, where it is a folder's
//! own, each as a file that cannot be read does, where git warns and
//! goes on: `tests/it/rules.rs` and `tests/it/place/bound.rs` hold the
//! two.

use std::collections::BTreeMap;
use std::path::Path;

use gix::bstr::ByteSlice as _;
use gix::glob::pattern::Case;
use gix::ignore::Search;
use gix::ignore::search::Ignore;
use gix::index::entry::Flags;
use ports::TreeError;

use super::disk::What;
use super::failure::{in_no_words_of_a_file, unreadable};
use super::fold::Fold;
use super::place;
use super::walk::Rules;

/// How many bytes one file of rules holds at most: 4 MiB. The one home of
/// the number: the two files outside the folders, a folder's own and the
/// rules that the index holds for a folder are each held to it.
pub(super) const MOST: usize = 4 * 1024 * 1024;

/// How a file of rules is parsed: as git parses one.
const AS_GIT: Ignore = Ignore {
    support_precious: false,
};

/// Returns the rules that stand outside the folders of the working tree
/// whose top is `top`: those of `stated`, the exclude file that the
/// repository's own configuration states by a path from the top; and
/// then those of the repository's own `info/exclude`, as git orders the
/// two. Each is looked for by a way that starts at a folder of the
/// repository's, the top for the first and the shared folder for the
/// second, and is read only where the way stays under its start: one
/// that leads nowhere states nothing, and one whose way leaves is not
/// read and refuses nothing.
///
/// # Errors
///
/// [`TreeError::Unreadable`], when the system will not say what stands on
/// the way to one of the two; when what a way ends at cannot be opened or
/// read, a folder among it, on which git stops; and when it holds more
/// than [`MOST`] bytes.
pub(super) fn outside(
    repository: &gix::Repository,
    top: &Path,
    stated: Option<&Path>,
) -> Result<Search, TreeError> {
    let stated = stated.map(|stated| {
        let what = "The exclude file that the repository's own configuration states";
        (top, stated, what)
    });
    let kept = (
        repository.common_dir(),
        Path::new("info/exclude"),
        "The repository's own `info/exclude`",
    );
    let mut lists = Search::default();
    for (start, along, what) in stated.into_iter().chain([kept]) {
        let refused = |error: &std::io::Error| unreadable(what, error);
        if let Some(bytes) = place::read(start, along, MOST).map_err(|error| refused(&error))? {
            lists
                .add_patterns_buffer(&bytes, start.join(along), None, AS_GIT)
                .map_err(|error| refused(&error))?;
        }
    }
    Ok(lists)
}

/// Gives the rules that the index holds for a folder's rules file, by the
/// file's path, where a sparse checkout left that file off the disk.
pub(super) type LeftOff<'tree> = dyn Fn(&[u8]) -> Result<Option<Vec<u8>>, TreeError> + 'tree;

/// Returns the rules that `index` holds for the file `rules`, a folder's
/// `.gitignore`, where a sparse checkout left that file off the disk, as
/// git reads them there, with a full index. A sparse index holds such a
/// folder as one entry, and gives no rules of it here.
///
/// # Errors
///
/// [`TreeError::Unreadable`], when the library does not give the object
/// that holds the rules, in the system's own words or in this crate's and
/// never in the library's, which may hold a piece of what it read; and
/// when the object holds more than [`MOST`] bytes, which is asked before
/// it is read.
pub(super) fn left_off(
    repository: &gix::Repository,
    index: &gix::index::State,
    rules: &[u8],
) -> Result<Option<Vec<u8>>, TreeError> {
    let skipped = index
        .entry_by_path(rules.as_bstr())
        .filter(|entry| entry.flags.contains(Flags::SKIP_WORKTREE));
    let Some(entry) = skipped else {
        return Ok(None);
    };
    let refused = |why: &dyn std::fmt::Display| {
        let what = "The rules of a folder that a sparse checkout left off the disk";
        unreadable(what, why)
    };
    let ungiven = |error: &gix::Error| {
        refused(&in_no_words_of_a_file(
            error,
            "the git library does not give them",
        ))
    };
    let size = repository
        .find_header(entry.id)
        .map_err(|error| ungiven(&error))?
        .size();
    if usize::try_from(size).map_or(true, |size| size > MOST) {
        return Err(refused(&format!(
            "they hold more than {MOST} bytes, the most that is read of one file"
        )));
    }
    match repository.find_object(entry.id) {
        Ok(object) => Ok(Some(object.data.clone())),
        Err(error) => Err(ungiven(&error)),
    }
}

/// The rules that the index holds for each folder's `.gitignore` that a
/// sparse checkout left off the disk, by the file's path, as [`left_off`]
/// gives them, or why it does not.
pub(super) type HeldOff = BTreeMap<Vec<u8>, Result<Option<Vec<u8>>, TreeError>>;

/// Returns the rules that `index` holds for each `.gitignore` that a
/// sparse checkout left off the disk, read from `repository` as
/// [`left_off`] reads them, by the file's path: read when a tree is made,
/// with its index, so that a listing asks nothing more of the repository,
/// and a refusal is kept for the listing that asks for those rules.
pub(super) fn held_off(repository: &gix::Repository, index: &gix::index::State) -> HeldOff {
    let mut held = HeldOff::new();
    for entry in index.entries() {
        let path: &[u8] = entry.path(index);
        let named = path.rsplit(|byte| *byte == b'/').next() == Some(b".gitignore".as_slice());
        let skipped = entry.flags.contains(Flags::SKIP_WORKTREE);
        if named && skipped && !held.contains_key(path) {
            held.insert(path.to_vec(), left_off(repository, index, path));
        }
    }
    held
}

/// Holds the rules of one listing of a working tree: the ones that stand
/// outside its folders, and above them one list for each folder from the
/// top down to the one that the walk is at.
pub(super) struct Excludes<'tree> {
    /// What gives the rules of a folder that a sparse checkout left off
    /// the disk.
    left_off: &'tree LeftOff<'tree>,
    /// The lists of rules, the later before the earlier.
    lists: Search,
    /// How many of the lists stand outside the folders.
    outside: usize,
    /// Whether a rule matches a name in another case.
    case: Case,
}

impl<'tree> Excludes<'tree> {
    /// Returns the rules of a listing that starts with `outside`, the
    /// rules that stand outside the folders, matches a name in any case
    /// where the repository ignores case, as `fold` says, and asks
    /// `left_off` for the rules of a folder that states none on disk.
    pub(super) fn over(left_off: &'tree LeftOff<'tree>, outside: &Search, fold: Fold) -> Self {
        Self {
            left_off,
            lists: outside.clone(),
            outside: outside.patterns.len(),
            case: if fold.case {
                Case::Fold
            } else {
                Case::Sensitive
            },
        }
    }
}

impl Rules for Excludes<'_> {
    fn enter(
        &mut self,
        depth: usize,
        folder: &[u8],
        stated: Option<&[u8]>,
    ) -> Result<(), TreeError> {
        // The lists of the folders that the walk has left go: what stays
        // is one for each folder above this one.
        self.lists.patterns.truncate(self.outside + depth);
        let mut rules = folder.to_vec();
        if !rules.is_empty() {
            rules.push(b'/');
        }
        rules.extend_from_slice(b".gitignore");
        let of_the_index = match stated {
            Some(_) => None,
            None => (self.left_off)(&rules)?,
        };
        let bytes = stated.or(of_the_index.as_deref()).unwrap_or_default();
        let refused = |error: &dyn std::fmt::Display| unreadable("A folder's exclude rules", error);
        let source = gix::path::from_byte_slice(&rules).map_err(|error| refused(&error))?;
        self.lists
            .add_patterns_buffer(bytes, source, Some(Path::new("")), AS_GIT)
            .map_err(|error| refused(&error))
    }

    fn ignores(&self, path: &[u8], what: What) -> bool {
        let folder = what == What::Folder;
        self.lists
            .pattern_matching_relative_path(path.as_bstr(), Some(folder), self.case)
            .is_some_and(|rule| !rule.pattern.is_negative())
    }
}
