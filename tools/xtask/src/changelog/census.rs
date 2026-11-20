// SPDX-License-Identifier: MIT OR Apache-2.0
//! Holds the table of surfaces to the tree, so that no file of a surface
//! lies outside it: the census of the files that state a surface.
//!
//! Each path of a row's `files` names a folder and an ending, such as
//! `crates/formats/schemas` and `.json`. The census reads the tree under each
//! such folder, at any depth, and holds that:
//!
//! - every file there with that ending is one that some row names, so that a
//!   file added beside a surface's files is given its row;
//! - every path of `files` names a file of the tree at least, so that a row
//!   never names what has gone;
//! - against the base of a change, a file that a row named there, and that
//!   the tree still holds, is one that some row names still;
//! - a file of a surface is a file and no link, as far as git's index says,
//!   so that a change to what it states is a change to its own path.
//!
//! Each is a `[surfaces]` finding. The tree is read through `System::list`,
//! as `crate::upstream` reads a copy: a path with nothing under it is a
//! file.
//!
//! Not judged: a file of a surface's kind put in a folder that no row names
//! yet, which no listing of the named folders can meet.

use std::collections::BTreeSet;
use std::path::Path;

use crate::changed::git;
use crate::changelog::surfaces::{LINT, Pattern, Surface, Table};
use crate::finding::{Finding, ToolFailure, relative};
use crate::system::System;
use crate::upstream::walk;

/// How many folders deep a surface's folder is read: far deeper than files
/// lie, so that a folder that leads back into itself ends.
const DEPTH: usize = 64;

/// The mode that git's index gives a link.
const LINK: &str = "120000";

/// Returns every file of the tree under the folder of some path of `rows`,
/// at any depth: each from the repository's root, and the whole sorted.
#[must_use]
pub fn files(system: &dyn System, root: &Path, rows: &[&Surface]) -> Vec<String> {
    let folders: BTreeSet<&str> = rows
        .iter()
        .flat_map(|row| row.files.iter().map(Pattern::folder))
        .collect();
    let mut found = BTreeSet::new();
    for folder in folders {
        let mut under = Vec::new();
        walk(system, &root.join(folder), DEPTH, &mut under);
        found.extend(
            under
                .iter()
                .map(|file| relative(&file.to_string_lossy(), root)),
        );
    }
    found.into_iter().collect()
}

/// Returns a finding for each of `files`, the files of the tree under the
/// surfaces' folders, that is of a surface's kind and that no row of `table`
/// names: at the file, with the row to add. `was` holds the rows of the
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
            let beside = table
                .rows
                .iter()
                .find(|row| row.files.iter().any(|pattern| pattern.of_its_kind(path)))?;
            Some(Finding::new(
                LINT,
                path,
                1,
                &format!(
                    "No row of `{}` names this file, which lies with the files of the surface `{}`.",
                    table.path, beside.name
                ),
                &format!(
                    "Add a row for the surface that the file states, with its `name`, its `tier` and `files = [\"{path}\"]`, or add the path to the `files` of the row whose surface it states."
                ),
            ))
        })
        .collect()
}

/// Returns a finding for each path of a row's `files` that names none of
/// `files`, the files of the tree under the surfaces' folders: at the path's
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

/// Returns a finding for each of `files` that a row of `table` names and
/// that git's index holds as a link.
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
    if named.is_empty() {
        return Ok(Vec::new());
    }
    let mut asked = vec!["ls-files", "-z", "-s", "--"];
    asked.extend(&named);
    let index = git(system, root, &asked, "the files of the surfaces")?;
    Ok(index
        .stdout
        .split('\0')
        .filter_map(|entry| entry.split_once('\t'))
        .filter(|(facts, path)| facts.starts_with(LINK) && named.contains(path))
        .filter_map(|(_, path)| {
            let row = table.rows.iter().find(|row| row.stated_by(path))?;
            Some(Finding::new(
                LINT,
                path,
                1,
                &format!(
                    "This file of the surface `{}` is a link to another path.",
                    row.name
                ),
                "Put the file itself at this path; a surface's file is a file and no link, so that a change to what it states is a change to this path.",
            ))
        })
        .collect())
}

#[cfg(test)]
mod tests;
