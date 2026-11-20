// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads the table of surfaces, `surfaces.toml` in this crate's folder: one
//! row for each surface that `docs/versioning.md` lists, with its tier and
//! the committed files that state it.
//!
//! A row is a `[[surface]]` with three keys: its `name`, as a change's file
//! spells it; its `tier`, `stable` or `preview`; and its `files`, a list of
//! one path at least, from the repository's root. In the last name of a
//! path, `*` stands for any characters. The folders before it are written
//! out, so that each path says which folder holds the surface's files.
//!
//! A table with a fault is a `[surfaces]` finding at the faulty line, and
//! nothing is judged by it. Every key a row may hold is read, and any other
//! is a fault, so that a mistyped key never passes as no key.

use toml::Spanned;
use toml::de::{DeTable, DeValue};

use crate::finding::Finding;
use crate::map::place;
use crate::map::table::line_of;
use crate::upstream::pin::inside;

/// The table's name, in this crate's folder.
pub const FILE: &str = "surfaces.toml";

/// The id of a fault in the table itself, and of a tree that the table does
/// not account for.
pub const LINT: &str = "surfaces";

/// The page that lists the surfaces and gives the form of a change's file.
pub const PAGE: &str = "docs/versioning.md";

/// The keys that a row holds.
const KEYS: [&str; 3] = ["name", "tier", "files"];

/// How a row is written.
const WRITTEN: &str = "Write each surface as `[[surface]]` with its `name`, its `tier`, `stable` or `preview`, and its `files`, a list of paths from the repository's root.";

/// What `files` holds.
const FILES: &str = "Give `files` a list of paths from the repository's root, one at least, with `/` between their names; `*` stands for any characters in a path's last name alone, and `?` and `[` are not read.";

/// Names what a version promises of a surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    /// What `docs/versioning.md` states holds for it.
    Stable,
    /// It may change or go in any release.
    Preview,
}

/// Holds one path of a row's `files`, in whose last name `*` stands for any
/// characters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pattern {
    /// The path, from the repository's root.
    pub path: String,
    /// Its line in the table, counted from 1.
    pub line: u32,
}

impl Pattern {
    /// Returns the folder that holds the files it names: the path less its
    /// last name.
    #[must_use]
    pub fn folder(&self) -> &str {
        self.path.rsplit_once('/').map_or("", |(folder, _)| folder)
    }

    /// Returns how the names of its files end: its last name from the last
    /// `.`, and nothing where that name holds no `.` or a `*` follows it.
    #[must_use]
    pub fn ending(&self) -> &str {
        let name = self.path.rsplit('/').next().unwrap_or_default();
        name.rfind('.')
            .and_then(|at| name.get(at..))
            .filter(|ending| !ending.contains('*'))
            .unwrap_or_default()
    }

    /// Returns whether `path`, from the repository's root, is a file that it
    /// names.
    #[must_use]
    pub fn names(&self, path: &str) -> bool {
        place::names(&self.path, path)
    }

    /// Returns whether `path` is a file of its kind: one under its folder, at
    /// any depth, whose name ends as its files' names end.
    #[must_use]
    pub fn of_its_kind(&self, path: &str) -> bool {
        path.strip_prefix(self.folder())
            .is_some_and(|rest| rest.starts_with('/'))
            && path.ends_with(self.ending())
    }
}

/// Holds one row of the table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Surface {
    /// The surface's name, as a change's file spells it.
    pub name: String,
    /// What a version promises of it.
    pub tier: Tier,
    /// The committed files that state it, one at least.
    pub files: Vec<Pattern>,
    /// The row's line in the table, counted from 1.
    pub line: u32,
}

impl Surface {
    /// Returns whether `path`, from the repository's root, is a file that
    /// states this surface.
    #[must_use]
    pub fn stated_by(&self, path: &str) -> bool {
        self.files.iter().any(|pattern| pattern.names(path))
    }
}

/// Holds the table, once read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Table {
    /// The table's path, from the repository's root.
    pub path: String,
    /// Its rows, in the order of the file.
    pub rows: Vec<Surface>,
}

impl Table {
    /// Returns the name of each surface, in the order of the file.
    #[must_use]
    pub fn names(&self) -> Vec<&str> {
        self.rows.iter().map(|row| row.name.as_str()).collect()
    }

    /// Returns whether a file of some row is `path`.
    #[must_use]
    pub fn states(&self, path: &str) -> bool {
        self.rows.iter().any(|row| row.stated_by(path))
    }
}

/// Returns the finding for a table that cannot be read. It says nothing of
/// the system's own reason, whose words differ from one machine to the next.
#[must_use]
pub fn unread(path: &str) -> Finding {
    Finding::new(
        LINT,
        path,
        1,
        &format!("The table of surfaces, `{path}`, is missing or is not UTF-8 text."),
        &format!("Restore `{path}`, which holds one row for each surface that `{PAGE}` lists."),
    )
}

/// Reads the table at `path`, from its text.
///
/// # Errors
///
/// Returns one `[surfaces]` finding for each fault, at its line.
pub fn read(path: &str, text: &str) -> Result<Table, Vec<Finding>> {
    let mut reader = Reader {
        path,
        text,
        faults: Vec::new(),
    };
    let document = match DeTable::parse(text) {
        Ok(document) => document,
        Err(error) => {
            reader.refuse(
                error.span().map_or(0, |span| span.start),
                &format!(
                    "The table of surfaces is not TOML that can be read: {}",
                    error.message().trim()
                ),
                "Correct the TOML at this line.",
            );
            return Err(reader.faults);
        }
    };
    let mut rows = Vec::new();
    for (key, value) in document.get_ref() {
        match (key.get_ref().as_ref(), value.get_ref()) {
            ("surface", DeValue::Array(entries)) => {
                rows.extend(entries.iter().filter_map(|entry| reader.row(entry)));
            }
            (other, _) => reader.refuse(
                key.span().start,
                &format!("The table of surfaces has no key `{other}` of this form."),
                WRITTEN,
            ),
        }
    }
    for (index, row) in rows.iter().enumerate() {
        if rows
            .iter()
            .take(index)
            .any(|before| before.name == row.name)
        {
            reader.faults.push(Finding::new(
                LINT,
                path,
                row.line,
                &format!("The table holds the surface `{}` twice.", row.name),
                "Remove one of the two rows; a surface has one row, with every file that states it.",
            ));
        }
    }
    if reader.faults.is_empty() {
        Ok(Table {
            path: path.to_owned(),
            rows,
        })
    } else {
        Err(reader.faults)
    }
}

/// Gathers a finding for each fault of the table.
struct Reader<'t> {
    path: &'t str,
    text: &'t str,
    faults: Vec<Finding>,
}

impl Reader<'_> {
    fn refuse(&mut self, at: usize, message: &str, fix: &str) {
        let line = line_of(self.text, at);
        self.faults
            .push(Finding::new(LINT, self.path, line, message, fix));
    }

    /// Reads one row; none when it has a fault.
    fn row(&mut self, entry: &Spanned<DeValue<'_>>) -> Option<Surface> {
        let at = entry.span().start;
        let DeValue::Table(table) = entry.get_ref() else {
            self.refuse(at, "A row of `surface` is not a table.", WRITTEN);
            return None;
        };
        for key in table.keys() {
            if !KEYS.contains(&key.get_ref().as_ref()) {
                self.refuse(
                    key.span().start,
                    &format!("A surface has no key `{}`.", key.get_ref()),
                    "Remove it, or spell it as one of `name`, `tier` and `files`.",
                );
            }
        }
        let name = self.name(table, at);
        let tier = self.tier(table, at);
        let files = self.files(table, at);
        Some(Surface {
            name: name?,
            tier: tier?,
            files: files?,
            line: line_of(self.text, at),
        })
    }

    /// Reads `name`: a text of one line that is not empty.
    fn name(&mut self, table: &DeTable<'_>, row: usize) -> Option<String> {
        let fix = "Give `name` the surface's name as `docs/versioning.md` lists it, as a text of one line.";
        let Some((at, value)) = entry(table, "name") else {
            self.refuse(row, "A surface states no `name`.", fix);
            return None;
        };
        match value {
            DeValue::String(text) if !text.trim().is_empty() && !text.contains(['\n', '\r']) => {
                Some(text.to_string())
            }
            DeValue::String(_)
            | DeValue::Integer(_)
            | DeValue::Float(_)
            | DeValue::Boolean(_)
            | DeValue::Datetime(_)
            | DeValue::Array(_)
            | DeValue::Table(_) => {
                self.refuse(
                    at,
                    "A surface states a `name` that is not a text of one line.",
                    fix,
                );
                None
            }
        }
    }

    /// Reads `tier`: one of the two tiers.
    fn tier(&mut self, table: &DeTable<'_>, row: usize) -> Option<Tier> {
        let fix = "Give `tier` one of `stable` and `preview`, as a text.";
        let Some((at, value)) = entry(table, "tier") else {
            self.refuse(row, "A surface states no `tier`.", fix);
            return None;
        };
        let tier = match value {
            DeValue::String(text) if text == "stable" => Some(Tier::Stable),
            DeValue::String(text) if text == "preview" => Some(Tier::Preview),
            DeValue::String(_)
            | DeValue::Integer(_)
            | DeValue::Float(_)
            | DeValue::Boolean(_)
            | DeValue::Datetime(_)
            | DeValue::Array(_)
            | DeValue::Table(_) => None,
        };
        if tier.is_none() {
            self.refuse(at, "A surface states a `tier` that is no tier.", fix);
        }
        tier
    }

    /// Reads `files`: a list of one path at least, each from the root, with
    /// its folders written out.
    fn files(&mut self, table: &DeTable<'_>, row: usize) -> Option<Vec<Pattern>> {
        let Some((at, value)) = entry(table, "files") else {
            self.refuse(row, "A surface states no `files`.", FILES);
            return None;
        };
        let DeValue::Array(entries) = value else {
            self.refuse(at, "A surface states `files` that are not a list.", FILES);
            return None;
        };
        if entries.is_empty() {
            self.refuse(at, "A surface states `files` that hold no path.", FILES);
        }
        let mut files = Vec::new();
        for entry in entries {
            match entry.get_ref() {
                DeValue::String(text) if written_out(text) => files.push(Pattern {
                    path: text.to_string(),
                    line: line_of(self.text, entry.span().start),
                }),
                DeValue::String(_)
                | DeValue::Integer(_)
                | DeValue::Float(_)
                | DeValue::Boolean(_)
                | DeValue::Datetime(_)
                | DeValue::Array(_)
                | DeValue::Table(_) => {
                    self.refuse(
                        entry.span().start,
                        "A surface states a file that is not a path from the repository's root, in a folder that is written out.",
                        FILES,
                    );
                }
            }
        }
        Some(files)
    }
}

/// Whether `text` is a path that a row may hold: from the root, in a folder
/// that holds no `*`, and with neither `?` nor `[`.
fn written_out(text: &str) -> bool {
    inside(text)
        && !text.contains(['?', '['])
        && text
            .rsplit_once('/')
            .is_some_and(|(folder, _)| !folder.contains('*'))
}

/// Returns the value at `key` of `table`, with the byte where its key
/// starts: where a finding about the value is placed.
pub(crate) fn entry<'t, 'i>(table: &'t DeTable<'i>, key: &str) -> Option<(usize, &'t DeValue<'i>)> {
    table
        .iter()
        .find(|(name, _)| name.get_ref() == key)
        .map(|(name, value)| (name.span().start, value.get_ref()))
}

#[cfg(test)]
mod tests;
