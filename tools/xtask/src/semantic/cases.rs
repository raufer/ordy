// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads the labelled cases: `[[case]]` items of `.perch/rules/cases.toml`,
//! beside the rules that they measure.
//!
//! A case states four things, each a string: `rule`, the rule's id;
//! `target`, a file from the root, with `::` and a unit's name after it for
//! a rule of methods or of tests; `expect`, `fire` or `quiet`; and `why`,
//! what makes the target a case. A case of another form is a finding of
//! [`LINT`] at its line, and is not asked.
//!
//! A target need not be a file of the tree. A `[[planted]]` item states a
//! `path` and a `text`: a case whose target is that path is asked of that
//! text, so that an offender is data beside its rule, and no file that a
//! compiler or a lint would read.
//!
//! A planted `path` and the file of a case's `target` are written into a
//! view, so each is held to what a view may hold beside its own files
//! ([`rules::open`]): a path inside the tree, outside `.git/` and
//! `.perch/`, and no file of perch's or git's own settings. Any other is a
//! finding at its line, and is not asked. What a case names is then held
//! against the rules and the tree ([`held`]).

pub mod held;

use toml::Spanned;
use toml::de::{DeTable, DeValue};

use crate::finding::Finding;
use crate::map::table::line_of;
use crate::semantic::{LINT, rules};
use crate::stages::quoted;

/// The file of the cases, from the repository's root.
pub const PATH: &str = ".perch/rules/cases.toml";

/// The keys of a case.
const KEYS: [&str; 4] = ["rule", "target", "expect", "why"];

/// The keys of a planted text.
const PLANTED: [&str; 2] = ["path", "text"];

/// What a path that a view may not hold is told.
const HELD: &str = "which is not a path inside the tree, outside `.git/` and `.perch/`, and no `perch.yaml` or `.gitattributes`.";

/// Names what a case expects of its rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Expect {
    /// The rule fires on the target.
    Fire,
    /// The rule stays quiet on the target.
    Quiet,
}

impl Expect {
    /// Returns the verb for what is expected, as a sentence uses it.
    #[must_use]
    pub const fn verb(self) -> &'static str {
        match self {
            Self::Fire => "fire",
            Self::Quiet => "stay quiet",
        }
    }
}

/// Holds one labelled case.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Case {
    /// The id of the rule it measures.
    pub rule: String,
    /// The target's file, from the repository's root.
    pub path: String,
    /// The target's unit in that file; none for a whole file.
    pub unit: Option<String>,
    /// What the rule should do there.
    pub expect: Expect,
    /// What makes the target a case.
    pub why: String,
    /// The line of the case in [`PATH`].
    pub line: u32,
}

impl Case {
    /// Returns the target as the case states it.
    #[must_use]
    pub fn target(&self) -> String {
        match &self.unit {
            Some(unit) => format!("{}::{unit}", self.path),
            None => self.path.clone(),
        }
    }

    /// Returns a finding at this case's line, for a case that cannot be
    /// asked.
    #[must_use]
    pub fn fault(&self, message: &str) -> Finding {
        Finding::new(
            LINT,
            PATH,
            self.line,
            message,
            "Correct the case's `rule` or its `target`, so that the rule reads the target.",
        )
    }
}

/// Holds one planted text: what a case is asked of where its target is no
/// file of the tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Planted {
    /// The path that cases name, from the repository's root.
    pub path: String,
    /// The text that stands at that path.
    pub text: String,
    /// The line of the planted text in [`PATH`].
    pub line: u32,
}

/// Holds what the file of the cases gave.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cases {
    /// Every case that reads, in the file's order.
    pub cases: Vec<Case>,
    /// Every planted text that reads.
    pub planted: Vec<Planted>,
    /// A finding for each fault of the file.
    pub faults: Vec<Finding>,
}

/// Reads the cases and the planted texts of the file's `text`; an empty
/// file holds none.
#[must_use]
pub fn parse(text: &str) -> Cases {
    let line = |start: usize| line_of(text, start);
    let form = format!(
        "Write each case as `[[case]]` with {}, and each planted text as `[[planted]]` with {}, each a string.",
        quoted(&KEYS),
        quoted(&PLANTED)
    );
    let fault = |start: usize, message: &str| Finding::new(LINT, PATH, line(start), message, &form);
    let mut read = Cases::default();
    let Ok(document) = DeTable::parse(text) else {
        let message = "The file of the cases is not TOML that can be read.";
        read.faults.push(fault(0, message));
        return read;
    };
    for (key, value) in document.get_ref() {
        let name: &str = key.get_ref();
        let (DeValue::Array(items), "case" | "planted") = (value.get_ref(), name) else {
            let message = format!(
                "The file holds `{name}`, which is neither a list of cases nor a list of planted texts."
            );
            read.faults.push(fault(key.span().start, &message));
            continue;
        };
        for item in items {
            let start = item.span().start;
            let faulty = if name == "case" {
                case(item, line(start)).map(|case| read.cases.push(case))
            } else {
                planted(item, line(start)).map(|planted| read.planted.push(planted))
            };
            if let Err(message) = faulty {
                read.faults.push(fault(start, &message));
            }
        }
    }
    read
}

/// The string at each of `keys` of the table `item`, in their order, or
/// what is wrong with it; `what` names the item in a message.
fn strings(item: &Spanned<DeValue<'_>>, what: &str, keys: &[&str]) -> Result<Vec<String>, String> {
    let DeValue::Table(row) = item.get_ref() else {
        return Err(format!("A {what} is not a table."));
    };
    let unknown = row
        .keys()
        .map(|key| key.get_ref().as_ref())
        .find(|key: &&str| !keys.contains(key));
    if let Some(key) = unknown {
        return Err(format!(
            "A {what} has a key `{key}`, which the tool does not read."
        ));
    }
    keys.iter()
        .map(|key| match row.get(*key).map(Spanned::get_ref) {
            Some(DeValue::String(value)) if !value.trim().is_empty() => {
                Ok(value.as_ref().to_owned())
            }
            Some(_) | None => Err(format!("A {what} states no `{key}` as a string.")),
        })
        .collect()
}

/// The planted text that one item states, or what is wrong with it.
fn planted(item: &Spanned<DeValue<'_>>, line: u32) -> Result<Planted, String> {
    let mut stated = strings(item, "planted text", &PLANTED)?.into_iter();
    let (Some(path), Some(text)) = (stated.next(), stated.next()) else {
        return Err("A planted text states no `path` and `text`.".to_owned());
    };
    if !rules::open(&path) {
        return Err(format!("A planted text states `path` as `{path}`, {HELD}"));
    }
    Ok(Planted { path, text, line })
}

/// The case that one item states, or what is wrong with it.
fn case(item: &Spanned<DeValue<'_>>, line: u32) -> Result<Case, String> {
    let mut stated = strings(item, "case", &KEYS)?.into_iter();
    let (Some(rule), Some(target), Some(expect), Some(why)) =
        (stated.next(), stated.next(), stated.next(), stated.next())
    else {
        return Err("A case states no `rule`, `target`, `expect` and `why`.".to_owned());
    };
    let expect = match expect.as_str() {
        "fire" => Expect::Fire,
        "quiet" => Expect::Quiet,
        other => {
            return Err(format!(
                "A case states `expect` as `{other}`, which is neither `fire` nor `quiet`."
            ));
        }
    };
    let (path, unit) = match target.split_once("::") {
        Some((path, unit)) => (path.to_owned(), Some(unit.to_owned())),
        None => (target, None),
    };
    if !rules::open(&path) {
        return Err(format!(
            "A case states the file of its `target` as `{path}`, {HELD}"
        ));
    }
    Ok(Case {
        rule,
        path,
        unit,
        expect,
        why,
        line,
    })
}

#[cfg(test)]
mod tests;
