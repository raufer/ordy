// SPDX-License-Identifier: MIT OR Apache-2.0
//! The document that a rule sends with each unit: the file that its
//! `context` names, read from the tree, and never through a link. A rule
//! is not put to its own document, of which perch reads nothing under it.

use std::path::Path;

use crate::semantic::rules::Rule;
use crate::system::System;

/// Names why a rule has no document to send with a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Lacking {
    /// The rule names a path from the root, and no file is there.
    Named(String),
    /// The rule names a file, and no folder above the unit holds one of
    /// that name: perch does not put the rule to such a file.
    Nearest,
    /// The document at this path is a link, or lies under one: a link is
    /// never read through.
    Link(String),
    /// The file is the rule's own document: perch reads nothing of a
    /// rule's document under that rule.
    Itself,
}

/// Returns the document that `rule` sends with the file at `path`: the file
/// that its `context` names from the root, or the nearest file of that name
/// in the folder of `path` or above it. `Ok(None)` when the rule states no
/// document.
///
/// # Errors
///
/// Returns [`Lacking`] when the rule states a document and none is there,
/// the one that is there is a link, or it is the file at `path` itself.
pub fn document(
    system: &dyn System,
    root: &Path,
    rule: &Rule,
    path: &str,
) -> Result<Option<(String, String)>, Lacking> {
    let Some(named) = &rule.context else {
        return Ok(None);
    };
    // Each part of the path is asked: a file under a linked folder is read
    // through the link as surely as a link itself.
    let linked = |at: &str| {
        let mut held = root.to_path_buf();
        at.split('/').any(|part| {
            held.push(part);
            system.is_link(&held)
        })
    };
    if named.contains('/') {
        if linked(named) {
            return Err(Lacking::Link(named.clone()));
        }
        return match system.read(&root.join(named)) {
            Ok(_) if named == path => Err(Lacking::Itself),
            Ok(text) => Ok(Some((named.clone(), text))),
            Err(_) => Err(Lacking::Named(named.clone())),
        };
    }
    let mut folder = Path::new(path).parent();
    while let Some(inside) = folder {
        let at = inside.join(named).to_string_lossy().replace('\\', "/");
        if linked(&at) {
            return Err(Lacking::Link(at));
        }
        if let Ok(text) = system.read(&root.join(&at)) {
            return if at == path {
                Err(Lacking::Itself)
            } else {
                Ok(Some((at, text)))
            };
        }
        folder = inside.parent();
    }
    Err(Lacking::Nearest)
}
