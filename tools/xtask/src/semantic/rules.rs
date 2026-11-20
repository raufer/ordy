// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads the rules: each item of each file under `.perch/rules/`.
//!
//! A rule file is a list. An item opens at the margin with `- name: <id>`,
//! and each further key stands two spaces in: `where` and `except` (globs
//! that [`glob`] reads), `each` (`file`, `method` or `test`), `sees`
//! (`file`), `context` (a document sent with each unit: a path from the
//! root, or a file's name, for the nearest file of that name above the
//! unit), `min` (the floor, in percent), `gate` and `ensure` (the sentence,
//! on its line or as a block four spaces in).
//!
//! The reader refuses what it does not read, so that a mistyped key never
//! passes as no key: an unknown key, a second key of one name, a value out
//! of its range, a line of another form. Each is a finding of
//! [`LINT`] at its line, and its rule is put to nothing.

use std::path::Path;

use crate::finding::Finding;
use crate::semantic::{LINT, glob};
use crate::stages::quoted;
use crate::system::System;

/// The folder of the rule files, from the repository's root.
pub const FOLDER: &str = ".perch/rules";

/// The keys of a rule that this reader reads.
pub const KEYS: [&str; 9] = [
    "name", "where", "except", "each", "sees", "context", "min", "gate", "ensure",
];

/// The floors that a rule may state: perch gives no answer under the first.
const FLOORS: std::ops::RangeInclusive<u32> = 50..=99;

/// Names what a rule is asked of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Each {
    /// Each file, as a whole.
    File,
    /// Each method.
    Method,
    /// Each test.
    Test,
}

impl Each {
    /// Returns the word that a rule file spells this with.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::File => "file",
            Self::Method => "method",
            Self::Test => "test",
        }
    }
}

/// Holds one rule, as its file states it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rule {
    /// Its id, the item's `name`.
    pub id: String,
    /// The file that holds it, from the repository's root.
    pub file: String,
    /// The line of its `name`.
    pub line: u32,
    /// The glob of the paths it covers; every path when it states none.
    pub covers: Option<String>,
    /// The glob of the paths it spares, inside what it covers.
    pub spares: Option<String>,
    /// What it is asked of.
    pub each: Each,
    /// Whether a unit is sent with its whole file, `sees: file`.
    pub sees_file: bool,
    /// The document sent with each unit.
    pub context: Option<String>,
    /// Its floor, in percent: a unit fires past it.
    pub floor: u32,
    /// Whether its finding fails a run that enforces.
    pub gates: bool,
    /// The lines of its sentence.
    pub ensure: Vec<String>,
}

impl Rule {
    /// Returns whether the rule covers `path`, a path from the root.
    #[must_use]
    pub fn covers(&self, path: &str) -> bool {
        let inside = |glob: Option<&str>| glob.is_some_and(|glob| glob::matches(glob, path));
        (self.covers.is_none() || inside(self.covers.as_deref())) && !inside(self.spares.as_deref())
    }

    /// Returns the rule as perch is shown it for the one file at `path`: its
    /// `where` is that path alone, it states no floor, so that perch gives
    /// every answer, and it never gates, so that perch's exit says only
    /// whether it answered.
    #[must_use]
    pub fn shown(&self, path: &str) -> String {
        let mut text = format!(
            "- name: {}\n  where: {}\n  each: {}\n",
            self.id,
            scalar(path),
            self.each.word()
        );
        if self.sees_file {
            text.push_str("  sees: file\n");
        }
        if let Some(context) = &self.context {
            text.push_str("  context: ");
            text.push_str(&scalar(context));
            text.push('\n');
        }
        text.push_str("  gate: false\n  ensure: >-\n");
        for line in &self.ensure {
            text.push_str("    ");
            text.push_str(line);
            text.push('\n');
        }
        text
    }

    /// Returns the first sentence of the rule's `ensure`, on one line.
    #[must_use]
    pub fn sentence(&self) -> String {
        let flat = self.ensure.join(" ");
        let flat = flat.split_whitespace().collect::<Vec<_>>().join(" ");
        match flat.split_once(". ") {
            Some((first, _)) => format!("{first}."),
            None => flat,
        }
    }
}

/// A value as a YAML scalar in double quotes.
fn scalar(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

/// Holds what the rule files gave: the rules that read, and a finding for
/// each fault.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Read {
    /// Every rule that reads, in the order of the files' names.
    pub rules: Vec<Rule>,
    /// A finding for each fault of a rule file.
    pub faults: Vec<Finding>,
}

/// Reads every rule file of the repository at `root`: each `.yaml` file
/// directly under [`FOLDER`]. A second rule of one id is a fault, since
/// perch would keep the one it read last in silence.
#[must_use]
pub fn read(system: &dyn System, root: &Path) -> Read {
    let mut read = Read::default();
    for file in system.list(&root.join(FOLDER)) {
        let Some(name) = file.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if Path::new(name)
            .extension()
            .is_none_or(|extension| extension != "yaml")
        {
            continue;
        }
        let path = format!("{FOLDER}/{name}");
        let Ok(text) = system.read(&file) else {
            read.faults.push(Finding::new(
                LINT,
                &path,
                1,
                "The rule file cannot be read as text.",
                "Write it as UTF-8 text, a list of rules.",
            ));
            continue;
        };
        let (rules, faults) = parse(&path, &text);
        read.faults.extend(faults);
        for rule in rules {
            if let Some(first) = read.rules.iter().find(|other| other.id == rule.id) {
                read.faults.push(Finding::new(
                    LINT,
                    &rule.file,
                    rule.line,
                    &format!(
                        "The rule `{}` is stated a second time: `{}` states it at line {}.",
                        rule.id, first.file, first.line
                    ),
                    "Give the rule an id of its own, or remove one of the two.",
                ));
            } else {
                read.rules.push(rule);
            }
        }
    }
    read
}

/// Holds one key of an item as it is read.
struct Key {
    name: String,
    /// The value: one line, or the lines of a block.
    lines: Vec<String>,
    line: u32,
    block: bool,
}

/// Holds one item of a rule file as it is read: its line, and its keys.
struct Item {
    line: u32,
    keys: Vec<Key>,
}

/// What a fault of a rule file is made from: its line, what happened and
/// what to do.
type Fault<'a> = &'a mut dyn FnMut(u32, &str, &str);

/// Reads the rules of one file's `text`; `path` is the file, from the root.
/// Returns the rules that read, and a finding for each fault.
#[must_use]
pub fn parse(path: &str, text: &str) -> (Vec<Rule>, Vec<Finding>) {
    let mut faults = Vec::new();
    let mut fault = |line: u32, message: &str, fix: &str| {
        faults.push(Finding::new(LINT, path, line, message, fix));
    };
    let items = items(text, &mut fault);
    let rules = items
        .iter()
        .filter_map(|item| Stated::of(item, &mut fault).rule(path))
        .collect();
    (rules, faults)
}

/// Reads the items of a rule file's `text`, each with its keys as stated.
fn items(text: &str, fault: Fault<'_>) -> Vec<Item> {
    let mut items: Vec<Item> = Vec::new();
    let mut block = false;
    for (index, line) in text.lines().enumerate() {
        let number = u32::try_from(index + 1).unwrap_or(u32::MAX);
        let last = items.last_mut().and_then(|item| item.keys.last_mut());
        if let (true, Some(key)) = (block, last) {
            if line.trim().is_empty() {
                key.lines.push(String::new());
                continue;
            }
            if let Some(inner) = line.strip_prefix("    ") {
                key.lines.push(inner.trim_end().to_owned());
                continue;
            }
            block = false;
        }
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            continue;
        }
        let entry = match (line.strip_prefix("- "), line.strip_prefix("  ")) {
            (Some(entry), _) => {
                items.push(Item {
                    line: number,
                    keys: Vec::new(),
                });
                Some(entry)
            }
            (None, Some(entry)) if !entry.starts_with(' ') && !items.is_empty() => Some(entry),
            (None, Some(_) | None) => None,
        };
        let pair = entry.and_then(|entry| entry.split_once(':'));
        let (Some((name, value)), Some(item)) = (pair, items.last_mut()) else {
            fault(
                number,
                "The line is in no form that the tool reads of a rule file.",
                "Write a rule as `- name: <id>` at the margin, and each other key two spaces in, as `<key>: <value>`.",
            );
            continue;
        };
        let value = value.trim();
        block = matches!(value, ">" | ">-" | "|" | "|-");
        let lines = if block {
            Vec::new()
        } else {
            vec![unquoted(value).to_owned()]
        };
        item.keys.push(Key {
            name: name.trim().to_owned(),
            lines,
            line: number,
            block,
        });
    }
    items
}

/// A value without the quotes around it.
fn unquoted(value: &str) -> &str {
    ['"', '\'']
        .iter()
        .find_map(|quote| value.strip_prefix(*quote)?.strip_suffix(*quote))
        .unwrap_or(value)
}

/// Holds one item while its keys are judged: whether each read so far.
struct Stated<'a, 'f> {
    item: &'a Item,
    /// The rule's name for a message.
    named: String,
    fault: Fault<'f>,
    sound: bool,
}

impl<'a, 'f> Stated<'a, 'f> {
    /// Returns the item, with a fault for each key that is not read, is
    /// stated a second time, or is a block where it must be one line.
    fn of(item: &'a Item, fault: Fault<'f>) -> Self {
        let named = item
            .keys
            .iter()
            .find(|key| key.name == "name")
            .and_then(|key| key.lines.first().cloned())
            .unwrap_or_else(|| "<no name>".to_owned());
        let mut stated = Self {
            item,
            named,
            fault,
            sound: true,
        };
        for (index, key) in item.keys.iter().enumerate() {
            let name = &key.name;
            let again = item
                .keys
                .iter()
                .take(index)
                .any(|other| other.name == *name);
            if !KEYS.contains(&name.as_str()) {
                let message = format!("has a key `{name}`, which the tool does not read");
                let fix = format!("Remove it, or spell it as one of {}.", quoted(&KEYS));
                stated.refuse(key.line, &message, &fix);
            } else if again {
                let message = format!("states `{name}` a second time");
                stated.refuse(key.line, &message, "Remove one of the two.");
            } else if name != "ensure" && key.block {
                let message = format!("states `{name}` as a block");
                stated.refuse(key.line, &message, "Write its value on the key's own line.");
            }
        }
        stated
    }

    /// Makes a fault of this item: `said` follows the rule's name.
    fn refuse(&mut self, line: u32, said: &str, fix: &str) {
        self.sound = false;
        (self.fault)(line, &format!("The rule `{}` {said}.", self.named), fix);
    }

    /// The key `name` of the item, as first stated.
    fn key(&self, name: &str) -> Option<&'a Key> {
        self.item.keys.iter().find(|key| key.name == name)
    }

    /// The one line of the key `name`, when it `fits`; a value that does
    /// not is a fault that says what is `wanted`.
    fn one(&mut self, name: &str, wanted: &str, fits: &dyn Fn(&str) -> bool) -> Option<String> {
        let key = self.key(name)?;
        let text = key.lines.first()?;
        if fits(text) {
            return Some(text.clone());
        }
        let said = format!("states `{name}` as `{text}`, which is not {wanted}");
        self.refuse(key.line, &said, &format!("Set `{name}` to {wanted}."));
        None
    }

    /// The rule that the item states, when every key of it reads.
    fn rule(mut self, path: &str) -> Option<Rule> {
        let word = |text: &str| {
            !text.is_empty()
                && text
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || ['-', '.', '_'].contains(&c))
        };
        let among = |words: &'static [&str]| move |text: &str| words.contains(&text);
        let a_glob = "a glob of `*`, `**`, `?` and `{a,b}`, the forms that the tool reads";
        let id = self.one(
            "name",
            "an id of letters, digits, `-`, `.` and `_`, and other than `semantic`, the id of the command's own findings",
            &|text| word(text) && text != LINT,
        );
        let covers = self.one("where", a_glob, &|text| {
            glob::reads(text) && !text.starts_with("callers of ") && !text.starts_with("mentions ")
        });
        let spares = self.one("except", a_glob, &glob::reads);
        let each = self.one(
            "each",
            "`file`, `method` or `test`",
            &among(&["file", "method", "test"]),
        );
        let sees = self.one(
            "sees",
            "`file`: the tool shows perch one file at a time, so a rule sees nothing past its unit's file",
            &among(&["file"]),
        );
        let context = self.one("context", "a path or a file's name", &|text| {
            !text.is_empty() && !text.starts_with('/') && !text.contains("..")
        });
        let floor = self.one("min", "a whole number from 50 to 99", &|text| {
            text.parse().is_ok_and(|floor: u32| FLOORS.contains(&floor))
        });
        let gates = self.one("gate", "`true` or `false`", &among(&["true", "false"]));
        let ensure: Vec<String> = self.key("ensure").map_or_else(Vec::new, |key| {
            let kept = key.lines.iter().rev().skip_while(|line| line.is_empty());
            key.lines.iter().take(kept.count()).cloned().collect()
        });
        for (name, missing) in [
            ("name", self.key("name").is_none()),
            ("min", self.key("min").is_none()),
            ("gate", self.key("gate").is_none()),
            ("ensure", ensure.iter().all(String::is_empty)),
        ] {
            if missing {
                let fix = format!(
                    "Add `{name}` to the rule: a rule states `name`, `min`, `gate` and `ensure`."
                );
                self.refuse(self.item.line, &format!("states no `{name}`"), &fix);
            }
        }
        let each = match each.as_deref() {
            Some("method") => Each::Method,
            Some("test") => Each::Test,
            Some(_) | None => Each::File,
        };
        if !self.sound {
            return None;
        }
        Some(Rule {
            id: id?,
            file: path.to_owned(),
            line: self.item.line,
            covers,
            spares,
            each,
            sees_file: sees.is_some(),
            context,
            floor: floor?.parse().ok()?,
            gates: gates? == "true",
            ensure,
        })
    }
}

#[cfg(test)]
mod tests;
