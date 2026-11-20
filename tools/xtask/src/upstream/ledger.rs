// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads `upstream/ledger.toml`: one row for each upstream test function,
//! under its copy and its file, with its state.
//!
//! A row is `<test> = { state = "…" }` under `[<copy>."<file>"]`. A row that
//! is `not yet covered` holds its state alone; one that is `covered` names a
//! test of this repository by its `path` and its `test`; one that `does not
//! apply` gives its `reason`. TOML refuses a key written twice, so a test has
//! one row at most.
//!
//! A ledger with a fault is a finding at the faulty line, and nothing is
//! judged by it. Every key a row may hold is read, and any other is a fault,
//! so that a mistyped state never passes as a state.

use toml::Spanned;
use toml::de::{DeTable, DeValue};

use crate::finding::Finding;
use crate::map::table::line_of;
use crate::stages::quoted;

/// The ledger, from the repository's root.
pub const PATH: &str = "upstream/ledger.toml";

/// The id of every finding about the ledger, the copies and their pins.
pub const LINT: &str = "UPSTREAM-001";

/// The state of a row that nothing is decided for.
pub const NOT_YET_COVERED: &str = "not yet covered";

/// The state of a row that a test of this repository answers.
pub const COVERED: &str = "covered";

/// The state of a row whose upstream test holds nothing that importa does.
pub const DOES_NOT_APPLY: &str = "does not apply";

/// How a row is written, in each of its states.
const WRITTEN: &str = "Write the row as `{ state = \"not yet covered\" }`, as `{ state = \"covered\", path = \"<file>\", test = \"<test>\" }` or as `{ state = \"does not apply\", reason = \"<why>\" }`.";

/// Names what has become of an upstream test.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    /// Nothing is decided for it.
    NotYetCovered,
    /// A test of this repository holds what it holds.
    Covered {
        /// The file of that test, from the repository's root.
        path: String,
        /// The test's name in that file.
        test: String,
    },
    /// It holds nothing that importa does.
    DoesNotApply {
        /// Why, as a sentence.
        reason: String,
    },
}

impl State {
    /// Returns the state as the ledger spells it.
    #[must_use]
    pub const fn word(&self) -> &'static str {
        match self {
            Self::NotYetCovered => NOT_YET_COVERED,
            Self::Covered { .. } => COVERED,
            Self::DoesNotApply { .. } => DOES_NOT_APPLY,
        }
    }
}

/// Holds one row of the ledger.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// The copy that holds the test: a folder of `upstream/`.
    pub copy: String,
    /// The test's file, from the copy's folder.
    pub file: String,
    /// The test's name, as pytest gives it without parameters.
    pub test: String,
    /// What has become of the test.
    pub state: State,
    /// The row's line in the ledger, counted from 1.
    pub line: u32,
}

impl Row {
    /// Returns whether this row is the row of the same test as `other`.
    #[must_use]
    pub fn names(&self, other: &Self) -> bool {
        self.copy == other.copy && self.file == other.file && self.test == other.test
    }
}

/// Returns a finding at `line` of the ledger.
#[must_use]
pub fn at(line: u32, message: &str, fix: &str) -> Finding {
    Finding::new(LINT, PATH, line, message, fix)
}

/// Reads the ledger from its text: its rows, in the order of their copy,
/// their file and their name.
///
/// # Errors
///
/// Returns one finding for each fault, at its line.
pub fn read(text: &str) -> Result<Vec<Row>, Vec<Finding>> {
    let document = DeTable::parse(text).map_err(|error| {
        let line = line_of(text, error.span().map_or(0, |span| span.start));
        vec![at(
            line,
            &format!(
                "The ledger is not TOML that can be read: {}",
                error.message().trim()
            ),
            "Correct the TOML at this line; a test has one row, and a key is written once.",
        )]
    })?;
    let mut reader = Reader {
        text,
        rows: Vec::new(),
        faults: Vec::new(),
    };
    for (copy, files) in document.get_ref() {
        let DeValue::Table(files) = files.get_ref() else {
            reader.refuse(
                copy,
                &format!("`{}` is not a table of a copy's files.", copy.get_ref()),
                "Write the rows of a copy under `[<copy>.\"<file>\"]`, one table for each file.",
            );
            continue;
        };
        for (file, rows) in files {
            let DeValue::Table(rows) = rows.get_ref() else {
                reader.refuse(
                    file,
                    &format!("`{}` is not a table of a file's rows.", file.get_ref()),
                    "Write the rows of a file under `[<copy>.\"<file>\"]`, one row for each test function.",
                );
                continue;
            };
            for (test, row) in rows {
                reader.row(copy.get_ref(), file.get_ref(), test, row.get_ref());
            }
        }
    }
    if reader.faults.is_empty() {
        Ok(reader.rows)
    } else {
        Err(reader.faults)
    }
}

/// Gathers the rows of the ledger, and a finding for each fault.
struct Reader<'t> {
    text: &'t str,
    rows: Vec<Row>,
    faults: Vec<Finding>,
}

type Key<'i> = Spanned<std::borrow::Cow<'i, str>>;

impl Reader<'_> {
    fn refuse(&mut self, key: &Key<'_>, message: &str, fix: &str) {
        let line = line_of(self.text, key.span().start);
        self.faults.push(at(line, message, fix));
    }

    /// Reads one row: its state, and the keys that state holds, each a text.
    fn row(&mut self, copy: &str, file: &str, test: &Key<'_>, value: &DeValue<'_>) {
        let name = test.get_ref();
        let DeValue::Table(table) = value else {
            self.refuse(
                test,
                &format!("The row `{name}` is not a table with a `state`."),
                WRITTEN,
            );
            return;
        };
        let mut texts: Vec<(&str, &str)> = Vec::new();
        for (key, value) in table {
            match value.get_ref() {
                DeValue::String(said) if !said.trim().is_empty() => {
                    texts.push((key.get_ref().as_ref(), said.as_ref()));
                }
                DeValue::String(_)
                | DeValue::Integer(_)
                | DeValue::Float(_)
                | DeValue::Boolean(_)
                | DeValue::Datetime(_)
                | DeValue::Array(_)
                | DeValue::Table(_) => {
                    let message = format!("The row `{name}` gives `{}` no text.", key.get_ref());
                    self.refuse(test, &message, WRITTEN);
                    return;
                }
            }
        }
        texts.sort_unstable();
        let held: Vec<&str> = texts.iter().map(|(key, _)| *key).collect();
        let text_of = |wanted: &str| {
            texts
                .iter()
                .find(|(key, _)| *key == wanted)
                .map_or_else(String::new, |(_, text)| (*text).to_owned())
        };
        let state = match (text_of("state").as_str(), held.as_slice()) {
            ("", _) => {
                let message = format!("The row `{name}` states no `state`.");
                self.refuse(test, &message, WRITTEN);
                return;
            }
            (NOT_YET_COVERED, ["state"]) => State::NotYetCovered,
            (COVERED, ["path", "state", "test"]) => State::Covered {
                path: text_of("path"),
                test: text_of("test"),
            },
            (DOES_NOT_APPLY, ["reason", "state"]) => State::DoesNotApply {
                reason: text_of("reason"),
            },
            (NOT_YET_COVERED | COVERED | DOES_NOT_APPLY, _) => {
                let message = format!(
                    "The row `{name}` is `{}` and holds {}, which are not the keys of that state.",
                    text_of("state"),
                    quoted(&held)
                );
                self.refuse(test, &message, WRITTEN);
                return;
            }
            (other, _) => {
                let message =
                    format!("The row `{name}` states `{other}`, which is no state of a row.");
                self.refuse(test, &message, WRITTEN);
                return;
            }
        };
        self.rows.push(Row {
            copy: copy.to_owned(),
            file: file.to_owned(),
            test: name.to_string(),
            state,
            line: line_of(self.text, test.span().start),
        });
    }
}

#[cfg(test)]
mod tests;
