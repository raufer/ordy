// SPDX-License-Identifier: MIT OR Apache-2.0
//! A folder's read: its names, each with what stands there as the read
//! says it, its own stamp, taken before the read, whether it is the top
//! of a nested repository, and which of its names git opens as its rules.

use std::collections::BTreeMap;
use std::path::Path;

use ports::TreeError;

use super::{Listed, RULES, What, looked, stamped};
use crate::tree::failure;
use crate::tree::fold::OWN;
use crate::tree::nested::holds_a_repository;

/// Returns what the folder at `place`, whose path is `folder`, lists, in
/// the working tree whose top is `top` and whose repository's own folder
/// is `own`.
pub(super) fn listed(
    top: &Path,
    own: Option<&Path>,
    folder: &[u8],
    place: &Path,
) -> Result<Listed, TreeError> {
    let refused = |error: std::io::Error| failure::folder(folder, &error);
    // The folder's own stamp is taken before it is read, so the stamp kept
    // is the one from before the read. A name that reaches the folder
    // during the read moves its stamp, and the next run reads the folder
    // again because the stamp it finds differs from the one kept, save
    // within one tick of the file system's clock, where `Stamp::settled`
    // guards. A stamp taken after the read would
    // already hold that name where the read may have missed it, and only
    // its time, later than the run's start that a host takes before any
    // listing, would keep the next run from trusting it: no guard where
    // the file system's clock runs behind the machine's.
    let stamp = looked(place, folder)?.map(|metadata| stamped(&metadata));
    let mut names = BTreeMap::new();
    for entry in std::fs::read_dir(place).map_err(refused)? {
        let entry = entry.map_err(refused)?;
        let what = entry.file_type().map_or(What::Other, |kind| {
            if kind.is_file() {
                What::File
            } else if kind.is_symlink() {
                What::Link
            } else if kind.is_dir() {
                What::Folder
            } else {
                What::Other
            }
        });
        if let Ok(name) = gix::path::os_string_into_bstring(entry.file_name()) {
            names.insert(Vec::from(name), what);
        }
    }
    let has_a_git = names.keys().any(|name| name.eq_ignore_ascii_case(OWN));
    let repository = has_a_git && holds_a_repository(top, own, place);
    let rules = rules_among(&names, folder, place)?;
    Ok(Listed {
        names,
        repository,
        rules,
        stamp,
        recalled: false,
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
    names: &BTreeMap<Vec<u8>, What>,
    folder: &[u8],
    place: &Path,
) -> Result<Option<Vec<u8>>, TreeError> {
    if names.contains_key(RULES) {
        return Ok(Some(RULES.to_vec()));
    }
    let Some(other) = names.keys().find(|name| name.eq_ignore_ascii_case(RULES)) else {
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
