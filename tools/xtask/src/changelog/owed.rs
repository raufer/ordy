// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a change owes the changelog (`CHANGE-002`).
//!
//! Against its base, a change owes a file of `changes/`:
//!
//! - for each surface whose row stands and one of whose files it alters or
//!   removes, a file that the base's row named among them: a file that
//!   names the surface;
//! - for each row that stands and whose `files` it alters: a file that names
//!   the surface;
//! - for each row that it adds to the table of surfaces: a file of the kind
//!   `added` that names the surface;
//! - for each row that it removes: a file of the kind `removed` that names
//!   the surface.
//!
//! A file that the change adds under a path of a row that stands owes
//! nothing, since nothing that was stated changed. And a change removes no
//! file of `changes/`: a file leaves that folder in the release that gathers
//! it. A release is a change too, the one that brings the version's entry:
//! a file that an entry of the changed set holds, by its name and with what
//! the file said at the base, is gathered, and its removal is the release's
//! ([`released`]).
//!
//! One case is apart: a surface that is removed before any release held it.
//! Its file of the kind `added` still waits, so nothing was released under
//! its name. The change that removes the row then owes no file of the kind
//! `removed`, and it removes the waiting file, where that names no surface
//! but those whose rows the change removes. A waiting file that also names a
//! surface that stays is rewritten, and not removed. A change that removes
//! the row and leaves the file as it was is told to do one or the other.
//!
//! A file of `changes/` answers when the change brings it: it is in the
//! changed set, and it says what no file said before, neither the base's
//! file of the same name, nor a file that the change removes, nor one that
//! waits untouched. What a file says is compared as a reader reads it
//! ([`Said::as_read`]). So a blank line more, another mode, another name, a
//! space or a capital more in its `text`, or a copy of a waiting file,
//! answers nothing.
//!
//! The lint judges by the files that the table names, and no trailer lifts
//! it: a change that touches none of them, and not the table, owes nothing,
//! whatever else it touches.

use crate::changed::Changed;
use crate::changelog::base::Base;
use crate::changelog::form::{self, FOLDER, REMOVED, Said};
use crate::changelog::surfaces::{PAGE, Surface, Table};
use crate::finding::Finding;

/// The id of a change that does not bring what it owes the changelog.
pub const LINT: &str = "CHANGE-002";

/// The kind of a change that brings a surface to the table.
const ADDED: &str = "added";

/// Holds what a change does to the files of `changes/`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Files<'a> {
    /// Each file that the change brings, by its path, with what it says.
    pub brought: Vec<(&'a str, &'a Said)>,
    /// The path of each file that the change removes and may not.
    pub removed: Vec<&'a str>,
    /// The surfaces, of those whose rows the change removes, under whose
    /// name nothing was released: a file of the kind `added` that named the
    /// surface waited at the base, and the change removes it or rewrites it
    /// to name the surface no more.
    pub unreleased: Vec<&'a str>,
    /// Each surface, of those whose rows the change removes, that a file of
    /// the kind `added` in the folder still names, with that file's path.
    pub waiting: Vec<(&'a str, &'a str)>,
}

/// Returns what the change does to the files of `changes/`. `paths` is the
/// changed set, `tree` each file that the folder holds with what it says,
/// `was` what the base holds, and `left` the surfaces whose rows the change
/// removes.
#[must_use]
pub fn files<'a>(
    paths: &'a [Changed],
    tree: &'a [(String, Said)],
    was: &Base,
    left: &'a [String],
) -> Files<'a> {
    let now = |path: &str| {
        tree.iter()
            .find(|(file, _)| file == path)
            .map(|(_, said)| said)
    };
    let adds = |said: &Said| said.kind.as_deref() == Some(ADDED);
    let names = |said: &Said, name: &str| said.surfaces.iter().any(|surface| surface == name);
    let deleted: Vec<&str> = paths
        .iter()
        .filter(|changed| changed.deleted)
        .map(|changed| changed.path.as_str())
        .filter(|path| form::file_name(path).is_some() && now(path).is_none())
        .collect();
    let touched = |path: &str| paths.iter().any(|changed| changed.path == path);
    let said_before: Vec<Said> = was
        .said
        .values()
        .chain(
            tree.iter()
                .filter(|(path, _)| !touched(path))
                .map(|(_, said)| said),
        )
        .map(Said::as_read)
        .collect();
    let brought = tree
        .iter()
        .filter(|(_, said)| !said_before.contains(&said.as_read()))
        .map(|(path, said)| (path.as_str(), said))
        .collect();
    let unreleased = left
        .iter()
        .map(String::as_str)
        .filter(|&name| {
            was.said.iter().any(|(path, said)| {
                adds(said) && names(said, name) && now(path).is_none_or(|kept| !names(kept, name))
            })
        })
        .collect();
    let removed = deleted
        .into_iter()
        .filter(|path| {
            !was.said.get(*path).is_some_and(|said| {
                adds(said)
                    && !said.surfaces.is_empty()
                    && said.surfaces.iter().all(|surface| left.contains(surface))
            })
        })
        .collect();
    let waiting = left
        .iter()
        .filter_map(|name| {
            let (path, _) = tree
                .iter()
                .find(|(_, said)| adds(said) && names(said, name.as_str()))?;
            Some((name.as_str(), path.as_str()))
        })
        .collect();
    Files {
        brought,
        removed,
        unreleased,
        waiting,
    }
}

/// Returns `files` without the removal of each file that a release
/// gathered: one of `gathered`, the changes that the entries of the changed
/// set hold, each by the path of its file, with what the base's file said,
/// as `was` holds it.
#[must_use]
pub fn released<'a>(mut files: Files<'a>, was: &Base, gathered: &[(String, Said)]) -> Files<'a> {
    files.removed.retain(|path| {
        !was.said.get(*path).is_some_and(|said| {
            gathered
                .iter()
                .any(|(file, kept)| file == path && kept == said)
        })
    });
    files
}

/// Returns each finding of the change against `base`: a surface whose file
/// it alters or removes, a row that it adds and a row that it removes, each
/// with no file brought that answers for it, and each file of `changes/`
/// that it removes and may not. `paths` is the changed set, `table` the
/// tree's table, `was` what the base holds, and `files` what the change
/// does to the files of `changes/`.
#[must_use]
pub fn findings(
    base: &str,
    paths: &[Changed],
    table: &Table,
    was: &Base,
    files: &Files<'_>,
) -> Vec<Finding> {
    let mut found = of_the_rows(base, paths, table, was, files);
    found.extend(of_the_rows_removed(base, table, was, files));
    found.extend(files.removed.iter().map(|path| {
        Finding::new(
            LINT,
            path,
            1,
            &format!(
                "The change against `{base}` removes this file, which waits for the release that gathers it."
            ),
            "Restore the file; where it says too little or too much, alter its `text` and its `surfaces`. A file leaves `changes/` in a release, or with the rows of the surfaces that it alone added.",
        )
    }));
    found
}

/// Whether a file that the change brings names the surface `name`, and is
/// of the kind `kind` where one is asked.
fn answered(files: &Files<'_>, name: &str, kind: Option<&str>) -> bool {
    files.brought.iter().any(|(_, said)| {
        said.surfaces.iter().any(|surface| surface == name)
            && kind.is_none_or(|kind| said.kind.as_deref() == Some(kind))
    })
}

/// The findings of the tree's rows: a row that the change adds, with no
/// file of the kind `added` that names it; and a row that stands, one of
/// whose files the change alters or removes, or whose `files` it alters,
/// with no file that names it.
fn of_the_rows(
    base: &str,
    paths: &[Changed],
    table: &Table,
    was: &Base,
    files: &Files<'_>,
) -> Vec<Finding> {
    let mut found = Vec::new();
    for row in &table.rows {
        let before = match &was.rows {
            None => Some(row),
            Some(rows) => rows.iter().find(|before| before.name == row.name),
        };
        let Some(before) = before else {
            if !answered(files, &row.name, Some(ADDED)) {
                found.push(Finding::new(
                    LINT,
                    &table.path,
                    row.line,
                    &format!(
                        "The change against `{base}` adds the surface `{}` to the table, and no file under `{FOLDER}/` that it adds, or whose words it alters, is of the kind `{ADDED}` and names that surface.",
                        row.name
                    ),
                    &fix(&row.name, Some(ADDED)),
                ));
            }
            continue;
        };
        if !answered(files, &row.name, None) {
            found.extend(of_a_row_that_stands(base, paths, table, was, (before, row)));
        }
    }
    found
}

/// The finding of a row that stands, `now`, which `before` was at the base,
/// with no file that names it: at the first file of the surface that the
/// change alters or removes, a file that the base's row alone named among
/// them; else at the row, where the change alters its `files`.
fn of_a_row_that_stands(
    base: &str,
    paths: &[Changed],
    table: &Table,
    was: &Base,
    (before, now): (&Surface, &Surface),
) -> Option<Finding> {
    let moved = paths
        .iter()
        .filter(|changed| {
            (now.stated_by(&changed.path) && was.holds.contains(&changed.path))
                || (before.stated_by(&changed.path) && changed.deleted)
        })
        .min();
    if let Some(moved) = moved {
        let does = if moved.deleted { "removes" } else { "alters" };
        return Some(Finding::new(
            LINT,
            &moved.path,
            1,
            &format!(
                "The change against `{base}` {does} this file, which states the surface `{}`, and no file under `{FOLDER}/` that it adds, or whose words it alters, names that surface.",
                now.name
            ),
            &fix(&now.name, None),
        ));
    }
    let named = |row: &Surface| {
        let mut paths: Vec<String> = row.files.iter().map(|file| file.path.clone()).collect();
        paths.sort_unstable();
        paths
    };
    (named(before) != named(now)).then(|| {
        Finding::new(
            LINT,
            &table.path,
            now.line,
            &format!(
                "The change against `{base}` alters the `files` of the surface `{}` in the table, and no file under `{FOLDER}/` that it adds, or whose words it alters, names that surface.",
                now.name
            ),
            &fix(&now.name, None),
        )
    })
}

/// The findings of the rows that the change removes: one whose file of the
/// kind `added` still waits, at that file; and any other under whose name
/// something was released, with no file of the kind `removed` that names
/// it.
fn of_the_rows_removed(base: &str, table: &Table, was: &Base, files: &Files<'_>) -> Vec<Finding> {
    let mut found = Vec::new();
    for before in was.rows.iter().flatten() {
        let name = before.name.as_str();
        if table.rows.iter().any(|row| row.name == name) || files.unreleased.contains(&name) {
            continue;
        }
        if let Some((_, path)) = files.waiting.iter().find(|(surface, _)| *surface == name) {
            found.push(Finding::new(
                LINT,
                path,
                1,
                &format!(
                    "The change against `{base}` removes the surface `{name}` from the table, and this file of the kind `{ADDED}` still waits for it."
                ),
                "Remove this file, or rewrite it to name only the surfaces that stay; nothing was released under the name, so no file of the kind `removed` is owed.",
            ));
        } else if !answered(files, name, Some(REMOVED)) {
            found.push(Finding::new(
                LINT,
                &table.path,
                1,
                &format!(
                    "The change against `{base}` removes the surface `{name}` from the table, and no file under `{FOLDER}/` that it adds, or whose words it alters, is of the kind `{REMOVED}` and names that surface."
                ),
                &fix(name, Some(REMOVED)),
            ));
        }
    }
    found
}

/// What to add for the surface `name`: a file of `changes/`, of the kind
/// `kind` where the change owes one of a kind.
fn fix(name: &str, kind: Option<&str>) -> String {
    let kind = kind.map_or_else(
        || "`kind`".to_owned(),
        |kind| format!("`kind = \"{kind}\"`"),
    );
    format!(
        "Add a file to `{FOLDER}/`, named for the change in lower-case words joined by `-` and ended with `.toml`, with the licence line first and then {kind}, `breaks`, `surfaces = [\"{name}\"]` and `text`; `{PAGE}` gives the form."
    )
}

#[cfg(test)]
mod tests;
