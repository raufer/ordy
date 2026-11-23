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
//!
//! A tree is one reading of the disk's names: which names a folder lists
//! is remembered from the first look at it, and every path that the tree
//! lists or reads is found through those names, the untracked ones too,
//! so that a path which the tree lists is one that it reads, and a folder
//! that cannot be listed is a refusal. What stands at a name is looked at
//! in each request, and so is each folder above it: a folder that became
//! a link since the last request is passed no longer.

use std::borrow::Cow;
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::Metadata;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use gix::index::entry::Mode;
use ports::{TreeError, TreePath};

use super::failure;
use super::fold::{Fold, OWN};

/// Says what stands at a path on disk: the thing itself, and not what a
/// link there points at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum What {
    /// A file.
    File,
    /// A symbolic link.
    Link,
    /// A folder that is the top of a nested repository.
    Nested,
    /// A folder of the working tree itself.
    Folder,
    /// Anything else, such as a socket or a pipe.
    Other,
}

/// Is a path as it was found on disk.
pub(super) struct Found {
    /// The path by the bytes under which the folders list its parts.
    pub(super) path: Vec<u8>,
    /// Where it stands.
    pub(super) place: PathBuf,
    /// What stands there.
    pub(super) what: What,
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

/// Says whether an exclude rule ignores a path, which is given as the
/// repository holds its name, with whether it is a folder.
pub(super) type Ignored<'rules> = dyn FnMut(&[u8], bool) -> Result<bool, TreeError> + 'rules;

/// Is a folder or a name that the walk of the untracked paths is at.
struct Walked {
    /// Its path from the top, by the bytes under which the folders list
    /// its parts, the top's own under no bytes.
    path: Vec<u8>,
    /// What its path folds to.
    key: Vec<u8>,
    /// Where it stands.
    place: PathBuf,
}

/// Returns the path of `name` in the folder whose path is `folder`, the
/// top's own being no bytes.
fn joined(folder: &[u8], name: &[u8]) -> Vec<u8> {
    let mut path = Vec::with_capacity(folder.len() + 1 + name.len());
    if !folder.is_empty() {
        path.extend_from_slice(folder);
        path.push(b'/');
    }
    path.extend_from_slice(name);
    path
}

/// Holds what one folder listed when the tree first looked at it.
struct Listed {
    /// The names that the folder lists.
    names: BTreeSet<Vec<u8>>,
    /// Whether one of them names a repository's own folder.
    own: bool,
}

/// Remembers what the folders of a working tree hold, so that each is
/// asked of the disk once in a tree's life, and finds each path through
/// what they listed.
pub(super) struct Disk {
    /// The folder that the working tree stands in, as an absolute path.
    top: PathBuf,
    /// Which spellings of a name the repository holds to be one.
    fold: Fold,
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
    files: BTreeSet<Vec<u8>>,
    /// What each folder listed, by the folder's path from the top, the
    /// top's own under no bytes.
    listed: BTreeMap<Vec<u8>, Listed>,
    /// The folders that the request in hand has passed.
    passed: BTreeSet<Vec<u8>>,
}

impl Disk {
    /// Returns the memory of no folder under `top`, for a repository that
    /// folds names as `fold` says and whose index is `index`.
    pub(super) fn under(top: PathBuf, fold: Fold, index: &gix::index::State) -> Self {
        let mut tracked = BTreeSet::new();
        let mut pinned = BTreeSet::new();
        let mut files = BTreeSet::new();
        for entry in index.entries() {
            let key = fold.path_key(entry.path(index)).into_owned();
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
            top,
            fold,
            tracked,
            pinned,
            files,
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
                    What::File
                } else if metadata.is_symlink() {
                    What::Link
                } else if !metadata.is_dir() {
                    What::Other
                } else if self.nested(&on_disk, &place)? {
                    What::Nested
                } else {
                    What::Folder
                };
                let path = on_disk;
                return Ok(Some(Found { path, place, what }));
            }
            if !self.passes(&on_disk, &place)? {
                return Ok(None);
            }
        }
        Ok(None)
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

    /// Returns each untracked path of the working tree that no exclude
    /// rule ignores, as it stands on disk: a file, a link or a nested
    /// repository, found folder by folder through the names that each
    /// folder listed when the tree first looked at it.
    ///
    /// As git walks a working tree: a repository's own folder is passed
    /// over; a path that the index holds is the index's to list, a nested
    /// repository's among them, unless it is one of `replaced`, the
    /// index's paths at which a folder stands now; a folder that a rule
    /// ignores is not gone down into, whatever it holds; and a nested
    /// repository is named, and not entered.
    /// `ignored` says whether a rule ignores a path, which is given as
    /// the repository holds its name, and whether it is a folder.
    ///
    /// # Errors
    ///
    /// As [`Disk::stands`], for each folder that the walk goes down into,
    /// and as `ignored` fails.
    pub(super) fn untracked(
        &mut self,
        replaced: &BTreeSet<Vec<u8>>,
        ignored: &mut Ignored<'_>,
    ) -> Result<Vec<Found>, TreeError> {
        let mut found = Vec::new();
        let mut folders = vec![Walked {
            path: Vec::new(),
            key: Vec::new(),
            place: self.top.clone(),
        }];
        while let Some(folder) = folders.pop() {
            let listed = self.listing(&folder.path, &folder.place)?;
            let held: Vec<Vec<u8>> = listed.names.iter().cloned().collect();
            for name in held {
                let Ok(on_disk) = gix::path::from_byte_slice(&name) else {
                    continue;
                };
                if self.fold.own(&name) {
                    continue;
                }
                let below = Walked {
                    path: joined(&folder.path, &name),
                    key: joined(&folder.key, &self.fold.key(&name)),
                    place: folder.place.join(on_disk),
                };
                match self.met(&below, replaced, ignored)? {
                    Some(What::Folder) => folders.push(below),
                    Some(what) => found.push(Found {
                        path: below.path,
                        place: below.place,
                        what,
                    }),
                    None => {}
                }
            }
        }
        Ok(found)
    }

    /// Returns what the walk of the untracked paths met at `at`, where it
    /// is the walk's to hold or to go down into: a file, a link or a
    /// nested repository, or a folder; and nothing where the index holds
    /// the path, a rule ignores it, or neither of those stands there.
    fn met(
        &mut self,
        at: &Walked,
        replaced: &BTreeSet<Vec<u8>>,
        ignored: &mut Ignored<'_>,
    ) -> Result<Option<What>, TreeError> {
        if self.files.contains(&at.key) && !replaced.contains(&at.path) {
            return Ok(None);
        }
        let what = match looked(&at.place, &at.path)? {
            Some(metadata) if metadata.is_file() => What::File,
            Some(metadata) if metadata.is_symlink() => What::Link,
            Some(metadata) if metadata.is_dir() => What::Folder,
            Some(_) | None => return Ok(None),
        };
        let folder = what == What::Folder;
        if ignored(&self.fold.path_held(&at.path), folder)? {
            return Ok(None);
        }
        if folder && self.nested(&at.path, &at.place)? {
            return Ok(Some(What::Nested));
        }
        Ok(Some(what))
    }

    /// Returns what the folder at `place`, whose path is `folder`, listed
    /// when the tree first looked at it, looking now where it has not.
    fn listing(&mut self, folder: &[u8], place: &Path) -> Result<&Listed, TreeError> {
        match self.listed.entry(folder.to_vec()) {
            Entry::Occupied(kept) => Ok(kept.into_mut()),
            Entry::Vacant(room) => Ok(room.insert(listed(folder, place)?)),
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
    /// whatever it holds; and any other folder is one where it holds a
    /// `.git` that is a repository's own folder, or a file that names one.
    fn nested(&mut self, folder: &[u8], place: &Path) -> Result<bool, TreeError> {
        let key = self.fold.path_key(folder);
        if self.pinned.contains(key.as_ref()) {
            return Ok(true);
        }
        if self.tracked.contains(key.as_ref()) {
            return Ok(false);
        }
        let own = self.listing(folder, place)?.own;
        Ok(own && gix::discover::is_git(&place.join(".git")).is_ok())
    }
}

/// Returns what the folder at `place`, whose path is `folder`, lists.
fn listed(folder: &[u8], place: &Path) -> Result<Listed, TreeError> {
    let refused = |error: std::io::Error| failure::folder(folder, &error);
    let mut names = BTreeSet::new();
    for entry in std::fs::read_dir(place).map_err(refused)? {
        let name = entry.map_err(refused)?.file_name();
        if let Ok(name) = gix::path::os_string_into_bstring(name) {
            names.insert(Vec::from(name));
        }
    }
    let own = names.iter().any(|name| name.eq_ignore_ascii_case(OWN));
    Ok(Listed { names, own })
}

/// Returns what the system says of what stands at `place`, whose path is
/// `path`, itself and not what a link there points at, or nothing where
/// nothing stands there.
fn looked(place: &Path, path: &[u8]) -> Result<Option<Metadata>, TreeError> {
    match std::fs::symlink_metadata(place) {
        Ok(metadata) => Ok(Some(metadata)),
        Err(error) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
            Ok(None)
        }
        Err(error) => Err(failure::place(path, &error)),
    }
}
