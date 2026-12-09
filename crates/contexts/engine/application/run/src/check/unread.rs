// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files that a change adds or changes and that the head does not read whole, which refuse a check (4.3 of `docs/spec/check.md`).

use std::collections::{BTreeMap, BTreeSet};

use ports::{Tree, TreePath};

use super::answer::Unjudged;
use crate::build::Said;

/// Returns each file of the codebase that `said` says of, by its path,
/// with the path of the file whose bytes it holds.
fn bytes_of(said: &Said) -> BTreeMap<&str, &TreePath> {
    said.bytes_of
        .iter()
        .map(|(path, of)| (path.as_str(), of))
        .collect()
}

/// Returns the head's files that are not read whole and that the change
/// adds or changes, in the order of their paths: each file not admitted or
/// capped on the head, `tree` and what `said` says of its codebase, that a
/// graph of `bases`, each a base's tree with what is said of its codebase,
/// lacks at its path, or holds other bytes there. A file whose bytes either
/// tree cannot give is taken as changed, so that a check never passes a
/// file that it could not compare.
pub(crate) fn changed<T: Tree, B: Tree>(
    (tree, said): (&T, &Said),
    bases: &[(B, Said)],
) -> Vec<String> {
    let unread: BTreeSet<&str> = said
        .not_admitted
        .iter()
        .chain(&said.capped)
        .map(String::as_str)
        .collect();
    if unread.is_empty() {
        return Vec::new();
    }
    let head = bytes_of(said);
    let bases: Vec<(&B, BTreeMap<&str, &TreePath>)> = bases
        .iter()
        .map(|(tree, said)| (tree, bytes_of(said)))
        .collect();
    unread
        .into_iter()
        .filter(|path| {
            let ours = head.get(path).and_then(|of| tree.bytes(of).ok());
            bases.iter().any(|(base, theirs)| {
                let theirs = theirs.get(path).and_then(|of| base.bytes(of).ok());
                ours.is_none() || theirs.is_none() || ours != theirs
            })
        })
        .map(str::to_owned)
        .collect()
}

/// Returns the refusal `unread_change` of the folder `folder`, where
/// `changed` names a file.
///
/// # Errors
///
/// [`Unjudged::UnreadChange`], with the files.
pub(crate) fn refused(folder: &str, changed: Vec<String>) -> Result<(), Unjudged> {
    if changed.is_empty() {
        return Ok(());
    }
    Err(Unjudged::UnreadChange {
        folder: folder.to_owned(),
        files: changed,
    })
}
