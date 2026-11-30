// SPDX-License-Identifier: MIT OR Apache-2.0
//! The folder that a key names, read from the project's folder (1.24 of `docs/spec/graph.md`), the folders that a file states, each once and in their order, and the reading of a backend whose one key names one folder (1.28).

use graph::TOP;
use ports::{Reading, StatedRoot};

use super::keys::{Table, Why, at, misread, quoted};
use crate::value::Value;

/// Returns the folder that `path` names from the project's `folder`, a path from the tree's top (1.24).
///
/// # Errors
///
/// Where `path` begins with `/` or climbs above the top (1.30).
pub(super) fn placed(folder: &str, path: &str) -> Result<String, Why> {
    if path.starts_with('/') {
        return Err(format!(
            "the folder `{}` is named from the system's root",
            quoted(path)
        ));
    }
    let mut parts: Vec<&str> = if folder == TOP {
        Vec::new()
    } else {
        folder.split('/').collect()
    };
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                if parts.pop().is_none() {
                    return Err(format!(
                        "the folder `{}` is above the tree's top",
                        quoted(path)
                    ));
                }
            }
            name => parts.push(name),
        }
    }
    Ok(if parts.is_empty() {
        TOP.to_owned()
    } else {
        parts.join("/")
    })
}

/// Returns the path of `name` in `folder`, as `graph` joins a root's path to a module's, in a function of its own that it does not publish: this crate keeps its own, so that the domain publishes no helper of paths for one adapter.
pub(super) fn joined(folder: &str, name: &str) -> String {
    if folder == TOP {
        name.to_owned()
    } else {
        format!("{folder}/{name}")
    }
}

/// Returns the folders that `paths` name from the project's `folder` (1.24).
///
/// # Errors
///
/// Where one names a folder from the system's root or above the tree's top (1.30).
pub(super) fn all_placed(folder: &str, paths: &[&str]) -> Result<Vec<String>, Why> {
    paths.iter().map(|path| placed(folder, path)).collect()
}

/// Returns the reading of `stated`: each root with its path judged, once at its first place.
pub(super) fn judging(stated: Vec<StatedRoot>) -> Reading {
    let mut kept: Vec<StatedRoot> = Vec::new();
    for one in stated {
        if !kept.contains(&one) {
            kept.push(one);
        }
    }
    Reading::Roots(kept)
}

/// Returns the reading of `folders`, each a root whose path judged is itself, once at its first place.
pub(super) fn stating(folders: Vec<String>) -> Reading {
    let itself = |root: String| StatedRoot::itself(&root);
    judging(folders.into_iter().map(itself).collect())
}

/// Returns `folders` in the order of their paths as the system would write them from one folder above the tree: the top first, and a folder before what it holds (1.26, 1.28).
pub(super) fn by_path(mut folders: Vec<String>) -> Vec<String> {
    folders.sort_by(|one, other| {
        let key = |path: &str| {
            if path == TOP {
                String::new()
            } else {
                format!("/{path}")
            }
        };
        key(one).cmp(&key(other))
    });
    folders
}

/// Returns what the one folder at `keys` states, read from the project's `folder` (1.28).
///
/// # Errors
///
/// Where a value on the way is no table, the value is no text, or the folder is written from the system's root or is above the tree's top (1.30).
pub(super) fn one(folder: &str, file: &Table, keys: &[&str]) -> Result<Reading, Why> {
    match at(file, keys)? {
        None => Ok(Reading::Nothing),
        Some(Value::Text(path)) => Ok(stating(vec![placed(folder, path)?])),
        Some(Value::List(_) | Value::Table(_) | Value::Other) => Err(misread(keys)),
    }
}
