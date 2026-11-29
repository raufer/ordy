// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads the rules: each item of each `.yaml` file directly under
//! `.perch/rules/`.
//!
//! A rule file is YAML, a list of rules, and a parser of YAML reads it, so
//! that a value is what perch itself reads: a comment after a value is no
//! part of it, a quoted or a folded text is its text. What is this
//! repository's own is read here, from the parsed items:
//!
//! - the keys: `name`, `where` and `except` (globs that [`glob`] reads),
//!   `each` (`file`, `method` or `test`), `sees` (`file`), `context` (a
//!   document sent with each unit: a path from the root, or a file's name,
//!   for the nearest file of that name above the unit), `min` (the floor,
//!   in percent), `gate` and `ensure` (the sentence);
//! - what must be stated: `name`, `min`, `gate` and `ensure`, so that
//!   nothing gates, and nothing takes perch's own floor, by leaving a key
//!   out;
//! - a rule file is flat: a rule or a value taken from an anchor, and a
//!   merge key, are refused;
//! - a document is never a file that git or perch reads as its own in a
//!   view ([`open`]).
//!
//! What a rule states is then held against the tree ([`standing`]): its
//! document is there, a rule over a part's language reads a hub that states
//! one, and its `where` covers a tracked file. [`whole`] reads the rules and
//! their cases together, for the command and for the stage
//! `semantic-files`.
//!
//! Each fault is a finding of [`OWN`] at its line. A fault anywhere in an
//! item makes the item unsound, and a file that is not YAML holds no item:
//! an unsound rule is put to nothing. [`files`] says which files of the
//! tree hold rules, and which hold rules that perch would read and this
//! reader does not.
//!
//! A rule of methods or of tests covers Rust and Python files alone: perch
//! is installed with the parsers of those two
//! ([`LANGUAGES`](super::package::LANGUAGES)), and reads no unit of a file
//! in another language, in silence.

pub mod files;
pub mod standing;
pub mod whole;

pub use files::read;

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{Value, json};
use serde_saphyr::{MergeKeyPolicy, Spanned};

use crate::finding::Finding;
use crate::semantic::{OWN, glob};
use crate::stages::quoted;

/// The folder of the rule files, from the repository's root.
pub const FOLDER: &str = ".perch/rules";

/// The keys of a rule that this reader reads.
pub const KEYS: [&str; 9] = [
    "name", "where", "except", "each", "sees", "context", "min", "gate", "ensure",
];

/// The floors that a rule may state: perch gives no answer under the first.
const FLOORS: std::ops::RangeInclusive<u64> = 50..=99;

/// The names that no document has: the files that perch and git read as
/// their own settings wherever a view holds them.
const SETTINGS_FILES: [&str; 2] = ["perch.yaml", ".gitattributes"];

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
    /// The line of its item.
    pub line: u32,
    /// The line of its `where`; of its item when it states none.
    pub where_line: u32,
    /// The line of its `context`; of its item when it states none.
    pub context_line: u32,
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
    /// Its sentence, as the parser read it.
    pub ensure: String,
}

impl Rule {
    /// Returns whether the rule covers `path`, a path from the root: the
    /// path is inside its `where` and outside its `except`, and, for a rule
    /// of methods or of tests, is a Rust or a Python file.
    #[must_use]
    pub fn covers(&self, path: &str) -> bool {
        let inside = |glob: Option<&str>| glob.is_some_and(|glob| glob::matches(glob, path));
        let read = self.each == Each::File
            || Path::new(path)
                .extension()
                .is_some_and(|extension| extension == "rs" || extension == "py");
        read && (self.covers.is_none() || inside(self.covers.as_deref()))
            && !inside(self.spares.as_deref())
    }

    /// Returns the rule as perch is shown it for the one file at `path`: its
    /// `where` is that path alone, it states no floor, so that perch gives
    /// every answer, and it never gates, so that perch's exit says only
    /// whether it answered. The keys are given in the order of their names,
    /// so that the text written is one whichever map the build gives.
    #[must_use]
    pub fn shown(&self, path: &str) -> Value {
        let mut shown = serde_json::Map::new();
        if let Some(context) = &self.context {
            shown.insert("context".to_owned(), json!(context));
        }
        shown.insert("each".to_owned(), json!(self.each.word()));
        shown.insert("ensure".to_owned(), json!(self.ensure));
        shown.insert("gate".to_owned(), json!(false));
        shown.insert("name".to_owned(), json!(self.id));
        if self.sees_file {
            shown.insert("sees".to_owned(), json!("file"));
        }
        shown.insert("where".to_owned(), json!(path));
        Value::Object(shown)
    }

    /// Returns the first sentence of the rule's `ensure`, on one line.
    #[must_use]
    pub fn sentence(&self) -> String {
        let flat = self.ensure.split_whitespace().collect::<Vec<_>>().join(" ");
        match flat.split_once(". ") {
            Some((first, _)) => format!("{first}."),
            None => flat,
        }
    }
}

/// Holds what the rule files gave: the rules that read, and a finding for
/// each fault.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Read {
    /// Every rule that reads, in the order of the files' names.
    pub rules: Vec<Rule>,
    /// A finding for each fault of a rule file.
    pub faults: Vec<Finding>,
    /// The name of each item that states one and is no rule here: one with
    /// a fault, and a second of one id.
    pub unsound: Vec<String>,
    /// Whether a rule file did not read as a list: the rules that it states
    /// are then not known.
    pub unread: bool,
}

/// One item of a rule file, as the parser gives it: each key with its
/// value and where the value stands.
type Item = BTreeMap<String, Spanned<Value>>;

/// The line of a place that the parser names.
fn line(at: u64) -> u32 {
    u32::try_from(at).unwrap_or(u32::MAX).max(1)
}

/// Where the parser of YAML refuses a text, and why: the line that it names,
/// the first where it names none, and its own sentence, without the place,
/// which the parser writes after its sentence or before it and a finding
/// carries as its line, and without the parser's advice to a caller, which
/// names its own options and functions.
fn refused(error: &serde_saphyr::Error) -> (u32, String) {
    let at = error.location().map_or(1, |place| line(place.line()));
    let said = error.to_string();
    let said = said.lines().next().unwrap_or_default();
    let why = said.rsplit_once(" at line ").map_or(said, |(why, _)| why);
    // The place that the parser writes before its sentence, as in
    // `error: line 3 column 1: `, goes as the one after it does.
    let placed = |place: &str| place.chars().all(|c| c == ' ' || c.is_ascii_alphanumeric());
    let why = why
        .strip_prefix("error: line ")
        .and_then(|rest| rest.split_once(": "))
        .filter(|(place, _)| placed(place))
        .map_or(why, |(_, said)| said);
    let why = why.split_once(", set ").map_or(why, |(why, _)| why);
    let why = why.split_once("; use ").map_or(why, |(why, _)| why);
    (at, why.to_owned())
}

/// Reads the rules of one file's `text`; `path` is the file, from the root.
/// Returns the rules that read, and a finding for each fault.
#[must_use]
pub fn parse(path: &str, text: &str) -> (Vec<Rule>, Vec<Finding>) {
    let options = serde_saphyr::options! {
        strict_booleans: true,
        // A text in quotes that goes on less deep than its key, or after a
        // tab, is refused, which the parser otherwise reads.
        strict_indentation: true,
        merge_keys: MergeKeyPolicy::AsOrdinary,
        with_snippet: false,
    };
    let items = match serde_saphyr::from_str_with_options::<Option<Vec<Spanned<Item>>>>(
        text, options,
    ) {
        Ok(items) => items.unwrap_or_default(),
        Err(error) => {
            let (at, why) = refused(&error);
            return (
                Vec::new(),
                vec![Finding::new(
                    OWN,
                    path,
                    at,
                    &format!(
                        "The file is not YAML that reads as a list of rules, so it holds none: {why}."
                    ),
                    "Write a list of rules, each key of a rule stated once; `cargo xtask semantic` reads the file as perch does.",
                )],
            );
        }
    };
    let mut faults = Vec::new();
    let mut fault = |at: u32, message: &str, fix: &str| {
        faults.push(Finding::new(OWN, path, at, message, fix));
    };
    let rules = items
        .iter()
        .filter_map(|item| Stated::of(item, &mut fault).rule(path))
        .collect();
    (rules, faults)
}

/// Returns the name of each item of a rule file's `text` that states one as
/// a text, in the file's order; none for a file that is not a list of maps.
#[must_use]
pub fn names(text: &str) -> Vec<String> {
    let items = serde_saphyr::from_str_with_options::<Option<Vec<BTreeMap<String, Value>>>>(
        text,
        serde_saphyr::options! { strict_indentation: true },
    );
    let named = |item: &BTreeMap<String, Value>| item.get("name")?.as_str().map(str::to_owned);
    (items.ok().flatten().iter().flatten())
        .filter_map(named)
        .collect()
}

/// What a fault of a rule file is made from: its line, what happened and
/// what to do.
type Fault<'a> = &'a mut dyn FnMut(u32, &str, &str);

/// Holds one item while its keys are judged: whether each read so far.
struct Stated<'a, 'f> {
    item: &'a Spanned<Item>,
    /// The rule's name for a message.
    named: String,
    fault: Fault<'f>,
    sound: bool,
}

impl<'a, 'f> Stated<'a, 'f> {
    /// Returns the item, with a fault for each key that is not read, and
    /// for each value that is taken from an anchor.
    fn of(item: &'a Spanned<Item>, fault: Fault<'f>) -> Self {
        let named = item
            .value
            .get("name")
            .and_then(|name| name.value.as_str())
            .map_or_else(|| "<no name>".to_owned(), str::to_owned);
        let mut stated = Self {
            item,
            named,
            fault,
            sound: true,
        };
        let flat = "Write each key and its value where the rule stands.";
        if item.referenced != item.defined {
            let at = line(item.referenced.line());
            stated.refuse(at, "is taken from an anchor, and a rule file is flat", flat);
            return stated;
        }
        for (key, value) in &item.value {
            let at = line(value.referenced.line());
            if key == "<<" {
                let said = "merges another map with `<<`, and a rule file is flat";
                stated.refuse(at, said, flat);
            } else if !KEYS.contains(&key.as_str()) {
                let said = format!("has a key `{key}`, which the tool does not read");
                let fix = format!("Remove it, or spell it as one of {}.", quoted(&KEYS));
                stated.refuse(at, &said, &fix);
            } else if value.referenced != value.defined {
                let said = format!("takes `{key}` from an anchor, and a rule file is flat");
                stated.refuse(at, &said, flat);
            }
        }
        stated
    }

    /// Makes a fault of this item: `said` follows the rule's name.
    fn refuse(&mut self, at: u32, said: &str, fix: &str) {
        self.sound = false;
        (self.fault)(at, &format!("The rule `{}` {said}.", self.named), fix);
    }

    /// The value of the key `name`, when it `fits`, as its text; a value
    /// that does not is a fault that says what is `wanted`. A text is given
    /// as it is, and any other value as YAML's flow form writes it; in a
    /// fault, a text where a number or a truth is wanted is shown in its
    /// quotes, so that `"70"` is not read as `70`.
    fn one(&mut self, name: &str, wanted: &str, fits: &dyn Fn(&Value) -> bool) -> Option<String> {
        let stated = self.item.value.get(name)?;
        let flow = stated.value.to_string();
        let text = stated.value.as_str().map(str::to_owned);
        if fits(&stated.value) {
            return Some(text.unwrap_or(flow));
        }
        let shown = match text {
            Some(text) if !["min", "gate"].contains(&name) => text,
            Some(_) | None => flow,
        };
        let said = format!("states `{name}` as `{shown}`, which is not {wanted}");
        let at = line(stated.referenced.line());
        self.refuse(at, &said, &format!("Set `{name}` to {wanted}."));
        None
    }

    /// The text of the key `name`, when it is a text that `fits`; any other
    /// value is a fault that says what is `wanted`.
    fn text(&mut self, name: &str, wanted: &str, fits: &dyn Fn(&str) -> bool) -> Option<String> {
        self.one(name, wanted, &|value| value.as_str().is_some_and(fits))
    }

    /// The rule that the item states, when every key of it reads.
    fn rule(mut self, path: &str) -> Option<Rule> {
        let a_glob = "a glob of `*`, `**`, `?` and `{a,b}`, the forms that the tool reads";
        let id = self.text(
            "name",
            "an id of letters, digits, `-`, `.` and `_`, and other than `semantic`, the id of the command's own findings",
            &|text| word(text) && text != OWN,
        );
        let covers = self.text("where", a_glob, &covering);
        let spares = self.text("except", a_glob, &glob::reads);
        let each = self.text("each", "`file`, `method` or `test`", &|text| {
            ["file", "method", "test"].contains(&text)
        });
        let sees = self.text(
            "sees",
            "`file`: the tool shows perch one file at a time, so a rule sees nothing past its unit's file",
            &|text| text == "file",
        );
        let context = self.text(
            "context",
            "a path or a file's name, in the tree, outside `.git/` and `.perch/`, and no `perch.yaml` or `.gitattributes`",
            &open,
        );
        let floor = self.one("min", "a whole number from 50 to 99", &|value| {
            value.as_u64().is_some_and(|floor| FLOORS.contains(&floor))
        });
        let gates = self.one("gate", "`true` or `false`", &Value::is_boolean);
        let ensure = self.text("ensure", "a sentence", &|text| !text.trim().is_empty());
        for name in ["name", "min", "gate", "ensure"] {
            if !self.item.value.contains_key(name) {
                let fix = format!(
                    "Add `{name}` to the rule: a rule states `name`, `min`, `gate` and `ensure`."
                );
                let at = line(self.item.referenced.line());
                self.refuse(at, &format!("states no `{name}`"), &fix);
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
        let at = line(self.item.referenced.line());
        let stands = |key: &str| {
            let stated = self.item.value.get(key);
            stated.map_or(at, |value| line(value.referenced.line()))
        };
        Some(Rule {
            id: id?,
            file: path.to_owned(),
            line: at,
            where_line: stands("where"),
            context_line: stands("context"),
            covers,
            spares,
            each,
            sees_file: sees.is_some(),
            context,
            floor: floor?.parse().ok()?,
            gates: gates? == "true",
            ensure: ensure?.trim().to_owned(),
        })
    }
}

/// Whether `text` reads as a rule's id.
fn word(text: &str) -> bool {
    !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || ['-', '.', '_'].contains(&c))
}

/// Whether `text` reads as a `where`: a glob, and neither of perch's two
/// forms that choose by the call graph.
fn covering(text: &str) -> bool {
    glob::reads(text) && !text.starts_with("callers of ") && !text.starts_with("mentions ")
}

/// Returns whether `text` names a path that a view may hold beside its own
/// files, as a rule's document, a planted text or a case's file: a path
/// that stays in the tree, written with `/` and from no root or drive,
/// with no part `.git`, outside `.perch/`, and not named `perch.yaml` or
/// `.gitattributes`. A view is a repository that perch reads, so a file at
/// such a place would be read as the view's own settings. The names are
/// held in any spelling of capitals, since a file system may take two
/// spellings for one name.
#[must_use]
pub fn open(text: &str) -> bool {
    let parts: Vec<&str> = text.split('/').collect();
    let named = |part: &str, name: &str| part.eq_ignore_ascii_case(name);
    !text.contains('\\')
        && !(parts.iter()).any(|part| part.is_empty() || *part == ".." || named(part, ".git"))
        && !(parts.first()).is_some_and(|first| first.contains(':') || named(first, ".perch"))
        && !(parts.last()).is_some_and(|last| SETTINGS_FILES.iter().any(|own| named(last, own)))
}

#[cfg(test)]
mod tests;
