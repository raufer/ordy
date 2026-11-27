// SPDX-License-Identifier: MIT OR Apache-2.0
//! A working tree's exclude rules, the repository's own alone, as git
//! orders them: the exclude file that the repository's own configuration
//! states, where that file stands inside the repository, then the
//! repository's own `info/exclude`, then each folder's `.gitignore` from
//! the top down, a later one before an earlier, and in one file a later
//! rule before an earlier.
//!
//! The first two are judged and read when a tree is made, each only where
//! it stands inside the repository, as `place.rs` says: one that stands
//! outside is not read, and refuses nothing. A folder's own rules are
//! handed over by the walk, which reads them under the name that the
//! folder listed, and are held under the folder's path as the repository
//! holds it: the library only parses the rules and matches a path against
//! them, and reads no file of the working tree itself.

use std::path::Path;

use gix::bstr::ByteSlice as _;
use gix::glob::pattern::Case;
use gix::ignore::Search;
use gix::ignore::search::Ignore;
use gix::index::entry::Flags;
use ports::TreeError;

use super::disk::What;
use super::failure::{said, unreadable};
use super::fold::Fold;
use super::place;
use super::walk::Rules;

/// How a file of rules is parsed: as git parses one.
const AS_GIT: Ignore = Ignore {
    support_precious: false,
};

/// Returns the rules that stand outside the folders of the working tree
/// whose top is `top`: those of `stated`, the exclude file that the
/// repository's own configuration states, its path taken from the top
/// where it is not absolute, as git, which runs at the top, takes it;
/// and then those of the repository's own `info/exclude`, as git orders
/// the two. Each is read only where it stands inside the repository,
/// under the top or under the repository's own folder, which a linked
/// working tree shares, and from the one opening of its path as written:
/// one that leads nowhere states nothing, and one that stands outside is
/// not read and refuses nothing.
///
/// # Errors
///
/// [`TreeError::Unreadable`], when the system will not say where one of
/// the two leads, and when one that stands inside the repository cannot
/// be opened or read, a folder among it, on which git stops.
pub(super) fn outside(
    repository: &gix::Repository,
    top: &Path,
    stated: Option<&Path>,
) -> Result<Search, TreeError> {
    let own = [top, repository.common_dir()];
    let stated = stated.map(|stated| {
        let what = "The exclude file that the repository's own configuration states";
        (top.join(stated), what)
    });
    let kept = repository.common_dir().join("info").join("exclude");
    let mut lists = Search::default();
    for (file, what) in stated
        .into_iter()
        .chain([(kept, "The repository's own `info/exclude`")])
    {
        let refused = |error: &std::io::Error| unreadable(what, error);
        if let Some(bytes) = place::read(&file, &own).map_err(|error| refused(&error))? {
            lists
                .add_patterns_buffer(&bytes, file, None, AS_GIT)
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
    match repository.find_object(entry.id) {
        Ok(object) => Ok(Some(object.data.clone())),
        Err(error) => Err(unreadable(
            "The rules of a folder that a sparse checkout left off the disk",
            &said(&error),
        )),
    }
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
