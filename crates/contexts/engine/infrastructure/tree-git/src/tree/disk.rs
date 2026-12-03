// SPDX-License-Identifier: MIT OR Apache-2.0
//! Finds a path of a working tree on disk: by the names that its folders
//! list, through no link, into no nested repository, and never into a
//! repository's own folder.
//!
//! A part of a path is handed to the system only after the folder above it
//! listed a name of exactly those bytes. So a spelling that the system
//! would fold, by case or by Unicode normalisation, names nothing; and so
//! does a part that the system would read otherwise than as one name, a
//! climb, a drive, another root, a name with a dot or a space dropped from
//! its end, or a stream of a file, since no folder lists such a name.
//! Two looks are the exception, and neither finds a path of the tree:
//! where a folder lists `.git` or `.gitignore` in another case alone, the
//! name of exactly those bytes, which git opens, is asked of the system,
//! to tell whether the disk folds case and so gives git the entry there.
//! `tests/it/nested.rs` and `tests/it/rules.rs` hold the two, each by a
//! test named for where the disk folds case.
//!
//! A tree is one reading of the disk's names: which names a folder lists
//! is remembered from the first look at it, with whether the folder was
//! then the top of a nested repository, and every path that the tree
//! lists or reads is found through those names, the untracked ones and
//! each folder's own exclude rules too. So a path which the tree lists is
//! one that it reads, and a folder that cannot be listed is a refusal.
//! What stands at a name is looked at in each request, and so is each
//! folder above it: a folder that became a link since the last request is
//! passed no longer.

use std::borrow::Cow;
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::Metadata;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use gix::index::entry::{Mode, Stage};
use ports::{Stamp, TreeError, TreePath};

use super::failure;
use super::fold::{Fold, OWN};
use super::nested::{self, holds_a_repository};

/// The name by which git opens the file of a folder's own exclude rules,
/// whatever the repository states of case: the file of these bytes, or
/// one of the name in another case, where the disk folds case.
const RULES: &[u8] = b".gitignore";

/// Says what stands at a path on disk: the thing itself, and not what a
/// link there points at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum What {
    /// A file.
    File,
    /// A symbolic link.
    Link,
    /// A file that holds a link's text: what stands for a link of the
    /// index where the repository states that its system has none.
    LinkText,
    /// A folder that is the top of a nested repository.
    Nested,
    /// A folder of the working tree itself.
    Folder,
    /// Anything else, such as a socket or a pipe.
    Other,
}

/// Says how a link of the index stands in the working tree, as the
/// repository's own `core.symlinks` states it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Links {
    /// As a link: what git holds where the setting states nothing.
    AsLinks,
    /// As a plain file that holds the link's text, on a system that has
    /// no links.
    AsText,
}

/// Is a path as it was found on disk.
pub(super) struct Found {
    /// The path by the bytes under which the folders list its parts.
    pub(super) path: Vec<u8>,
    /// Where it stands.
    pub(super) place: PathBuf,
    /// What stands there.
    pub(super) what: What,
    /// What the system said of it when it was looked at, where it is a
    /// file.
    pub(super) stamp: Option<Stamp>,
}

/// Says by which spellings a part of a path is looked for in its folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Spelled {
    /// By its exact bytes alone.
    Exactly,
    /// By its exact bytes, and else by another spelling that the
    /// repository holds to be the same name.
    AsTheRepositoryFolds,
}

/// Holds what one folder listed when the tree first looked at it.
pub(super) struct Listed {
    /// The names that the folder lists.
    pub(super) names: BTreeSet<Vec<u8>>,
    /// Whether the folder held, at that look, a `.git` that makes it a
    /// repository of its own, as `nested.rs` tells one.
    repository: bool,
    /// The one of its names that git opens, at that look, as the file of
    /// its own exclude rules, where it lists one.
    pub(super) rules: Option<Vec<u8>>,
}

/// Remembers what the folders of a working tree hold, so that each is
/// asked of the disk once in a tree's life, and finds each path through
/// what they listed.
pub(super) struct Disk {
    /// The folder that the working tree stands in, as an absolute path.
    pub(super) top: PathBuf,
    /// Which spellings of a name the repository holds to be one.
    pub(super) fold: Fold,
    /// The folders that the index holds paths beneath, each by what its
    /// path folds to: folders of the working tree itself, whatever they
    /// hold.
    tracked: BTreeSet<Vec<u8>>,
    /// The paths that the index holds as nested repositories, each by what
    /// it folds to.
    pinned: BTreeSet<Vec<u8>>,
    /// The paths that the index holds, each by what it folds to, a nested
    /// repository's among them: what the walk of the untracked paths
    /// leaves to the index, as git does.
    pub(super) files: BTreeSet<Vec<u8>>,
    /// The paths that the index holds as links, each by what it folds
    /// to, where the repository states that its system has no links: a
    /// plain file at one holds the link's text, as git takes it. Empty
    /// where the system has links.
    links: BTreeSet<Vec<u8>>,
    /// The repository's own folder, as the names under the top give it.
    own: Option<PathBuf>,
    /// What each folder listed, by the folder's path from the top, the
    /// top's own under no bytes.
    listed: BTreeMap<Vec<u8>, Listed>,
    /// The folders that the request in hand has passed.
    passed: BTreeSet<Vec<u8>>,
}

impl Disk {
    /// Returns the memory of no folder under `top`, for a repository that
    /// folds names as `fold` says, whose index is `index` and in whose
    /// working tree a link stands as `links` says.
    ///
    /// Where a link stands as text, a path is a link's by the entry of
    /// the index whose mode git gives a file that is added there
    /// (`ce_mode_from_stat` and `index_name_pos_also_unmerged` of its
    /// `read-cache`): the path's one entry; or, where the path is not
    /// merged, its second stage, and else the first stage that it has.
    pub(super) fn under(top: PathBuf, fold: Fold, index: &gix::index::State, links: Links) -> Self {
        let mut tracked = BTreeSet::new();
        let mut pinned = BTreeSet::new();
        let mut files = BTreeSet::new();
        let mut as_text = BTreeSet::new();
        for entry in index.entries() {
            let key = fold.path_key(entry.path(index)).into_owned();
            let decides = !files.contains(&key) || entry.stage() == Stage::Ours;
            if links == Links::AsText && decides {
                if entry.mode == Mode::SYMLINK {
                    as_text.insert(key.clone());
                } else {
                    as_text.remove(&key);
                }
            }
            let ends = key.iter().enumerate().filter(|(_, byte)| **byte == b'/');
            for folder in ends.filter_map(|(at, _)| key.get(..at)) {
                if !tracked.contains(folder) {
                    tracked.insert(folder.to_vec());
                }
            }
            if entry.mode == Mode::COMMIT {
                pinned.insert(key.clone());
            }
            files.insert(key);
        }
        Self {
            own: nested::own(&top),
            top,
            fold,
            tracked,
            pinned,
            files,
            links: as_text,
            listed: BTreeMap::new(),
            passed: BTreeSet::new(),
        }
    }

    /// Forgets which folders the last request passed, so that the request
    /// in hand looks once more at each folder above its paths.
    pub(super) fn afresh(&mut self) {
        self.passed.clear();
    }

    /// Returns the path `path` as it stands on disk, by its exact bytes.
    ///
    /// It returns nothing where no folder lists a part of the path by its
    /// exact bytes, where a part names a repository's own folder, or where
    /// a folder above the path is no plain folder: a link, a file, or a
    /// nested repository, beneath which the tree holds nothing.
    ///
    /// # Errors
    ///
    /// [`TreeError::Unreadable`], when a folder cannot be listed or what
    /// stands at a name cannot be looked at.
    pub(super) fn stands(&mut self, path: &TreePath) -> Result<Option<Found>, TreeError> {
        self.found(path.as_bytes(), Spelled::Exactly)
    }

    /// Returns the path `path` of the index as it stands on disk: by its
    /// exact bytes, or, where a folder lists no such name, under the name
    /// that the folder does list and that the repository holds to be
    /// another spelling of it. Otherwise as [`Disk::stands`].
    pub(super) fn tracked(&mut self, path: &TreePath) -> Result<Option<Found>, TreeError> {
        self.found(path.as_bytes(), Spelled::AsTheRepositoryFolds)
    }

    /// Returns `path` as it stands on disk, each part looked for in its
    /// folder as `spelled` says.
    fn found(&mut self, path: &[u8], spelled: Spelled) -> Result<Option<Found>, TreeError> {
        let mut place = self.top.clone();
        let mut on_disk: Vec<u8> = Vec::new();
        let mut parts = path.split(|byte| *byte == b'/').peekable();
        while let Some(part) = parts.next() {
            let Some(name) = self.name(&on_disk, &place, part, spelled)? else {
                return Ok(None);
            };
            let Ok(named) = gix::path::from_byte_slice(&name) else {
                return Ok(None);
            };
            place.push(named);
            if !on_disk.is_empty() {
                on_disk.push(b'/');
            }
            on_disk.extend_from_slice(&name);
            if parts.peek().is_none() {
                let Some(metadata) = looked(&place, &on_disk)? else {
                    return Ok(None);
                };
                let what = if metadata.is_file() {
                    self.a_file(&on_disk)
                } else if metadata.is_symlink() {
                    What::Link
                } else if !metadata.is_dir() {
                    What::Other
                } else if self.nested(&on_disk, &place)? {
                    What::Nested
                } else {
                    What::Folder
                };
                let stamp = (what == What::File).then(|| stamped(&metadata));
                let path = on_disk;
                return Ok(Some(Found {
                    path,
                    place,
                    what,
                    stamp,
                }));
            }
            if !self.passes(&on_disk, &place)? {
                return Ok(None);
            }
        }
        Ok(None)
    }

    /// Returns what a plain file at `path` is: the text of a link, where
    /// the repository states that its system has no links and the index
    /// holds the path as a link, as git takes such a file; and a file
    /// otherwise, as every file is that the index does not hold.
    pub(super) fn a_file(&self, path: &[u8]) -> What {
        if self.links.contains(self.fold.path_key(path).as_ref()) {
            What::LinkText
        } else {
            What::File
        }
    }

    /// Returns the name under which the folder at `place`, whose path is
    /// `folder`, lists `part`: `part` itself, where the folder lists a
    /// name of exactly those bytes; else, where `spelled` allows another
    /// spelling, the first name in the order of bytes that the repository
    /// holds to be one. A part that names a repository's own folder is no
    /// name of a working tree, in any case of its letters where the
    /// repository ignores case.
    fn name<'part>(
        &mut self,
        folder: &[u8],
        place: &Path,
        part: &'part [u8],
        spelled: Spelled,
    ) -> Result<Option<Cow<'part, [u8]>>, TreeError> {
        let fold = self.fold;
        if fold.own(part) {
            return Ok(None);
        }
        let names = &self.listing(folder, place)?.names;
        if names.contains(part) {
            return Ok(Some(Cow::Borrowed(part)));
        }
        if spelled == Spelled::Exactly || fold.none() {
            return Ok(None);
        }
        let key = fold.key(part);
        let other = names.iter().find(|name| fold.key(name) == key);
        Ok(other.cloned().map(Cow::Owned))
    }

    /// Returns what the folder at `place`, whose path is `folder`, listed
    /// when the tree first looked at it, looking now where it has not.
    pub(super) fn listing(&mut self, folder: &[u8], place: &Path) -> Result<&Listed, TreeError> {
        match self.listed.entry(folder.to_vec()) {
            Entry::Occupied(kept) => Ok(kept.into_mut()),
            Entry::Vacant(room) => {
                let listed = listed(&self.top, self.own.as_deref(), folder, place)?;
                Ok(room.insert(listed))
            }
        }
    }

    /// Returns whether a path may pass the folder at `place`, whose path
    /// is `folder`: whether it is a folder itself, and no link to one, and
    /// no nested repository's top. A folder is looked at once in a
    /// request.
    fn passes(&mut self, folder: &[u8], place: &Path) -> Result<bool, TreeError> {
        if self.passed.contains(folder) {
            return Ok(true);
        }
        let plain = looked(place, folder)?.is_some_and(|metadata| metadata.is_dir());
        let passed = plain && !self.nested(folder, place)?;
        if passed {
            self.passed.insert(folder.to_vec());
        }
        Ok(passed)
    }

    /// Returns whether the folder at `place`, whose path is `folder`, is
    /// the top of a nested repository, as git decides it. A path that the
    /// index holds as a nested repository is one, whatever the folder
    /// holds; a folder that the index holds paths beneath is none,
    /// whatever it holds; and any other folder is one where it held, when
    /// the tree first looked at it, a `.git` that is a repository's own
    /// folder, or a file that names one, and not the own folder of the
    /// repository that is read. So one tree gives one answer for
    /// a folder, whatever is made or emptied in it later.
    pub(super) fn nested(&mut self, folder: &[u8], place: &Path) -> Result<bool, TreeError> {
        let key = self.fold.path_key(folder);
        if self.pinned.contains(key.as_ref()) {
            return Ok(true);
        }
        if self.tracked.contains(key.as_ref()) {
            return Ok(false);
        }
        Ok(self.listing(folder, place)?.repository)
    }
}

/// Returns what the folder at `place`, whose path is `folder`, lists, in
/// the working tree whose top is `top` and whose repository's own folder
/// is `own`.
fn listed(
    top: &Path,
    own: Option<&Path>,
    folder: &[u8],
    place: &Path,
) -> Result<Listed, TreeError> {
    let refused = |error: std::io::Error| failure::folder(folder, &error);
    let mut names = BTreeSet::new();
    for entry in std::fs::read_dir(place).map_err(refused)? {
        let name = entry.map_err(refused)?.file_name();
        if let Ok(name) = gix::path::os_string_into_bstring(name) {
            names.insert(Vec::from(name));
        }
    }
    let has_a_git = names.iter().any(|name| name.eq_ignore_ascii_case(OWN));
    let repository = has_a_git && holds_a_repository(top, own, place);
    let rules = rules_among(&names, folder, place)?;
    Ok(Listed {
        names,
        repository,
        rules,
    })
}

/// Returns the one of `names`, what the folder at `place`, whose path is
/// `folder`, lists, that git opens as the file of the folder's own exclude
/// rules: the name by its exact bytes; else the first in their order that
/// is the name in another case, where the disk gives something under the
/// exact bytes too, as a disk that folds case does. So the disk decides
/// it, as it does for git, which opens the file by its name.
///
/// # Errors
///
/// [`TreeError::Unreadable`], when what stands under the exact bytes
/// cannot be looked at.
fn rules_among(
    names: &BTreeSet<Vec<u8>>,
    folder: &[u8],
    place: &Path,
) -> Result<Option<Vec<u8>>, TreeError> {
    if names.contains(RULES) {
        return Ok(Some(RULES.to_vec()));
    }
    let Some(other) = names.iter().find(|name| name.eq_ignore_ascii_case(RULES)) else {
        return Ok(None);
    };
    let mut path = folder.to_vec();
    if !path.is_empty() {
        path.push(b'/');
    }
    path.extend_from_slice(RULES);
    let folds = looked(&place.join(".gitignore"), &path)?.is_some();
    Ok(folds.then(|| other.clone()))
}

/// Returns what the system says of what stands at `place`, whose path is
/// `path`, itself and not what a link there points at, or nothing where
/// nothing stands there.
pub(super) fn looked(place: &Path, path: &[u8]) -> Result<Option<Metadata>, TreeError> {
    match std::fs::symlink_metadata(place) {
        Ok(metadata) => Ok(Some(metadata)),
        Err(error) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
            Ok(None)
        }
        Err(error) => Err(failure::place(path, &error)),
    }
}

/// Returns the stamp of a file that `metadata` says: its size, the times
/// of its last change of bytes and of record, and, on a system of Unix's
/// kind, its device, record and mode; elsewhere, the time at which it was
/// made stands for the second time, and the rest are naught.
pub(super) fn stamped(metadata: &Metadata) -> Stamp {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let at = |seconds: i64, nanoseconds: i64| {
            i128::from(seconds) * 1_000_000_000 + i128::from(nanoseconds)
        };
        Stamp {
            size: metadata.size(),
            modified: at(metadata.mtime(), metadata.mtime_nsec()),
            changed: at(metadata.ctime(), metadata.ctime_nsec()),
            device: metadata.dev(),
            record: metadata.ino(),
            mode: metadata.mode(),
        }
    }
    #[cfg(not(unix))]
    {
        let at = |time: std::io::Result<std::time::SystemTime>| {
            time.ok()
                .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
                .map_or(0, |since| {
                    i128::try_from(since.as_nanos()).unwrap_or(i128::MAX)
                })
        };
        Stamp {
            size: metadata.len(),
            modified: at(metadata.modified()),
            changed: at(metadata.created()),
            device: 0,
            record: 0,
            mode: 0,
        }
    }
}
