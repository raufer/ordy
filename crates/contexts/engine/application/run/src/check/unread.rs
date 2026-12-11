// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files that a change adds, changes or names otherwise and that the head does not read whole, which refuse a check (4.3 of `docs/spec/check.md`).

use std::collections::{BTreeMap, BTreeSet};

use ports::{Tree, TreePath};

use super::answer::Unjudged;
use crate::build::Said;
use crate::resolve::edited;

/// Returns the head's files that are not read whole and that the change
/// touches, in the order of their paths: each file not admitted or capped on
/// the head, `tree` and what `said` says of its codebase, to which `named`
/// gives a module name on the head, so that a held rule could judge it, and
/// that a graph of `bases`, each a base's tree with what is said of its
/// codebase, lacks at its path, holds other bytes there once each CRLF of
/// either side is read as LF, as Python reads it, or gives another module
/// name or none, as `named_at` gives it for the base at its place among
/// `bases`. A file whose bytes either tree cannot give is taken as changed,
/// so that a check never passes a file that it could not compare.
pub(crate) fn changed<'head, 'base, T: Tree, B: Tree>(
    (tree, said): (&T, &Said),
    bases: &[(B, Said)],
    named: impl Fn(&str) -> Option<&'head str>,
    named_at: impl Fn(usize, &str) -> Option<&'base str>,
) -> Vec<String> {
    let unread: BTreeSet<&str> = said
        .not_admitted
        .iter()
        .chain(&said.capped)
        .map(String::as_str)
        .filter(|path| named(path).is_some())
        .collect();
    if unread.is_empty() {
        return Vec::new();
    }
    let head = said.files();
    let bases: Vec<(&B, BTreeMap<&str, &TreePath>)> = bases
        .iter()
        .map(|(tree, said)| (tree, said.files()))
        .collect();
    unread
        .into_iter()
        .filter(|path| {
            let ours = head.get(path);
            bases.iter().enumerate().any(|(at, (base, theirs))| {
                let edited = match (ours, theirs.get(path)) {
                    (Some(ours), Some(theirs)) => edited((tree, ours), (*base, theirs)),
                    (None, _) | (_, None) => true,
                };
                edited || named_at(at, path) != named(path)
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
