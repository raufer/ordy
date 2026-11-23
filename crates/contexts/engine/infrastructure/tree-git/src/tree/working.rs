// SPDX-License-Identifier: MIT OR Apache-2.0
//! The working tree of a repository, read from its index and the disk:
//! what stands in it, each file's token and its bytes.
//!
//! Its files are the paths of the index that stand on disk, together with
//! the untracked paths that neither the repository's exclude rules nor the
//! user's own exclude file ignore: what
//! `git ls-files --cached --others --exclude-standard` lists, less the
//! tracked files that stand on disk no longer. So a tracked file that an
//! ignore pattern matches is listed. The listing says what the tree
//! holds; the bytes and the token of any file under the working tree's
//! folder are given, those of an ignored file too.
//!
//! Each path is listed under the bytes by which its folders list it, and
//! once. A tracked file that was renamed only in a way that the
//! repository holds to be no change, by case or by Unicode normalisation,
//! is listed under the name on disk, where git names it as its index
//! does. The untracked paths are found by this crate's own walk of the
//! names that the folders listed, as git walks a working tree, and the
//! library is asked one thing of each: whether an exclude rule ignores
//! it. So every path that the listing holds is one that the same tree
//! reads, and a folder that cannot be listed is a refusal, and never an
//! empty folder.
//!
//! What is not read: nothing is read through a link, so a path with a link
//! among the folders above it is not listed, and a link is named with its
//! target; a submodule, and any nested repository, is named and not
//! entered; nothing of a repository's own folder is a path; a path of the
//! index that does not stand on disk is not listed, whatever a sparse
//! checkout or its skip-worktree bit says of it, and a folder that a
//! sparse index holds in place of its files is none; the assume-unchanged
//! bit is not consulted, since every file that is asked for is read from
//! disk; and no filter is applied, so a file whose bytes on disk differ
//! from its object only by a line-end or another filter reads with the
//! bytes on disk.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use gix::bstr::ByteSlice as _;
use gix::index::entry::Mode;
use gix::worktree::stack::state::ignore::Source;
use ports::{Entry, Stands, Token, TreeError, TreePath};

use super::disk::{Disk, Found, What};
use super::failure::{file, said, unreadable};

/// Returns every entry of the working tree, in the order of their paths.
pub(super) fn entries(
    repository: &gix::Repository,
    index: &gix::index::State,
    disk: &mut Disk,
) -> Result<Vec<Entry>, TreeError> {
    let mut held: BTreeMap<TreePath, Stands> = BTreeMap::new();
    // The index's paths at which a folder stands now: what is beneath one
    // is the walk's to find.
    let mut replaced = BTreeSet::new();
    for tracked in index.entries() {
        // A folder that a sparse index holds in place of its files never
        // stands on disk, and its path, which ends in `/`, is no path.
        if tracked.mode.is_sparse() {
            continue;
        }
        let path = TreePath::new(tracked.path(index).to_vec())?;
        match disk.tracked(&path)? {
            Some(found) if found.what == What::Folder => {
                replaced.insert(found.path);
            }
            Some(found) => hold(&mut held, found)?,
            None => {}
        }
    }
    let mut ignored = rules(repository, index)?;
    for found in disk.untracked(&replaced, &mut ignored)? {
        hold(&mut held, found)?;
    }
    Ok(held
        .into_iter()
        .map(|(path, stands)| Entry { path, stands })
        .collect())
}

/// Holds what was found on disk as an entry, under the bytes by which the
/// disk lists it, where it is a file, a link or a nested repository; a
/// path that is held already stays as it is.
fn hold(held: &mut BTreeMap<TreePath, Stands>, found: Found) -> Result<(), TreeError> {
    let path = TreePath::new(found.path)?;
    let stands = match found.what {
        What::File => Stands::File,
        What::Link => Stands::Link(target(&found.place, &path)?),
        What::Nested => Stands::Nested,
        What::Folder | What::Other => return Ok(()),
    };
    held.entry(path).or_insert(stands);
    Ok(())
}

/// Returns the token of the file at each of `paths`, in their order: the
/// id that git gives the bytes that stand on disk, with no filter applied.
pub(super) fn tokens(
    repository: &gix::Repository,
    disk: &mut Disk,
    paths: &[TreePath],
) -> Result<Vec<Token>, TreeError> {
    paths
        .iter()
        .map(|path| {
            let bytes = bytes(disk, path)?;
            gix::objs::compute_hash(repository.object_hash(), gix::objs::Kind::Blob, &bytes)
                .map(|id| Token::new(id.as_bytes()))
                .map_err(|error| file(path, &error))
        })
        .collect()
}

/// Returns the bytes of the file at `path`, as they stand on disk, or why
/// it is no file of the working tree: nothing stands there by that exact
/// name, or a folder does, or a folder above it is no plain folder; or a
/// link or a nested repository stands there.
pub(super) fn bytes(disk: &mut Disk, path: &TreePath) -> Result<Vec<u8>, TreeError> {
    let stands = disk.stands(path)?.map(|found| (found.place, found.what));
    match stands {
        Some((place, What::File)) => std::fs::read(&place).map_err(|error| file(path, &error)),
        Some((_, What::Link | What::Nested)) => Err(TreeError::NotAFile { path: path.clone() }),
        Some((_, What::Folder | What::Other)) | None => {
            Err(TreeError::NoSuchFile { path: path.clone() })
        }
    }
}

/// Returns the target of the link at `place`, as the link states it.
fn target(place: &Path, path: &TreePath) -> Result<Vec<u8>, TreeError> {
    let target = std::fs::read_link(place).map_err(|error| file(path, &error))?;
    match gix::path::into_bstr(target) {
        Ok(target) => Ok(target.into_owned().into()),
        Err(error) => Err(file(path, &error)),
    }
}

/// Returns what says whether an exclude rule of the working tree ignores
/// a path, which is given as the repository holds its name, with whether
/// it is a folder: the repository's own rules, its `.gitignore` files as
/// they stand on disk among them, and the exclude file that the
/// repository was opened with. A path beneath a folder that a rule
/// ignores is ignored.
fn rules<'tree>(
    repository: &'tree gix::Repository,
    index: &'tree gix::index::State,
) -> Result<impl FnMut(&[u8], bool) -> Result<bool, TreeError> + 'tree, TreeError> {
    let refused = |error: &gix::Error| unreadable("The working tree's exclude rules", &said(error));
    let mut rules = repository
        .excludes(index, None, Source::WorktreeThenIdMappingIfNotSkipped)
        .map_err(|error| refused(&error))?;
    Ok(move |path: &[u8], folder: bool| {
        let mode = if folder { Mode::DIR } else { Mode::FILE };
        rules
            .at_entry(path.as_bstr(), Some(mode))
            .map(|at| at.is_excluded())
            .map_err(|error| refused(&error))
    })
}
