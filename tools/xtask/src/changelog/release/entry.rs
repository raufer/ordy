// SPDX-License-Identifier: MIT OR Apache-2.0
//! A release's entry: the files that the release gathered, kept as data
//! under `releases/`, one file for each version.
//!
//! An entry is TOML, named for its version, as `releases/0.1.0.toml`. It
//! opens with the licence's line, states `version` and `day`, and holds one
//! table `[[change]]` for each file that the release gathered: the file's
//! `name`, without its ending, and its four keys as the file stated them.
//! The changes are in the order of their names. An entry that gathered no
//! file holds no such table.
//!
//! [`written`] gives an entry's text, each text of it quoted as
//! [`quoted_key`] quotes a key of `known.toml`, and [`read`] reads it back
//! to the same entry; [`json`] gives the one line that a release attaches.

use std::fmt::Write as _;

use toml::de::{DeTable, DeValue};

use crate::changelog::form::{KINDS, LICENCE, well_named};
use crate::changelog::release::day::is_day;
use crate::changelog::release::version::Version;
use crate::changelog::surfaces::entry as value_at;
use crate::known::list::quoted_key;
use crate::map::table::line_of;

/// The folder that holds the gathered entries, one file for each version,
/// from the root.
pub const FOLDER: &str = "releases";

/// The version of the form of the line that [`json`] gives.
pub const FORMAT: u32 = 1;

/// Holds one change of a release: a file of `changes/` as it was gathered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    /// The file's name, without `.toml`.
    pub name: String,
    /// Its `kind`.
    pub kind: String,
    /// Its `breaks`.
    pub breaks: bool,
    /// Its `surfaces`, in the file's order.
    pub surfaces: Vec<String>,
    /// Its `text`.
    pub text: String,
}

/// Holds a release's entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The release's version.
    pub version: Version,
    /// The day of the release, `YYYY-MM-DD`.
    pub day: String,
    /// What the release gathered, in the order of the names.
    pub changes: Vec<Change>,
}

/// Holds why an entry's file does not read, and the line that says so.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fault {
    /// The line, counted from 1.
    pub line: u32,
    /// What is wrong, as a sentence.
    pub why: String,
}

/// Returns the text of the file that holds `entry`.
#[must_use]
pub fn written(entry: &Entry) -> String {
    let mut text = format!(
        "{LICENCE}\nversion = {}\nday = {}\n",
        quoted_key(&entry.version.to_string()),
        quoted_key(&entry.day)
    );
    for change in &entry.changes {
        let surfaces: Vec<String> = change
            .surfaces
            .iter()
            .map(|name| quoted_key(name))
            .collect();
        let _ = write!(
            text,
            "\n[[change]]\nname = {}\nkind = {}\nbreaks = {}\nsurfaces = [{}]\ntext = {}\n",
            quoted_key(&change.name),
            quoted_key(&change.kind),
            change.breaks,
            surfaces.join(", "),
            quoted_key(&change.text)
        );
    }
    text
}

/// Returns `entry` as one line of JSON, with no line feed: the form's
/// version, the release's version and day, and each change with its name
/// and its four keys, each key in this order. The two characters that end a
/// line for some readers, U+2028 and U+2029, are written as their escapes,
/// so that the line is one line to every reader.
#[must_use]
pub fn json(entry: &Entry) -> String {
    let text = |value: &str| serde_json::Value::from(value).to_string();
    let changes: Vec<String> = entry
        .changes
        .iter()
        .map(|change| {
            let surfaces: Vec<String> = change.surfaces.iter().map(|name| text(name)).collect();
            format!(
                "{{\"name\":{},\"kind\":{},\"breaks\":{},\"surfaces\":[{}],\"text\":{}}}",
                text(&change.name),
                text(&change.kind),
                change.breaks,
                surfaces.join(","),
                text(&change.text)
            )
        })
        .collect();
    format!(
        "{{\"format_version\":{FORMAT},\"version\":{},\"day\":{},\"changes\":[{}]}}",
        text(&entry.version.to_string()),
        text(&entry.day),
        changes.join(",")
    )
    .replace('\u{2028}', "\\u2028")
    .replace('\u{2029}', "\\u2029")
}

/// Reads the entry in the file named `name`, from its text.
///
/// # Errors
///
/// Returns the first fault of its form: a first line that is not the
/// licence's, text that is not TOML, a key that an entry does not hold, a
/// `version` that is no version or not the file's name, a `day` that is no
/// day, or a change without its name and its four keys.
pub fn read(name: &str, text: &str) -> Result<Entry, Fault> {
    let fault = |at: usize, why: &str| Fault {
        line: line_of(text, at),
        why: why.to_owned(),
    };
    if text.lines().next() != Some(LICENCE) {
        return Err(fault(
            0,
            &format!("The entry's first line is not `{LICENCE}`."),
        ));
    }
    let document = DeTable::parse(text).map_err(|error| {
        fault(
            error.span().map_or(0, |span| span.start),
            &format!(
                "The entry is not TOML that can be read: {}",
                error.message().trim()
            ),
        )
    })?;
    let table = document.get_ref();
    if let Some(key) = table
        .keys()
        .find(|key| !["version", "day", "change"].contains(&key.get_ref().as_ref()))
    {
        return Err(fault(
            key.span().start,
            &format!("An entry has no key `{}`.", key.get_ref()),
        ));
    }
    let version = text_at(table, "version")
        .and_then(|stated| Version::read(&stated))
        .filter(|version| name == format!("{version}.toml"))
        .ok_or_else(|| {
            fault(
                0,
                &format!("The entry states no `version` that is three numbers, or an alpha of them, and that its file's name, `{name}`, carries."),
            )
        })?;
    let day = text_at(table, "day")
        .filter(|day| is_day(day))
        .ok_or_else(|| fault(0, "The entry states no `day` of the form `YYYY-MM-DD`."))?;
    let mut changes = Vec::new();
    if let Some((at, stated)) = value_at(table, "change") {
        let DeValue::Array(tables) = stated else {
            return Err(fault(at, "The entry's `change` is not a list of tables."));
        };
        for stated in tables {
            let change = change(stated.get_ref()).ok_or_else(|| {
                fault(
                    stated.span().start,
                    "A change of the entry does not hold its `name`, its `kind`, its `breaks`, its `surfaces` and its `text`, each of its form, and nothing else.",
                )
            })?;
            changes.push(change);
        }
    }
    if !changes.is_sorted_by(|before, after| before.name < after.name) {
        return Err(fault(
            0,
            "The entry's changes are not in the order of their names, each name once.",
        ));
    }
    Ok(Entry {
        version,
        day,
        changes,
    })
}

/// Returns the text at `key` of `table`; none when the key is missing or
/// holds another kind of value.
fn text_at(table: &DeTable<'_>, key: &str) -> Option<String> {
    let (_, value) = value_at(table, key)?;
    if let DeValue::String(text) = value {
        Some(text.to_string())
    } else {
        None
    }
}

/// Reads one change of an entry; none when it lacks a key, holds another,
/// or holds a value that a change's file could not state.
fn change(stated: &DeValue<'_>) -> Option<Change> {
    let DeValue::Table(table) = stated else {
        return None;
    };
    let keys = ["name", "kind", "breaks", "surfaces", "text"];
    if table.len() != keys.len() {
        return None;
    }
    let name = text_at(table, "name").filter(|name| well_named(&format!("{name}.toml")))?;
    let kind = text_at(table, "kind").filter(|kind| KINDS.contains(&kind.as_str()))?;
    let Some((_, DeValue::Boolean(breaks))) = value_at(table, "breaks") else {
        return None;
    };
    let Some((_, DeValue::Array(names))) = value_at(table, "surfaces") else {
        return None;
    };
    let mut surfaces = Vec::new();
    for name in names {
        let DeValue::String(name) = name.get_ref() else {
            return None;
        };
        if name.trim().is_empty() || name.contains(['\n', '\r']) {
            return None;
        }
        surfaces.push(name.to_string());
    }
    let text = text_at(table, "text").filter(|text| !text.contains(['\n', '\r']))?;
    (!surfaces.is_empty()).then_some(Change {
        name,
        kind,
        breaks: *breaks,
        surfaces,
        text,
    })
}

#[cfg(test)]
mod tests;
