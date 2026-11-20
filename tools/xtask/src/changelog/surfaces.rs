// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads the table of surfaces, `surfaces.toml` in this crate's folder: one
//! row for each surface that `docs/versioning.md` lists, with its tier and
//! the committed files that pin it.
//!
//! A row is a `[[surface]]` with three keys: its `name`, as a change's file
//! spells it; its `tier`, `stable` or `preview`; and its `pins`, a list of
//! paths from the repository's root. In a pin, `*` stands for any characters
//! of one name, and never for a `/`. A surface that no committed file pins
//! alone has an empty list.
//!
//! A table with a fault is a `[surfaces]` finding at the faulty line, and
//! nothing is judged by it. Every key a row may hold is read, and any other
//! is a fault, so that a mistyped key never passes as no key.

use toml::Spanned;
use toml::de::{DeTable, DeValue};

use crate::finding::Finding;
use crate::map::table::line_of;
use crate::upstream::pin::inside;

/// The table's name, in this crate's folder.
pub const FILE: &str = "surfaces.toml";

/// The id of a fault in the table itself.
pub const LINT: &str = "surfaces";

/// The page that lists the surfaces and gives the form of a change's file.
pub const PAGE: &str = "docs/versioning.md";

/// The keys that a row holds.
const KEYS: [&str; 3] = ["name", "tier", "pins"];

/// How a row is written.
const WRITTEN: &str = "Write each surface as `[[surface]]` with its `name`, its `tier`, `stable` or `preview`, and its `pins`, a list of paths from the repository's root.";

/// Names what a version promises of a surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    /// It follows the rules of `docs/versioning.md`.
    Stable,
    /// It may change or go in any release.
    Preview,
}

/// Holds one row of the table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Surface {
    /// The surface's name, as a change's file spells it.
    pub name: String,
    /// What a version promises of it.
    pub tier: Tier,
    /// The committed files that pin it, each a path from the root in which
    /// `*` stands for any characters of one name.
    pub pins: Vec<String>,
    /// The row's line in the table, counted from 1.
    pub line: u32,
}

impl Surface {
    /// Returns whether `path`, from the repository's root, is a file that
    /// pins this surface.
    #[must_use]
    pub fn pinned_by(&self, path: &str) -> bool {
        self.pins.iter().any(|pin| matches(pin, path))
    }
}

/// Returns whether `path` is one that `pin` names: the two hold as many
/// names between their `/`, and each name of the path is the pin's own,
/// where `*` stands for any characters.
#[must_use]
pub fn matches(pin: &str, path: &str) -> bool {
    let (mut wanted, mut given) = (pin.split('/'), path.split('/'));
    loop {
        match (wanted.next(), given.next()) {
            (None, None) => return true,
            (Some(pattern), Some(name)) if named(pattern, name) => {}
            (Some(_) | None, Some(_) | None) => return false,
        }
    }
}

/// Whether `name` is what `pattern` spells, each `*` of the pattern standing
/// for any characters, none among them.
fn named(pattern: &str, name: &str) -> bool {
    let mut parts = pattern.split('*');
    let first = parts.next().unwrap_or_default();
    let Some(mut rest) = name.strip_prefix(first) else {
        return false;
    };
    let mut between: Vec<&str> = parts.collect();
    let Some(last) = between.pop() else {
        return rest.is_empty();
    };
    for part in between {
        let Some((_, after)) = rest.split_once(part) else {
            return false;
        };
        rest = after;
    }
    rest.ends_with(last)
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
                &format!("The table of surfaces has no entry `{other}` of this form."),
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
                "Remove one of the two rows; a surface has one row, with every file that pins it.",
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
            self.refuse(at, "An entry of `surface` is not a table.", WRITTEN);
            return None;
        };
        for key in table.keys() {
            if !KEYS.contains(&key.get_ref().as_ref()) {
                self.refuse(
                    key.span().start,
                    &format!("A surface has no key `{}`.", key.get_ref()),
                    "Remove it, or spell it as one of `name`, `tier` and `pins`.",
                );
            }
        }
        let name = self.name(table, at);
        let tier = self.tier(table, at);
        let pins = self.pins(table, at);
        Some(Surface {
            name: name?,
            tier: tier?,
            pins: pins?,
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

    /// Reads `pins`: a list of paths from the root, which may be empty.
    fn pins(&mut self, table: &DeTable<'_>, row: usize) -> Option<Vec<String>> {
        let fix = "Give `pins` a list of paths from the repository's root, with `/` between their names, and `[]` when no committed file pins the surface alone.";
        let Some((at, value)) = entry(table, "pins") else {
            self.refuse(row, "A surface states no `pins`.", fix);
            return None;
        };
        let DeValue::Array(entries) = value else {
            self.refuse(at, "A surface states `pins` that are not a list.", fix);
            return None;
        };
        let mut pins = Vec::new();
        let mut whole = true;
        for entry in entries {
            match entry.get_ref() {
                DeValue::String(text) if inside(text) => pins.push(text.to_string()),
                DeValue::String(_)
                | DeValue::Integer(_)
                | DeValue::Float(_)
                | DeValue::Boolean(_)
                | DeValue::Datetime(_)
                | DeValue::Array(_)
                | DeValue::Table(_) => {
                    self.refuse(
                        entry.span().start,
                        "A surface states a pin that is not a path from the repository's root.",
                        fix,
                    );
                    whole = false;
                }
            }
        }
        whole.then_some(pins)
    }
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
