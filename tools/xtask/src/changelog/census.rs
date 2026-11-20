// SPDX-License-Identifier: MIT OR Apache-2.0
//! Holds the table of surfaces to the tree, so that no file of a surface
//! lies outside it: the census of the files that state a surface.
//!
//! Each path of a row's `files` names a folder and an ending, such as
//! `crates/formats/schemas` and `.json`. The census reads what lies directly
//! in each such folder, and holds that:
//!
//! - every file there with the ending of a stable surface's file is one
//!   that some row names, so that a file added beside a surface's files is
//!   given a row, or joins the row of the surface that it states;
//! - every path of `files` names a file of the tree at least, so that a row
//!   never names what has gone;
//! - against the base of a change, a file that a row named there, and that
//!   the tree still holds, is one that some row names still;
//! - no part of the path of a surface's file is a link, as far as git's
//!   index says: neither the file nor a folder above it, so that a change to
//!   what the file states is a change to its own path.
//!
//! Each is a `[surfaces]` finding. The tree is read through `System::list`,
//! where a path with nothing under it is a file.
//!
//! Not judged: a folder that held no surface's file, be it under a
//! surface's folder or beside it. A file of a surface's kind put there is a
//! review's to see, with the row that it should bring; and a file of the
//! same ending elsewhere in a crate, such as a test's input, is no surface's
//! business. Nor the files beside a surface in preview, which may change or
//! go in any release: its own files are held, and its folder is not.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::changed::git;
use crate::changelog::surfaces::{LINT, Pattern, Surface, Table, Tier};
use crate::finding::{Finding, ToolFailure, relative};
use crate::system::System;

/// The mode that git's index gives a link.
const LINK: &str = "120000";

/// Returns every file of the tree that lies directly in the folder of some
/// path of `rows`: each from the repository's root, and the whole sorted. A
/// path with something under it is a folder, and is left out.
#[must_use]
pub fn files(system: &dyn System, root: &Path, rows: &[&Surface]) -> Vec<String> {
    let folders: BTreeSet<&str> = rows
        .iter()
        .flat_map(|row| row.files.iter().map(Pattern::folder))
        .collect();
    let mut found = BTreeSet::new();
    for folder in folders {
        found.extend(
            system
                .list(&root.join(folder))
                .iter()
                .filter(|entry| system.list(entry).is_empty())
                .map(|entry| relative(&entry.to_string_lossy(), root)),
        );
    }
    found.into_iter().collect()
}

/// Returns a finding for each of `files`, the files of the tree in the
/// surfaces' folders, that is of a stable surface's kind and that no row of
/// `table` names: at the file, with the row to add. `was` holds the rows of the
/// base's table where the change touches the table: a file that one of them
/// named, and that no row names, is said to have lost its row.
#[must_use]
pub fn unnamed(table: &Table, was: &[Surface], files: &[String]) -> Vec<Finding> {
    files
        .iter()
        .filter(|path| !table.states(path))
        .filter_map(|path| {
            if let Some(before) = was.iter().find(|row| row.stated_by(path)) {
                return Some(Finding::new(
                    LINT,
                    path,
                    1,
                    &format!(
                        "The surface `{}` named this file at the base of the change, and no row of `{}` names it now.",
                        before.name, table.path
                    ),
                    &format!(
                        "Name the file in the `files` of a row of `{}`, or remove it in the change that removes its surface.",
                        table.path
                    ),
                ));
            }
            let beside = table.rows.iter().find(|row| {
                row.tier == Tier::Stable
                    && row.files.iter().any(|pattern| pattern.of_its_kind(path))
            })?;
            Some(Finding::new(
                LINT,
                path,
                1,
                &format!(
                    "No row of `{}` names this file, which lies with the files of the surface `{}`.",
                    table.path, beside.name
                ),
                &format!(
                    "Give the file a row of its own, with its `name`, its `tier` and `files = [\"{path}\"]`, which owes a file of the kind `added` under `changes/`; or, where it states the surface `{}`, add the path to the `files` of that row, which then owes a file that names the surface.",
                    beside.name
                ),
            ))
        })
        .collect()
}

/// Returns a finding for each path of a row's `files` that names none of
/// `files`, the files of the tree in the surfaces' folders: at the path's
/// line in the table.
#[must_use]
pub fn naming_nothing(table: &Table, files: &[String]) -> Vec<Finding> {
    table
        .rows
        .iter()
        .flat_map(|row| row.files.iter().map(move |pattern| (row, pattern)))
        .filter(|(_, pattern)| !files.iter().any(|path| pattern.names(path)))
        .map(|(row, pattern)| {
            Finding::new(
                LINT,
                &table.path,
                pattern.line,
                &format!(
                    "The surface `{}` names `{}`, and the tree holds no such file.",
                    row.name, pattern.path
                ),
                "Correct the path, or remove it from `files`; a row names only files that the tree holds.",
            )
        })
        .collect()
}

/// Returns a finding for each part of the path of a surface's file that
/// git's index holds as a link: each of `files` that a row of `table` names,
/// and each folder above the files of a row.
///
/// # Errors
///
/// Returns a failure of `git` when it cannot run or fails.
pub fn links(
    system: &dyn System,
    root: &Path,
    table: &Table,
    files: &[String],
) -> Result<Vec<Finding>, ToolFailure> {
    let named: Vec<&str> = files
        .iter()
        .map(String::as_str)
        .filter(|path| table.states(path))
        .collect();
    let folders = above(table);
    if named.is_empty() && folders.is_empty() {
        return Ok(Vec::new());
    }
    // A file is asked for by its name alone. A folder is asked for with a
    // `*` after its name, read as a glob: git then answers with what the
    // index holds at that very path, a link among them, and never with every
    // file under a folder.
    let asked: Vec<String> = named
        .iter()
        .map(|path| format!(":(literal){path}"))
        .chain(folders.keys().map(|folder| format!(":(glob){folder}*")))
        .collect();
    let mut args = vec!["ls-files", "-z", "-s", "--"];
    args.extend(asked.iter().map(String::as_str));
    let index = git(system, root, &args, "the files of the surfaces")?;
    Ok(index
        .stdout
        .split('\0')
        .filter_map(|entry| entry.split_once('\t'))
        .filter(|(facts, _)| facts.starts_with(LINK))
        .filter_map(|(_, path)| {
            if named.contains(&path) {
                let row = table.rows.iter().find(|row| row.stated_by(path))?;
                return Some(Finding::new(
                    LINT,
                    path,
                    1,
                    &format!(
                        "This file of the surface `{}` is a link to another path.",
                        row.name
                    ),
                    "Put the file itself at this path; no part of the path of a surface's file is a link, so that a change to what the file states is a change to this path.",
                ));
            }
            let name = folders.get(path)?;
            Some(Finding::new(
                LINT,
                path,
                1,
                &format!(
                    "This folder, which lies on the path of the files of the surface `{name}`, is a link to another path."
                ),
                "Put the folder itself at this path; no part of the path of a surface's file is a link, so that a change to what the file states is a change to its own path.",
            ))
        })
        .collect())
}

/// Returns each folder above the files of a row of `table`, with the name of
/// the first surface whose files lie under it: the folder of each path of
/// `files`, and each folder above that one.
fn above(table: &Table) -> BTreeMap<&str, &str> {
    let mut folders = BTreeMap::new();
    for row in &table.rows {
        for pattern in &row.files {
            let mut folder = pattern.folder();
            while !folder.is_empty() {
                folders.entry(folder).or_insert(row.name.as_str());
                folder = folder.rsplit_once('/').map_or("", |(above, _)| above);
            }
        }
    }
    folders
}

#[cfg(test)]
mod tests;
