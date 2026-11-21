// SPDX-License-Identifier: MIT OR Apache-2.0
//! The entry that a change adds, held as the waiting files that it gathers
//! are: each change of it has the form of a change's file (`CHANGE-001`).
//!
//! `cargo xtask release` writes an entry from waiting files that the form
//! already holds. An entry written or altered by hand before it is merged
//! is held to the same: each `[[change]]` of it is read as the file of that
//! name would be, so that its kind, its text and its surfaces have their
//! form, and each surface is a row of the table, or, for a change of the
//! kind `removed`, one that left the table or that a release held. So no
//! entry gives a surface the standing of one that was released.
//!
//! An entry that the base holds is not read here: it is history, which
//! `CHANGE-004` holds as it is.

use std::fmt::Write as _;

use crate::changelog::form::{self, FOLDER, LICENCE, Left};
use crate::changelog::release::entry::Entry;
use crate::changelog::surfaces::Table;
use crate::finding::Finding;
use crate::known::list::quoted_key;

/// Returns the findings of the changes of `entry`, which lies at `path`
/// with the text `text`: each fault that the form of a change's file finds
/// in a change, at the line where that change's table starts. `left` names
/// the surfaces that left the table or that a release held.
#[must_use]
pub fn held(path: &str, text: &str, entry: &Entry, table: &Table, left: &[String]) -> Vec<Finding> {
    let starts: Vec<usize> = text
        .lines()
        .enumerate()
        .filter(|(_, line)| line.trim() == "[[change]]")
        .map(|(index, _)| index + 1)
        .collect();
    let mut found = Vec::new();
    for (index, change) in entry.changes.iter().enumerate() {
        let file = format!("{FOLDER}/{}.toml", change.name);
        let mut written = format!(
            "{LICENCE}\nkind = {}\nbreaks = {}\nsurfaces = [",
            quoted_key(&change.kind),
            change.breaks
        );
        for (place, name) in change.surfaces.iter().enumerate() {
            let comma = if place == 0 { "" } else { ", " };
            let _ = write!(written, "{comma}{}", quoted_key(name));
        }
        let _ = writeln!(written, "]\ntext = {}", quoted_key(&change.text));
        let read = form::read(&file, &written);
        let line = starts.get(index).copied().unwrap_or(1);
        let faults =
            read.faults
                .iter()
                .cloned()
                .chain(form::held(&file, &read, table, Left::Known(left)));
        found.extend(faults.map(|fault| {
            Finding::new(
                form::LINT,
                path,
                u32::try_from(line).unwrap_or(u32::MAX),
                &format!(
                    "The change `{}` of this entry: {}",
                    change.name, fault.message
                ),
                &fault.fix,
            )
        }));
    }
    found
}

#[cfg(test)]
mod tests;
