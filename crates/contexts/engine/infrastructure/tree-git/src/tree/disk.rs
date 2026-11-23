// SPDX-License-Identifier: MIT OR Apache-2.0
//! Finds a path of a working tree on disk: by its exact names, through no
//! link, and into no nested repository.
//!
//! A part of a path is handed to the system only after the folder above it
//! listed a name of exactly those bytes. So a spelling that the system
//! would fold, by case or by Unicode normalisation, names nothing; and so
//! does a part that the system would read otherwise than as one name, a
//! climb, a drive, another root, a name with a dot or a space dropped from
//! its end, or a stream of a file, since no folder lists such a name.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::Metadata;
use std::path::{Path, PathBuf};

use ports::TreePath;

/// Remembers what the folders of a working tree hold, so that each is
/// asked of the disk once in a tree's life: a caller that lists a tree and
/// then reads its files one by one lists no folder twice.
pub(super) struct Disk {
    /// The folder that the working tree stands in.
    top: PathBuf,
    /// The names that each folder lists, by the folder's path from the
    /// top, the top's own under no bytes.
    listed: BTreeMap<Vec<u8>, BTreeSet<Vec<u8>>>,
    /// Whether each folder, by its path, is one that a path may pass: a
    /// plain folder that is no nested repository's.
    passed: BTreeMap<Vec<u8>, bool>,
}

impl Disk {
    /// Returns the memory of no folder under `top`.
    pub(super) const fn under(top: PathBuf) -> Self {
        Self {
            top,
            listed: BTreeMap::new(),
            passed: BTreeMap::new(),
        }
    }

    /// Returns where `path` stands on disk and what stands there, itself
    /// and not what a link there points at.
    ///
    /// It returns nothing where no folder lists a part of the path by its
    /// exact bytes, or where a folder above the path is no plain folder: a
    /// link, a file, or a nested repository, beneath which the tree holds
    /// nothing.
    pub(super) fn stands(&mut self, path: &TreePath) -> Option<(PathBuf, Metadata)> {
        let mut place = self.top.clone();
        let mut folder: Vec<u8> = Vec::new();
        let mut parts = path.as_bytes().split(|byte| *byte == b'/').peekable();
        while let Some(part) = parts.next() {
            if !self.lists(&folder, &place, part) {
                return None;
            }
            place.push(gix::path::from_byte_slice(part).ok()?);
            if parts.peek().is_none() {
                let metadata = std::fs::symlink_metadata(&place).ok()?;
                return Some((place, metadata));
            }
            if !folder.is_empty() {
                folder.push(b'/');
            }
            folder.extend_from_slice(part);
            if !self.passes(&folder, &place) {
                return None;
            }
        }
        None
    }

    /// Returns whether the folder at `place`, whose path is `folder`,
    /// lists a name of exactly the bytes `name`.
    fn lists(&mut self, folder: &[u8], place: &Path, name: &[u8]) -> bool {
        if !self.listed.contains_key(folder) {
            let names = std::fs::read_dir(place)
                .into_iter()
                .flatten()
                .filter_map(Result::ok)
                .filter_map(|entry| gix::path::os_string_into_bstring(entry.file_name()).ok())
                .map(Vec::from)
                .collect();
            self.listed.insert(folder.to_vec(), names);
        }
        self.listed
            .get(folder)
            .is_some_and(|names| names.contains(name))
    }

    /// Returns whether a path may pass the folder at `place`, whose path
    /// is `folder`: whether it is a folder itself, and no link to one, and
    /// holds no `.git`, as a nested repository does.
    fn passes(&mut self, folder: &[u8], place: &Path) -> bool {
        if let Some(passed) = self.passed.get(folder) {
            return *passed;
        }
        let plain = std::fs::symlink_metadata(place).is_ok_and(|metadata| metadata.is_dir());
        let passed = plain && !nested(place);
        self.passed.insert(folder.to_vec(), passed);
        passed
    }
}

/// Returns whether the folder at `place` holds a `.git`, as the top of a
/// nested repository does.
pub(super) fn nested(place: &Path) -> bool {
    std::fs::symlink_metadata(place.join(".git")).is_ok()
}
