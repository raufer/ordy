// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a change owes the changelog (`CHANGE-002`).
//!
//! Against its base, a change owes a file of `changes/`:
//!
//! - for each surface whose row stands and one of whose files it alters or
//!   removes: a file that names the surface;
//! - for each row that it adds to the table of surfaces: a file of the kind
//!   `added` that names the surface;
//! - for each row that it removes: a file of the kind `removed` that names
//!   the surface.
//!
//! A file that the change adds under a path of a row that stands owes
//! nothing, since nothing that was stated changed. And a change removes no
//! file of `changes/`: a file leaves that folder in the release that gathers
//! it.
//!
//! A file of `changes/` answers when the change brings it: adds it, or
//! alters what it says, its `kind`, its `breaks`, its `surfaces` or its
//! `text`, against the base's file of the same name. A file whose words
//! stand answers nothing: a blank line more, another mode, or another name
//! for what a removed file said.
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
    /// The path of each file that the change removes.
    pub removed: Vec<&'a str>,
}

/// Returns what the change does to the files of `changes/`. `paths` is the
/// changed set, `tree` each file that the folder holds with what it says,
/// and `was` what the base holds.
#[must_use]
pub fn files<'a>(paths: &'a [Changed], tree: &'a [(String, Said)], was: &Base) -> Files<'a> {
    let held = |path: &str| tree.iter().any(|(file, _)| file == path);
    let removed: Vec<&str> = paths
        .iter()
        .filter(|changed| changed.deleted)
        .map(|changed| changed.path.as_str())
        .filter(|path| form::file_name(path).is_some() && !held(path))
        .collect();
    let gone: Vec<&Said> = removed
        .iter()
        .filter_map(|path| was.said.get(*path))
        .collect();
    let brought = tree
        .iter()
        .filter(|(path, _)| paths.iter().any(|changed| changed.path == *path))
        .filter(|(path, said)| was.said.get(path) != Some(said))
        .filter(|(_, said)| !gone.contains(&said))
        .map(|(path, said)| (path.as_str(), said))
        .collect();
    Files { brought, removed }
}

/// Returns each finding of the change against `base`: a surface whose file
/// it alters or removes, a row that it adds and a row that it removes, each
/// with no file brought that answers for it, and each file of `changes/`
/// that it removes. `paths` is the changed set, `table` the tree's table,
/// `was` what the base holds, and `files` what the change does to the files
/// of `changes/`.
#[must_use]
pub fn findings(
    base: &str,
    paths: &[Changed],
    table: &Table,
    was: &Base,
    files: &Files<'_>,
) -> Vec<Finding> {
    let named = |name: &str, kind: Option<&str>| {
        files.brought.iter().any(|(_, said)| {
            said.surfaces.iter().any(|surface| surface == name)
                && kind.is_none_or(|kind| said.kind.as_deref() == Some(kind))
        })
    };
    let stood = |row: &Surface| {
        was.rows
            .as_ref()
            .is_none_or(|rows| rows.iter().any(|before| before.name == row.name))
    };
    let mut found = Vec::new();
    for row in &table.rows {
        if !stood(row) {
            if !named(&row.name, Some(ADDED)) {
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
        }
        let moved = paths
            .iter()
            .filter(|changed| row.stated_by(&changed.path) && was.holds.contains(&changed.path))
            .min();
        if let Some(moved) = moved.filter(|_| !named(&row.name, None)) {
            let does = if moved.deleted { "removes" } else { "alters" };
            found.push(Finding::new(
                LINT,
                &moved.path,
                1,
                &format!(
                    "The change against `{base}` {does} this file, which states the surface `{}`, and no file under `{FOLDER}/` that it adds, or whose words it alters, names that surface.",
                    row.name
                ),
                &fix(&row.name, None),
            ));
        }
    }
    for before in was.rows.iter().flatten() {
        if !table.rows.iter().any(|row| row.name == before.name)
            && !named(&before.name, Some(REMOVED))
        {
            found.push(Finding::new(
                LINT,
                &table.path,
                1,
                &format!(
                    "The change against `{base}` removes the surface `{}` from the table, and no file under `{FOLDER}/` that it adds, or whose words it alters, is of the kind `{REMOVED}` and names that surface.",
                    before.name
                ),
                &fix(&before.name, Some(REMOVED)),
            ));
        }
    }
    found.extend(files.removed.iter().map(|path| {
        Finding::new(
            LINT,
            path,
            1,
            &format!(
                "The change against `{base}` removes this file, which waits for the release that gathers it."
            ),
            "Restore the file; where it says too little or too much, alter its `text` and its `surfaces`. A release alone removes the files of `changes/`.",
        )
    }));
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
