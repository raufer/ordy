// SPDX-License-Identifier: MIT OR Apache-2.0
//! A fixed revision's tree, listed from its tree objects: every entry at
//! every depth, and each file's object.
//!
//! A tree at a fixed revision holds exactly the entries of its tree
//! objects: a file for each entry of a file's mode, executable or not,
//! whose bytes and token are its object's; a link for each entry of a
//! link's mode, whose target is its object's bytes; and a nested tree for
//! each entry of a submodule's. No index, disk, stamp, ignore rule or
//! setting takes part, so the same tree id lists the same entries
//! wherever it is read, and no filter is applied: a file reads with the
//! bytes that git stores, which a checkout's filters may rewrite.
//!
//! A name is taken as its bytes, so two names that differ only by case
//! or by Unicode normalisation are two entries, and so is a name that is
//! no UTF-8. A name that would leave the tree, empty, `.`, `..`, or
//! holding a `/` or a NUL, is refused as outside the tree, and a part
//! named `.git` in any case, which git refuses to check out, is refused
//! by name: neither is ever a path.

use std::collections::BTreeMap;

use gix::objs::tree::EntryKind;
use ports::{Entry, Stands, TreeError, TreePath};
use written::Written;

use super::objects::Objects;
use crate::tree::TARGET;

/// Holds a fixed revision's tree as listed: every entry in the order of
/// its path, and the object of each file.
pub(super) struct Listed {
    /// Every entry, in the order of the paths, byte by byte.
    pub(super) entries: Vec<Entry>,
    /// The object of each file, by its path.
    pub(super) files: BTreeMap<TreePath, gix::ObjectId>,
}

/// Returns the refusal of the listing of `revision`, where the object at
/// `path`, the top for an empty path, cannot be read as `why` says.
fn unreadable(revision: &str, path: &[u8], why: &dyn std::fmt::Display) -> TreeError {
    let what = if path.is_empty() {
        format!("The top tree of revision `{revision}`")
    } else {
        format!(
            "The tree object at `{}` of revision `{revision}`",
            Written(path)
        )
    };
    TreeError::Unreadable {
        what,
        why: why.to_string(),
    }
}

/// Returns the bytes of the object `id`, that of `path` of `revision`,
/// which must be of `kind`.
///
/// # Errors
///
/// [`TreeError::MissingObjects`], where the repository does not hold it;
/// [`TreeError::Unreadable`], where it cannot be read, in the system's
/// words or in this crate's, or is of another kind.
pub(super) fn object(
    objects: &Objects,
    id: &gix::oid,
    wanted: gix::objs::Kind,
    (revision, path): (&str, &[u8]),
) -> Result<Vec<u8>, TreeError> {
    match objects.read(id) {
        Ok(Some((kind, bytes))) if kind == wanted => Ok(bytes),
        Ok(Some((kind, _))) => Err(unreadable(
            revision,
            path,
            &format!("it is a {kind} where a {wanted} was named"),
        )),
        Ok(None) => Err(TreeError::MissingObjects {
            revision: revision.to_owned(),
            path: TreePath::new(path).ok(),
        }),
        Err(error) => Err(unreadable(
            revision,
            path,
            &crate::tree::in_no_words_of_a_file(&error, "the git library does not give it"),
        )),
    }
}

/// Returns `folder` and `name` joined by `/`, or `name` alone under the
/// top.
fn joined(folder: &[u8], name: &[u8]) -> Vec<u8> {
    if folder.is_empty() {
        return name.to_vec();
    }
    let mut path = Vec::with_capacity(folder.len() + 1 + name.len());
    path.extend_from_slice(folder);
    path.push(b'/');
    path.extend_from_slice(name);
    path
}

/// Returns the tree of `revision` whose top is the tree object `top`,
/// listed from `objects`, whose ids are of the hash `hash`.
///
/// # Errors
///
/// [`TreeError::MissingObjects`], where a tree object, or a link's, is
/// not held; [`TreeError::Outside`], for a name that would leave the
/// tree; [`TreeError::Unreadable`], for a part named `.git` in any case,
/// a link whose target holds more than [`TARGET`] bytes, and an object
/// that cannot be read.
pub(super) fn listed(
    objects: &Objects,
    hash: gix::hash::Kind,
    revision: &str,
    top: gix::ObjectId,
) -> Result<Listed, TreeError> {
    let mut held: Vec<(TreePath, Stands)> = Vec::new();
    let mut files = BTreeMap::new();
    let mut folders = vec![(Vec::new(), top)];
    while let Some((folder, id)) = folders.pop() {
        let bytes = object(objects, &id, gix::objs::Kind::Tree, (revision, &folder))?;
        for entry in gix::objs::TreeRefIter::from_bytes(&bytes, hash) {
            let entry = entry.map_err(|_| unreadable(revision, &folder, &"it is no tree"))?;
            let name: &[u8] = entry.filename;
            let path = joined(&folder, name);
            if name.contains(&b'/') {
                return Err(TreeError::Outside { path });
            }
            if name.eq_ignore_ascii_case(b".git") {
                return Err(unreadable(
                    revision,
                    &folder,
                    &format!(
                        "it names `{}`, a repository's own folder, which git does not check out",
                        Written(&path)
                    ),
                ));
            }
            let at = TreePath::new(path.clone())?;
            let id = entry.oid.to_owned();
            match entry.mode.kind() {
                EntryKind::Tree => folders.push((path, id)),
                EntryKind::Blob | EntryKind::BlobExecutable => {
                    files.insert(at.clone(), id);
                    held.push((at, Stands::File));
                }
                EntryKind::Link => {
                    let target = object(objects, &id, gix::objs::Kind::Blob, (revision, &path))?;
                    if target.len() > TARGET {
                        return Err(unreadable(
                            revision,
                            &folder,
                            &format!(
                                "the link `{}` holds a target of more than {TARGET} bytes",
                                Written(&path)
                            ),
                        ));
                    }
                    held.push((at, Stands::Link(target)));
                }
                EntryKind::Commit => held.push((at, Stands::Nested)),
            }
        }
    }
    held.sort_by(|one, other| one.0.cmp(&other.0));
    let entries = held
        .into_iter()
        .map(|(path, stands)| Entry { path, stands })
        .collect();
    Ok(Listed { entries, files })
}
