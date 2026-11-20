// SPDX-License-Identifier: MIT OR Apache-2.0
//! A change that moves a surface's pin brings a file that names the surface
//! (`CHANGE-002`).
//!
//! A pin is a committed file that a row of the table of surfaces names: a
//! schema, the registry's data, a golden of the JSON output. A change moves
//! a pin when it adds, alters or removes the file. It brings a change's file
//! when a file of `changes/` is in its changed set and is not deleted: one
//! that it adds, or one that waited there and that it alters, so that two
//! changes to one surface before a release may share one entry.
//!
//! The lint judges by the pins alone, and no trailer lifts it: a change that
//! moves no pin owes no file, whatever else it touches.

use crate::changed::Changed;
use crate::changelog::form::FOLDER;
use crate::changelog::surfaces::{PAGE, Table};
use crate::finding::Finding;

/// The id of a change that moves a surface's pin and brings no file that
/// names the surface.
pub const LINT: &str = "CHANGE-002";

/// Returns one finding for each surface of `table` whose pins the change
/// against `base` moves, and that none of the files it brings names: at the
/// first of those pins, in the order of the paths. `paths` is the changed
/// set, and `brought` every name of `surfaces` in the files of `changes/`
/// that the change brings.
#[must_use]
pub fn findings(base: &str, paths: &[Changed], table: &Table, brought: &[String]) -> Vec<Finding> {
    table
        .rows
        .iter()
        .filter(|row| !brought.contains(&row.name))
        .filter_map(|row| {
            let moved = paths
                .iter()
                .filter(|changed| row.pinned_by(&changed.path))
                .min()?;
            let does = if moved.deleted {
                "removes"
            } else {
                "adds or alters"
            };
            Some(Finding::new(
                LINT,
                &moved.path,
                1,
                &format!(
                    "The change against `{base}` {does} this file, which pins the surface `{}`, and brings no file under `{FOLDER}/` that names that surface.",
                    row.name
                ),
                &format!(
                    "Add a file to `{FOLDER}/`, named for the change in lower-case words joined by `-` and ended with `.toml`, with the licence line first and then `kind`, `breaks`, `surfaces = [\"{}\"]` and `text`; `{PAGE}` gives the form.",
                    row.name
                ),
            ))
        })
        .collect()
}

#[cfg(test)]
mod tests;
