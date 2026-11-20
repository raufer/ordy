// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads a copy's `PIN.toml`: the repository, the tag and the commit that the
//! copy is taken at, and each file of that commit that the copy leaves out.
//!
//! A pin with a fault is a finding at the faulty line. Every key a pin may
//! hold is read, and any other is a fault, so that a mistyped key never
//! passes as no key.

use toml::Spanned;
use toml::de::{DeTable, DeValue};

use crate::finding::Finding;
use crate::map::table::line_of;
use crate::upstream::ledger::LINT;

/// The name of a copy's pin, in the copy's folder.
pub const FILE: &str = "PIN.toml";

/// The keys a pin may hold.
const KEYS: [&str; 4] = ["repository", "tag", "commit", "omitted"];

/// A pin as the owner of a key: it starts at its file's first byte.
const PIN: (usize, &str) = (0, "The pin");

/// The keys that each file a pin leaves out holds.
const OMITTED_KEYS: [&str; 3] = ["path", "bytes", "sha256"];

/// Holds one file of the pinned commit that the copy leaves out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Omitted {
    /// The file's path, from the copy's folder, which is its path upstream.
    pub path: String,
    /// How many bytes the commit holds it at.
    pub bytes: u64,
    /// Its SHA-256 at the commit, in lowercase hexadecimal.
    pub sha256: String,
    /// The line of its entry in the pin, counted from 1.
    pub line: u32,
}

/// Holds the line of each of a pin's three values, counted from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lines {
    /// The line of `repository`.
    pub repository: u32,
    /// The line of `tag`.
    pub tag: u32,
    /// The line of `commit`.
    pub commit: u32,
}

/// Holds what a copy is taken at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pin {
    /// The address of the upstream repository.
    pub repository: String,
    /// The release's tag.
    pub tag: String,
    /// The commit that the tag names, in full.
    pub commit: String,
    /// The files of the commit that the copy leaves out.
    pub omitted: Vec<Omitted>,
    /// Where the pin states its three values.
    pub lines: Lines,
}

/// Returns whether `text` is `length` characters of lowercase hexadecimal.
#[must_use]
pub fn hexadecimal(text: &str, length: usize) -> bool {
    text.len() == length
        && text
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

/// Returns whether `text` is a path that stays inside the folder it is read
/// from: not empty, with `/` between its parts, none of them empty, `.` or
/// `..`.
#[must_use]
pub fn inside(text: &str) -> bool {
    !text.contains('\\')
        && text
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..")
}

/// Reads the pin at `path`, from its text.
///
/// # Errors
///
/// Returns one finding for each fault, at its line.
pub fn read(path: &str, text: &str) -> Result<Pin, Vec<Finding>> {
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
                    "The pin is not TOML that can be read: {}",
                    error.message().trim()
                ),
                "Correct the TOML at this line.",
            );
            return Err(reader.faults);
        }
    };
    let table = document.get_ref();
    for key in table.keys() {
        if !KEYS.contains(&key.get_ref().as_ref()) {
            reader.refuse(
                key.span().start,
                &format!("The pin has no key `{}`.", key.get_ref()),
                "Remove it, or spell it as one of `repository`, `tag`, `commit` and `omitted`.",
            );
        }
    }
    let repository = reader.text(
        table,
        PIN,
        "repository",
        "the `https://` address of the upstream repository",
        |text| text.len() > "https://".len() && text.starts_with("https://") && unbroken(text),
    );
    let tag = reader.text(table, PIN, "tag", "the name of the release's tag", |text| {
        !text.is_empty() && unbroken(text)
    });
    let commit = reader.text(
        table,
        PIN,
        "commit",
        "the full commit that the tag names, 40 characters of `0` to `9` and `a` to `f`",
        |text| hexadecimal(text, 40),
    );
    let omitted = reader.omitted(table);
    let line = |key: &str| entry(table, key).map_or(1, |(at, _)| line_of(text, at));
    let lines = Lines {
        repository: line("repository"),
        tag: line("tag"),
        commit: line("commit"),
    };
    match (repository, tag, commit) {
        (Some(repository), Some(tag), Some(commit)) if reader.faults.is_empty() => Ok(Pin {
            repository,
            tag,
            commit,
            omitted,
            lines,
        }),
        (Some(_) | None, Some(_) | None, Some(_) | None) => Err(reader.faults),
    }
}

/// Whether `text` holds no white space.
fn unbroken(text: &str) -> bool {
    !text.contains(char::is_whitespace)
}

/// Gathers a finding for each fault of one pin.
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

    /// Reads the text at `key` of `table`, which `valid` must admit. `owner`
    /// is what holds the table: the byte where it starts, at which a missing
    /// key is reported, and the words that open a message. `what` says what
    /// the text is.
    fn text(
        &mut self,
        table: &DeTable<'_>,
        owner: (usize, &str),
        key: &str,
        what: &str,
        valid: fn(&str) -> bool,
    ) -> Option<String> {
        let (start, owner) = owner;
        let fix = format!("Give `{key}` {what}, as a text.");
        let Some((at, value)) = entry(table, key) else {
            self.refuse(start, &format!("{owner} states no `{key}`."), &fix);
            return None;
        };
        match value {
            DeValue::String(text) if valid(text) => Some(text.to_string()),
            DeValue::String(_)
            | DeValue::Integer(_)
            | DeValue::Float(_)
            | DeValue::Boolean(_)
            | DeValue::Datetime(_)
            | DeValue::Array(_)
            | DeValue::Table(_) => {
                self.refuse(
                    at,
                    &format!("{owner} states a `{key}` that is not {what}."),
                    &fix,
                );
                None
            }
        }
    }

    /// Reads `omitted`: the files of the commit that the copy leaves out.
    fn omitted(&mut self, table: &DeTable<'_>) -> Vec<Omitted> {
        let Some((at, value)) = entry(table, "omitted") else {
            return Vec::new();
        };
        let DeValue::Array(entries) = value else {
            self.refuse(
                at,
                "The pin's `omitted` is not a list of files.",
                "Write each file that the copy leaves out as `[[omitted]]`, with its `path`, its `bytes` and its `sha256`.",
            );
            return Vec::new();
        };
        let mut omitted = Vec::new();
        for entry in entries {
            omitted.extend(self.left_out(entry));
        }
        omitted
    }

    /// Reads one file that the copy leaves out.
    fn left_out(&mut self, value: &Spanned<DeValue<'_>>) -> Option<Omitted> {
        let at = value.span().start;
        let owner = (at, "A file that the pin leaves out");
        let DeValue::Table(table) = value.get_ref() else {
            self.refuse(
                at,
                "An entry of `omitted` is not a table.",
                "Write each file that the copy leaves out as `[[omitted]]`, with its `path`, its `bytes` and its `sha256`.",
            );
            return None;
        };
        for key in table.keys() {
            if !OMITTED_KEYS.contains(&key.get_ref().as_ref()) {
                self.refuse(
                    key.span().start,
                    &format!("{} has no key `{}`.", owner.1, key.get_ref()),
                    "Remove it, or spell it as one of `path`, `bytes` and `sha256`.",
                );
            }
        }
        let path = self.text(
            table,
            owner,
            "path",
            "the file's path upstream, from the repository's root",
            inside,
        );
        let sha256 = self.text(
            table,
            owner,
            "sha256",
            "the file's SHA-256 at the commit, 64 characters of `0` to `9` and `a` to `f`",
            |text| hexadecimal(text, 64),
        );
        let bytes = self.bytes(table, owner);
        Some(Omitted {
            path: path?,
            bytes: bytes?,
            sha256: sha256?,
            line: line_of(self.text, at),
        })
    }

    /// Reads `bytes`: how large a file that the copy leaves out is.
    fn bytes(&mut self, table: &DeTable<'_>, owner: (usize, &str)) -> Option<u64> {
        let (start, owner) = owner;
        let fix = "Give `bytes` the file's size at the commit, as a whole number above 0.";
        let Some((at, value)) = entry(table, "bytes") else {
            self.refuse(start, &format!("{owner} states no `bytes`."), fix);
            return None;
        };
        let read = match value {
            DeValue::Integer(number) if number.radix() == 10 => {
                number.as_str().replace('_', "").parse::<u64>().ok()
            }
            DeValue::Integer(_)
            | DeValue::String(_)
            | DeValue::Float(_)
            | DeValue::Boolean(_)
            | DeValue::Datetime(_)
            | DeValue::Array(_)
            | DeValue::Table(_) => None,
        };
        let bytes = read.filter(|bytes| *bytes > 0);
        if bytes.is_none() {
            let message = format!("{owner} states `bytes` that are not a whole number above 0.");
            self.refuse(at, &message, fix);
        }
        bytes
    }
}

/// The value at `key` of `table`, with the byte where its key starts.
fn entry<'t, 'i>(table: &'t DeTable<'i>, key: &str) -> Option<(usize, &'t DeValue<'i>)> {
    table
        .iter()
        .find(|(name, _)| name.get_ref() == key)
        .map(|(name, value)| (name.span().start, value.get_ref()))
}

#[cfg(test)]
mod tests;
