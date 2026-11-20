// SPDX-License-Identifier: MIT OR Apache-2.0
//! A change's file has its form (`CHANGE-001`).
//!
//! A change's file is each entry directly under `changes/` whose name does
//! not open with `.`. Its form is the one that `docs/versioning.md` gives:
//!
//! - its name is lower-case words joined by `-`, ended with `.toml`;
//! - its first line is the licence line, [`LICENCE`];
//! - it is TOML that holds the four keys of [`KEYS`], and no other;
//! - `kind` is one of [`KINDS`], and `breaks` is `true` or `false`;
//! - `surfaces` is a list of one name at least, each a row of the table of
//!   surfaces;
//! - `text` is a text of one line that ends with a full stop.
//!
//! Each fault is one finding, at its line. A key that is not one of the four
//! names the nearest of them in its fix; a key that the file lacks is not
//! reported when such a key is nearest to it, since that finding says how to
//! spell it.
//!
//! Not judged: that `text` is one sentence, that `kind` and `breaks` say what
//! the change did, and that the surfaces named are the ones it touched,
//! which a person reads.

use toml::Spanned;
use toml::de::{DeTable, DeValue};

use crate::changelog::nearest::nearest;
use crate::changelog::surfaces::{PAGE, Table};
use crate::finding::Finding;
use crate::map::table::line_of;

/// The id of a change's file that has not its form.
pub const LINT: &str = "CHANGE-001";

/// The folder that holds a file for each change, from the root.
pub const FOLDER: &str = "changes";

/// The first line of a change's file. The tag is written in two parts, as
/// `reuse` reads the whole tag anywhere in a file as that file's own licence.
pub const LICENCE: &str = concat!("# SPDX-", "License-Identifier: MIT OR Apache-2.0");

/// The keys that a change's file holds, and no other.
pub const KEYS: [&str; 4] = ["kind", "breaks", "surfaces", "text"];

/// The kinds of change.
pub const KINDS: [&str; 6] = [
    "added",
    "changed",
    "deprecated",
    "removed",
    "fixed",
    "security",
];

/// Holds what a change's file says, as far as it reads.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Read {
    /// Each text of its `surfaces`, a row of the table or not.
    pub surfaces: Vec<String>,
    /// One finding for each fault of its form, sorted.
    pub faults: Vec<Finding>,
}

/// Returns whether `name` is lower-case words joined by `-` and ended with
/// `.toml`: each word is letters from `a` to `z` and digits, one at least.
#[must_use]
pub fn well_named(name: &str) -> bool {
    name.strip_suffix(".toml").is_some_and(|stem| {
        stem.split('-').all(|word| {
            !word.is_empty()
                && word
                    .bytes()
                    .all(|byte| matches!(byte, b'a'..=b'z' | b'0'..=b'9'))
        })
    })
}

/// Returns the finding for an entry of `changes/` that cannot be read. It
/// says nothing of the system's own reason, whose words differ from one
/// machine to the next.
#[must_use]
pub fn unread(path: &str) -> Finding {
    Finding::new(
        LINT,
        path,
        1,
        "This entry of `changes/` is not a file of UTF-8 text, so it is no change's file.",
        "Write it as a TOML file in UTF-8, or remove it; every entry directly under `changes/` is a change's file.",
    )
}

/// Reads the change's file at `path`, from its text, against the table of
/// surfaces: what it names, and a finding for each fault of its form.
#[must_use]
pub fn read(path: &str, text: &str, table: &Table) -> Read {
    let mut reader = Reader {
        path,
        text,
        table,
        faults: Vec::new(),
    };
    let name = path.rsplit('/').next().unwrap_or(path);
    if !well_named(name) {
        reader.refuse(
            0,
            &format!(
                "The name `{name}` is not lower-case words joined by `-` and ended with `.toml`."
            ),
            "Rename the file for the change, in lower-case letters and digits, with `-` between its words and `.toml` at its end.",
        );
    }
    if text.lines().next() != Some(LICENCE) {
        reader.refuse(
            0,
            &format!("The file's first line is not `{LICENCE}`."),
            "Put that line first, exactly as it is written here, and the four keys below it.",
        );
    }
    let surfaces = match DeTable::parse(text) {
        Ok(document) => reader.keys(document.get_ref()),
        Err(error) => {
            reader.refuse(
                error.span().map_or(0, |span| span.start),
                &format!(
                    "The file is not TOML that can be read: {}",
                    error.message().trim()
                ),
                "Correct the TOML at this line.",
            );
            Vec::new()
        }
    };
    reader.faults.sort();
    Read {
        surfaces,
        faults: reader.faults,
    }
}

/// What to do about a key that is missing or holds what it may not.
fn fix_of(key: &str, table: &Table) -> String {
    match key {
        "kind" => "Give `kind` one of `added`, `changed`, `deprecated`, `removed`, `fixed` and `security`, as a text.".to_owned(),
        "breaks" => "Give `breaks` `true` when the change breaks a stable surface, and `false` when it does not, with no quotes.".to_owned(),
        "surfaces" => format!(
            "Give `surfaces` a list of the surfaces that the change touches, one at least, each by its name in `{}`.",
            table.path
        ),
        _ => "Give `text` one sentence for a person, as a text on one line that ends with a full stop.".to_owned(),
    }
}

/// Gathers a finding for each fault of one change's file.
struct Reader<'t> {
    path: &'t str,
    text: &'t str,
    table: &'t Table,
    faults: Vec<Finding>,
}

type Value<'t, 'i> = (usize, &'t DeValue<'i>);

impl Reader<'_> {
    fn refuse(&mut self, at: usize, message: &str, fix: &str) {
        let line = line_of(self.text, at);
        self.faults
            .push(Finding::new(LINT, self.path, line, message, fix));
    }

    /// Holds the file to its four keys, and returns the surfaces it names.
    fn keys(&mut self, table: &DeTable<'_>) -> Vec<String> {
        let mut meant = Vec::new();
        for key in table.keys() {
            let spelt = key.get_ref().as_ref();
            if KEYS.contains(&spelt) {
                continue;
            }
            let near = nearest(spelt, &KEYS).unwrap_or_default();
            meant.push(near);
            self.refuse(
                key.span().start,
                &format!("A change's file has no key `{spelt}`."),
                &format!(
                    "Spell it `{near}`, the nearest of the four keys, or remove it; a change's file holds `kind`, `breaks`, `surfaces` and `text`, and nothing else."
                ),
            );
        }
        for key in KEYS {
            if entry(table, key).is_none() && !meant.contains(&key) {
                let fix = fix_of(key, self.table);
                self.refuse(0, &format!("The file states no `{key}`."), &fix);
            }
        }
        if let Some(value) = entry(table, "kind") {
            self.kind(value);
        }
        if let Some(value) = entry(table, "breaks") {
            self.breaks(value);
        }
        if let Some(value) = entry(table, "text") {
            self.sentence(value);
        }
        entry(table, "surfaces").map_or_else(Vec::new, |value| self.surfaces(value))
    }

    /// Holds `kind` to the six kinds.
    fn kind(&mut self, (at, value): Value<'_, '_>) {
        let message = match value {
            DeValue::String(kind) if KINDS.contains(&kind.as_ref()) => return,
            DeValue::String(kind) => format!("`kind` is `{kind}`, which is no kind of change."),
            DeValue::Integer(_)
            | DeValue::Float(_)
            | DeValue::Boolean(_)
            | DeValue::Datetime(_)
            | DeValue::Array(_)
            | DeValue::Table(_) => "`kind` is not a text.".to_owned(),
        };
        let fix = fix_of("kind", self.table);
        self.refuse(at, &message, &fix);
    }

    /// Holds `breaks` to `true` or `false`.
    fn breaks(&mut self, (at, value): Value<'_, '_>) {
        match value {
            DeValue::Boolean(_) => {}
            DeValue::String(_)
            | DeValue::Integer(_)
            | DeValue::Float(_)
            | DeValue::Datetime(_)
            | DeValue::Array(_)
            | DeValue::Table(_) => {
                let fix = fix_of("breaks", self.table);
                self.refuse(at, "`breaks` is neither `true` nor `false`.", &fix);
            }
        }
    }

    /// Holds `text` to one line that ends with a full stop.
    fn sentence(&mut self, (at, value): Value<'_, '_>) {
        let fix = fix_of("text", self.table);
        let DeValue::String(said) = value else {
            self.refuse(at, "`text` is not a text.", &fix);
            return;
        };
        if said.contains(['\n', '\r']) {
            self.refuse(at, "`text` runs over more than one line.", &fix);
        }
        if !said.ends_with('.') {
            self.refuse(at, "`text` does not end with a full stop.", &fix);
        }
    }

    /// Holds `surfaces` to a list of one name at least, each a row of the
    /// table, and returns each text of it.
    fn surfaces(&mut self, (at, value): Value<'_, '_>) -> Vec<String> {
        let fix = fix_of("surfaces", self.table);
        let DeValue::Array(entries) = value else {
            self.refuse(at, "`surfaces` is not a list.", &fix);
            return Vec::new();
        };
        if entries.is_empty() {
            self.refuse(at, "`surfaces` names no surface.", &fix);
        }
        let mut names = Vec::new();
        for entry in entries {
            match entry.get_ref() {
                DeValue::String(name) => {
                    self.known(entry, name);
                    names.push(name.to_string());
                }
                DeValue::Integer(_)
                | DeValue::Float(_)
                | DeValue::Boolean(_)
                | DeValue::Datetime(_)
                | DeValue::Array(_)
                | DeValue::Table(_) => {
                    self.refuse(
                        entry.span().start,
                        "`surfaces` holds an entry that is not a text.",
                        &fix,
                    );
                }
            }
        }
        names
    }

    /// Holds one name of `surfaces` to the rows of the table.
    fn known(&mut self, entry: &Spanned<DeValue<'_>>, name: &str) {
        let rows = self.table.names();
        if rows.contains(&name) {
            return;
        }
        let fix = nearest(name, &rows).map_or_else(
            || {
                format!(
                    "Add the surface's row to `{}` and to the table of `{PAGE}`; the table holds no row.",
                    self.table.path
                )
            },
            |near| format!("Name the surface as the table spells it; the nearest is `{near}`."),
        );
        self.refuse(
            entry.span().start,
            &format!(
                "`surfaces` names `{name}`, which is no surface of `{}`.",
                self.table.path
            ),
            &fix,
        );
    }
}

/// The value at `key` of `table`, with the byte where its key starts.
fn entry<'t, 'i>(table: &'t DeTable<'i>, key: &str) -> Option<Value<'t, 'i>> {
    table
        .iter()
        .find(|(name, _)| name.get_ref() == key)
        .map(|(name, value)| (name.span().start, value.get_ref()))
}

#[cfg(test)]
mod tests;
