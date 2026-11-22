// SPDX-License-Identifier: MIT OR Apache-2.0
//! What ast-grep printed, read once for every part: each match of a rule,
//! by the file it is in.

use std::collections::BTreeMap;

use serde_json::Value;

/// Holds one match of a rule: where it is, and what its rule names of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Match {
    /// The rule's id, `<language>-<fact>`.
    pub rule: String,
    /// The byte where the match starts.
    pub start: u64,
    /// The byte where it ends.
    pub end: u64,
    /// Its first line, counted from 1.
    pub line: u32,
    /// The text of what the rule calls `$NAME`; empty when it names none.
    pub name: String,
    /// Where what the rule calls `$ITEM` starts and ends, in bytes.
    pub item: Option<(u64, u64)>,
    /// Where what the rule calls `$VALUE` starts and ends, in bytes.
    pub value: Option<(u64, u64)>,
}

impl Match {
    /// Returns whether this match holds the bytes from `start` to `end`.
    #[must_use]
    pub const fn holds(&self, start: u64, end: u64) -> bool {
        self.start <= start && end <= self.end
    }

    /// Returns whether this match is of the rule `<language>-<fact>`, in
    /// any language.
    #[must_use]
    pub fn is(&self, fact: &str) -> bool {
        self.rule
            .split_once('-')
            .is_some_and(|(_, own)| own == fact)
    }
}

/// Returns the matches of each file that `ast-grep scan --json=stream`
/// answered for, by the file as ast-grep printed it, in the order printed.
/// A file that is not here was not read: none of its text matched the rule
/// `file` of its language.
#[must_use]
pub fn read(stdout: &str) -> BTreeMap<String, Vec<Match>> {
    let mut files: BTreeMap<String, Vec<Match>> = BTreeMap::new();
    // A line of the stream that is not JSON is ast-grep's own text, and no match.
    for found in stdout
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
    {
        if let Some((file, found)) = matched(&found) {
            files.entry(file).or_default().push(found);
        }
    }
    files.retain(|_, matches| matches.iter().any(|found| found.is("file")));
    files
}

/// Reads one match, with the file it is in.
fn matched(found: &Value) -> Option<(String, Match)> {
    let at = |path: &[&str]| path.iter().try_fold(found, |value, key| value.get(key));
    let text = |path: &[&str]| at(path).and_then(Value::as_str).map(str::to_owned);
    let number = |path: &[&str]| at(path).and_then(Value::as_u64);
    let place = |name: &str| {
        let at = |key| number(&["metaVariables", "single", name, "range", "byteOffset", key]);
        at("start").zip(at("end"))
    };
    let line = number(&["range", "start", "line"])?;
    Some((
        text(&["file"])?,
        Match {
            rule: text(&["ruleId"])?,
            start: number(&["range", "byteOffset", "start"])?,
            end: number(&["range", "byteOffset", "end"])?,
            // ast-grep counts lines from 0.
            line: u32::try_from(line + 1).unwrap_or(u32::MAX),
            name: text(&["metaVariables", "single", "NAME", "text"]).unwrap_or_default(),
            item: place("ITEM"),
            value: place("VALUE"),
        },
    ))
}
