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

use std::num::NonZeroU32;
use std::path::Path;

use gix::bstr::ByteSlice as _;
use gix::glob::pattern::Case;
use gix::ignore::Search;
use gix::ignore::search::Ignore;
use gix::index::entry::Flags;
use ports::{Ignoring, TreeError};

use super::disk::What;
use super::failure::{in_no_words_of_a_file, unreadable};
use super::fold::Fold;
use super::place;
use super::walk::Rules;

/// How many bytes one file of rules holds at most: 4 MiB. The one home of
/// the number: the two files outside the folders, a folder's own and the
/// rules that the index holds for a folder are each held to it.
pub(crate) const MOST: usize = 4 * 1024 * 1024;

/// How a file of rules is parsed: as git parses one.
pub(crate) const AS_GIT: Ignore = Ignore {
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
) -> Result<(Search, Vec<u8>), TreeError> {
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
    let mut read = Vec::new();
    for (start, along, what) in stated.into_iter().chain([kept]) {
        let refused = |error: &std::io::Error| unreadable(what, error);
        if let Some(bytes) = place::read(start, along, MOST).map_err(|error| refused(&error))? {
            // A rule found here is named by the path that leads to it from
            // its start, as an answer names it (`Ignoring::file`).
            lists
                .add_patterns_buffer(&bytes, along.to_path_buf(), None, AS_GIT)
                .map_err(|error| refused(&error))?;
            let name = along.as_os_str().as_encoded_bytes();
            for run in [name, &bytes] {
                read.extend_from_slice(&u64::try_from(run.len()).unwrap_or(u64::MAX).to_le_bytes());
                read.extend_from_slice(run);
            }
        }
    }
    Ok((lists, read))
}

/// Gives the rules that the index holds for a folder's rules file, by the
/// file's path, where a sparse checkout left that file off the disk.
pub(super) type LeftOff<'tree> = dyn Fn(&[u8]) -> Result<Option<Vec<u8>>, TreeError> + 'tree;

/// What a refusal of the rules that the index holds for a folder names.
const LEFT_OFF: &str = "The rules of a folder that a sparse checkout left off the disk";

/// Returns the rules that `index` holds for the file `rules`, a folder's
/// `.gitignore`, where a sparse checkout left that file off the disk, read
/// from the objects that `opened` holds: `open` opens them, where
/// `opened` holds none yet, so that one listing opens them once, for the
/// first such file, and a listing with none opens nothing. None where the
/// index holds the file on disk, or does not hold it.
///
/// # Errors
///
/// [`TreeError::Unreadable`], when the objects cannot be opened, in the
/// system's own words where it gave them and never in the library's; and
/// as [`left_off`] says.
pub(super) fn read_left_off<O: gix::objs::Find + gix::objs::FindHeader>(
    index: &gix::index::State,
    rules: &[u8],
    opened: &std::cell::OnceCell<std::io::Result<O>>,
    open: impl FnOnce() -> std::io::Result<O>,
) -> Result<Option<Vec<u8>>, TreeError> {
    let Some(id) = left_off_at(index, rules) else {
        return Ok(None);
    };
    match opened.get_or_init(open) {
        Ok(objects) => left_off(objects, &id).map(Some),
        Err(error) => Err(unreadable(
            LEFT_OFF,
            &error.raw_os_error().map_or_else(
                || "the git library does not give them".to_owned(),
                |_| error.to_string(),
            ),
        )),
    }
}

/// Returns the object that `index` holds for the file `rules`, a folder's
/// `.gitignore`, where a sparse checkout left that file off the disk, as
/// git reads it there, with a full index: none where the index holds the
/// file on disk, or does not hold it. A sparse index holds such a folder
/// as one entry, and gives no object of it here.
fn left_off_at(index: &gix::index::State, rules: &[u8]) -> Option<gix::ObjectId> {
    index
        .entry_by_path(rules.as_bstr())
        .filter(|entry| entry.flags.contains(Flags::SKIP_WORKTREE))
        .map(|entry| entry.id)
}

/// Returns the rules that `objects` holds as the object `id`, that of a
/// folder's `.gitignore` that a sparse checkout left off the disk, as
/// [`left_off_at`] gives it.
///
/// # Errors
///
/// [`TreeError::Unreadable`], when the library does not give the object
/// that holds the rules, in the system's own words or in this crate's and
/// never in the library's, which may hold a piece of what it read; and
/// when the object holds more than [`MOST`] bytes, which is asked before
/// it is read.
fn left_off(
    objects: &(impl gix::objs::Find + gix::objs::FindHeader),
    id: &gix::ObjectId,
) -> Result<Vec<u8>, TreeError> {
    let refused = |why: &dyn std::fmt::Display| unreadable(LEFT_OFF, why);
    let ungiven = |error: &gix::Error| {
        refused(&in_no_words_of_a_file(
            error,
            "the git library does not give them",
        ))
    };
    let missing = || refused(&"the git library does not give them");
    let size = objects
        .try_header(id)
        .map_err(|error| ungiven(&error))?
        .ok_or_else(missing)?
        .size;
    if usize::try_from(size).map_or(true, |size| size > MOST) {
        return Err(refused(&format!(
            "they hold more than {MOST} bytes, the most that is read of one file"
        )));
    }
    let mut bytes = Vec::new();
    match objects.try_find(id, &mut bytes) {
        Ok(Some(object)) => Ok(object.data.to_vec()),
        Ok(None) => Err(missing()),
        Err(error) => Err(ungiven(&error)),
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
    /// Each folder's own file of rules that was handed over, from the disk
    /// or from the index, by its path as the repository holds it, with its
    /// bytes, in the order handed.
    read: Vec<(Vec<u8>, Vec<u8>)>,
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
            read: Vec::new(),
        }
    }

    /// Takes each folder's own file of rules that was handed over so far,
    /// by its path as the repository holds it, with its bytes, in the
    /// order of their paths: a file whose rules leave it out of the
    /// listing among them, since its rules are read all the same.
    pub(super) fn take_read(&mut self) -> Vec<(Vec<u8>, Vec<u8>)> {
        let mut read = std::mem::take(&mut self.read);
        read.sort_unstable();
        read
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
        let given = stated.or(of_the_index.as_deref());
        let bytes = given.unwrap_or_default();
        let refused = |error: &dyn std::fmt::Display| unreadable("A folder's exclude rules", error);
        let source = gix::path::from_byte_slice(&rules).map_err(|error| refused(&error))?;
        self.lists
            .add_patterns_buffer(bytes, source, Some(Path::new("")), AS_GIT)
            .map_err(|error| refused(&error))?;
        if let Some(bytes) = given {
            self.read.push((rules, bytes.to_vec()));
        }
        Ok(())
    }

    fn ignores(&self, path: &[u8], what: What) -> bool {
        self.matching(path, what).is_some()
    }
}

impl Excludes<'_> {
    /// Returns the rule that ignores `path`, at which `what` stands, a
    /// folder or something else, in the folder that the rules were last
    /// entered at, by its file and its line: none where the last rule that
    /// matches it takes it back, or none matches.
    pub(super) fn matching(&self, path: &[u8], what: What) -> Option<Ignoring> {
        let folder = what == What::Folder;
        let rule =
            self.lists
                .pattern_matching_relative_path(path.as_bstr(), Some(folder), self.case)?;
        if rule.pattern.is_negative() {
            return None;
        }
        named(rule.source, rule.sequence_number)
    }
}

/// Returns the rule of the file `source`, on line `line` from 1, as an
/// answer names it: none where the library gave no file or no line.
pub(crate) fn named(source: Option<&Path>, line: usize) -> Option<Ignoring> {
    let file = source?.to_str()?.to_owned();
    let line = NonZeroU32::new(u32::try_from(line).ok()?)?;
    Some(Ignoring { file, line })
}
