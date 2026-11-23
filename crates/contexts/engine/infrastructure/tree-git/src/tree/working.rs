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
//! What is not read: nothing is read through a link, so a path with a link
//! among the folders above it is not listed, and a link is named with its
//! target; a submodule, and any nested repository, is named and not
//! entered; a path of the index that does not stand on disk is not listed,
//! whatever a sparse checkout or its skip-worktree bit says of it; the
//! assume-unchanged bit is not consulted, since every file that is asked
//! for is read from disk; and no filter is applied, so a file whose bytes
//! on disk differ from its object only by a line-end or another filter
//! reads with the bytes on disk.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::AtomicBool;

use gix::bstr::{BStr, ByteSlice as _};
use gix::dir::entry::Kind as OnDisk;
use gix::dir::walk::EmissionMode;
use gix::index::entry::Mode;
use ports::{Entry, Stands, Token, TreeError, TreePath};

use super::disk::{Disk, nested};
use super::failure::{file, unreadable};

/// Returns every entry of the working tree, in the order of their paths.
pub(super) fn entries(
    repository: &gix::Repository,
    disk: &mut Disk,
) -> Result<Vec<Entry>, TreeError> {
    let index = repository
        .index_or_empty()
        .map_err(|error| unreadable("The repository's index", &error))?;
    let mut held: BTreeMap<TreePath, Stands> = BTreeMap::new();
    for tracked in index.entries() {
        let path = TreePath::new(tracked.path(&index).to_vec())?;
        let Some((place, metadata)) = disk.stands(&path) else {
            continue;
        };
        let stands = if tracked.mode == Mode::COMMIT {
            metadata.is_dir().then_some(Stands::Nested)
        } else if metadata.is_file() {
            Some(Stands::File)
        } else if metadata.is_symlink() {
            Some(Stands::Link(target(&place, &path)?))
        } else {
            None
        };
        if let Some(stands) = stands {
            held.insert(path, stands);
        }
    }
    for (path, on_disk) in untracked(repository, &index)? {
        let stands = match on_disk {
            OnDisk::File => Stands::File,
            OnDisk::Symlink => match disk.stands(&path) {
                Some((place, _)) => Stands::Link(target(&place, &path)?),
                None => continue,
            },
            OnDisk::Repository => Stands::Nested,
            OnDisk::Directory | OnDisk::Untrackable => continue,
        };
        held.entry(path).or_insert(stands);
    }
    Ok(held
        .into_iter()
        .map(|(path, stands)| Entry { path, stands })
        .collect())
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
            let bytes = bytes(repository, disk, path)?;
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
pub(super) fn bytes(
    repository: &gix::Repository,
    disk: &mut Disk,
    path: &TreePath,
) -> Result<Vec<u8>, TreeError> {
    let Some((place, metadata)) = disk.stands(path) else {
        return Err(TreeError::NoSuchFile { path: path.clone() });
    };
    if metadata.is_file() {
        return std::fs::read(&place).map_err(|error| file(path, &error));
    }
    let is_nested = metadata.is_dir() && (nested(&place) || pinned(repository, path));
    if metadata.is_symlink() || is_nested {
        Err(TreeError::NotAFile { path: path.clone() })
    } else {
        Err(TreeError::NoSuchFile { path: path.clone() })
    }
}

/// Returns whether the index holds a nested repository at `path`.
fn pinned(repository: &gix::Repository, path: &TreePath) -> bool {
    repository.index_or_empty().is_ok_and(|index| {
        index
            .entry_by_path(path.as_bytes().as_bstr())
            .is_some_and(|tracked| tracked.mode == Mode::COMMIT)
    })
}

/// Returns the target of the link at `place`, as the link states it.
fn target(place: &Path, path: &TreePath) -> Result<Vec<u8>, TreeError> {
    let target = std::fs::read_link(place).map_err(|error| file(path, &error))?;
    match gix::path::into_bstr(target) {
        Ok(target) => Ok(target.into_owned().into()),
        Err(error) => Err(file(path, &error)),
    }
}

/// Returns the untracked paths of the working tree that neither the
/// repository's exclude rules nor the user's exclude file ignore, each
/// with what it is on disk: the walk is asked for nothing that is tracked,
/// ignored or pruned.
fn untracked(
    repository: &gix::Repository,
    index: &gix::index::State,
) -> Result<Vec<(TreePath, OnDisk)>, TreeError> {
    let walked = |error: &dyn std::fmt::Display| unreadable("The working tree's folders", error);
    let options = repository
        .dirwalk_options()
        .map_err(|error| walked(&error))?
        .emit_tracked(false)
        .emit_untracked(EmissionMode::Matching)
        .emit_ignored(None)
        .emit_pruned(false)
        .emit_empty_directories(false);
    let mut collected = gix::dir::walk::delegate::Collect::default();
    repository
        .dirwalk(
            index,
            None::<&BStr>,
            &AtomicBool::new(false),
            options,
            &mut collected,
        )
        .map_err(|error| walked(&error))?;
    let mut untracked = Vec::new();
    for (entry, _) in collected.unorded_entries {
        if let Some(on_disk) = entry.disk_kind {
            untracked.push((TreePath::new(entry.rela_path)?, on_disk));
        }
    }
    Ok(untracked)
}
