// SPDX-License-Identifier: MIT OR Apache-2.0
//! What `TEST-016` knows of the tests in a file: each test's name, its line,
//! how many oracles it holds and the skips it stands under; and each `mod`
//! that the file declares in another file. The facts come from ast-grep, the
//! tree's one reader of syntax, run with the rules of
//! [`crate::known::rules`] over a copy of the base's and of the change's
//! text of each file.
//!
//! - **A test** is a Rust function under an attribute `#[test]` or
//!   `#[<path>::test]`, with or without arguments, which may span lines,
//!   that stands in the file itself or in a `mod` with a body: the compiler
//!   collects no test from a function's body or from any other block, so one
//!   moved there is removed. Its name is the `mod`s around it and its own
//!   name, joined with `::`.
//! - **An oracle** is what a test asserts with: an `assert!`, `assert_eq!`,
//!   `assert_ne!` or `assert_matches!` (or its `debug_` form), named alone or
//!   by its path, with or without a leading `::`, in its body;
//!   `#[should_panic]`; and its `expected`, when that is not the empty text.
//! - **A skip** is an attribute `#[ignore]`, `#[cfg(…)]` other than
//!   `#[cfg(test)]`, or `#[cfg_attr(…)]` that holds `ignore` or `cfg`. It
//!   stands on what follows it, an item or a statement; as an inner
//!   attribute (`#![…]`), on the function, the `mod` or the file around it.
//!   A test is skipped by each skip that stands on it or on a `mod` that
//!   holds it, and each is known by its text, as the file itself spells it,
//!   an `ignore` without its reason: a test under a skip whose text the base
//!   does not hold is skipped by the change, and one that loses a skip, or
//!   whose `ignore` gains a reason, is not.
//! - **A guard** is a skip that stands inside a test, on an oracle's own
//!   statement or on a block, a `let` or an item around the oracle: the
//!   oracle is counted with the text of its guards. A test whose oracle the
//!   change puts under a guard, or under another, promises less, as one
//!   that loses the oracle does; one whose oracle loses its guard does not.
//! - **A declared `mod`** is `mod <name>;` in the file itself: the tests of
//!   the file it names are compiled only while it stands there and under no
//!   skip. `crate::known::declared` says which file that is. One that stands
//!   anywhere else, in a `mod` with a body or in a function's body, is
//!   nested: it is not followed, and it stands for no line of the file.
//! - **An attribute** is read by its syntax, not its text: its own name, or a
//!   name among the arguments of `cfg_attr`, and `expected` among the
//!   arguments of `should_panic`. So each is read on one line or several,
//!   with a reason or not, and under `cfg_attr` with any number of arguments;
//!   and a name inside a string, a comment or a longer word is none.
//!
//! **What a reader of syntax does not see,** and `TEST-016` therefore does
//! not hold:
//!
//! - an assertion made weaker while their count stays; a `return`, a
//!   condition or a loop that keeps an assertion from running, `cfg!` among
//!   them; and an assertion that a function called by the test makes;
//! - an assertion written among another macro's arguments, which are not
//!   parsed;
//! - an assertion under a `cfg` on a match arm or on a closure, where
//!   ast-grep gives nothing that holds the assertion as what the `cfg`
//!   stands on;
//! - a test under an attribute of another name, as `#[rstest]`, a test or a
//!   `mod` that a macro writes, and a file that `include!` reads;
//! - a doc test;
//! - a `cfg` whose condition is made false elsewhere, as by a feature;
//! - what a manifest decides: a test target that it names or stops naming, a
//!   root that it places elsewhere, a target whose tests it turns on or off,
//!   a crate that the workspace stops naming;
//! - the tests of a file that a nested `mod` declares, whose file lies
//!   deeper, and a `#[path]` that a `cfg_attr` gives;
//! - a skip in a file that does not parse, where it stands on what ast-grep
//!   could not read: such a file is compared as far as it is read;
//! - a file that the change does not touch: `crate::known::declared` says
//!   what follows where such a file declares another;
//! - a test in a file that is not Rust.

use std::collections::BTreeMap;

use serde_json::Value;

/// Holds what one test promises.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Test {
    /// Its name in its file: the `mod`s around it and its own name, joined
    /// with `::`.
    pub name: String,
    /// The line of its `fn`, counted from 1.
    pub line: u32,
    /// How many oracles it holds.
    pub oracles: usize,
    /// The text of each skip it stands under, sorted, each once.
    pub skips: Vec<String>,
    /// The guards of each oracle that stands under any, as one text, sorted:
    /// one for each such oracle.
    pub guards: Vec<String>,
}

/// Holds one `mod <name>;` of a file: a `mod` that lives in another file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Declared {
    /// Its name.
    pub name: String,
    /// Its line, counted from 1.
    pub line: u32,
    /// Whether it stands anywhere but in the file itself: in a `mod` with a
    /// body, or in a function's body.
    pub nested: bool,
    /// What its `#[path]` names, when it has one.
    pub path: Option<String>,
    /// The text of each skip it stands under, sorted, each once.
    pub skips: Vec<String>,
}

/// Holds the facts of one file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Facts {
    /// Its tests, in the order of their lines.
    pub tests: Vec<Test>,
    /// The `mod`s it declares in other files, in the order of their lines.
    pub declared: Vec<Declared>,
}

/// One match of a rule.
#[derive(Clone, Debug)]
struct Match {
    rule: String,
    start: u64,
    end: u64,
    line: u32,
    name: String,
    item: Option<(u64, u64)>,
    value: Option<(u64, u64)>,
}

impl Match {
    fn holds(&self, start: u64, end: u64) -> bool {
        self.start <= start && end <= self.end
    }

    fn is(&self, fact: &str) -> bool {
        self.rule
            .split_once('-')
            .is_some_and(|(_, own)| own == fact)
    }
}

/// Returns the facts of each file that `ast-grep scan --json=stream` answered
/// for, by the file as ast-grep printed it. A file that is not here was not
/// read: none of its text matched `rust-file`, or `sources` does not hold it.
///
/// `sources` holds the text of each file as the tree spells it, by the file
/// as ast-grep was given it. ast-grep says where a skip and a path are, and
/// what they say is read from that text, at that place: the copy that
/// ast-grep reads holds the same bytes but for some words spelt otherwise.
#[must_use]
pub fn read(stdout: &str, sources: &BTreeMap<String, &str>) -> BTreeMap<String, Facts> {
    let mut files: BTreeMap<String, Vec<Match>> = BTreeMap::new();
    for found in stdout
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
    {
        if let Some((file, found)) = matched(&found) {
            files.entry(file).or_default().push(found);
        }
    }
    files
        .into_iter()
        .filter(|(_, matches)| matches.iter().any(|found| found.is("file")))
        .filter_map(|(file, matches)| {
            let facts = of_file(&matches, sources.get(&file)?);
            Some((file, facts))
        })
        .collect()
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

/// The text of `source` from byte `start` to byte `end`; the empty text
/// when the place is not in it.
fn slice(source: &str, start: u64, end: u64) -> &str {
    let at = |byte: u64| usize::try_from(byte).unwrap_or(usize::MAX);
    source.get(at(start)..at(end)).unwrap_or_default()
}

/// A skip's text as it is compared: each run of white space one space, and
/// an `ignore` without its reason.
fn skip_text(text: &str) -> String {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut out = String::new();
    let mut rest = flat.as_str();
    while let Some(at) = rest.find("ignore") {
        let (before, after) = rest.split_at(at + "ignore".len());
        out.push_str(before);
        let whole = !before
            .trim_end_matches("ignore")
            .ends_with(|c: char| c.is_alphanumeric() || c == '_');
        let reason = after.trim_start().strip_prefix('=').map(str::trim_start);
        rest = match reason.and_then(after_literal) {
            Some(rest) if whole => rest,
            Some(_) | None => after,
        };
    }
    out.push_str(rest);
    out
}

/// What follows the string literal that `text` opens with, plain or raw;
/// none when it opens with no literal, or with one that does not close.
fn after_literal(text: &str) -> Option<&str> {
    if let Some(raw) = text.strip_prefix('r') {
        let open = raw.trim_start_matches('#');
        let close = format!("\"{}", "#".repeat(raw.len() - open.len()));
        let body = open.strip_prefix('"')?;
        return body
            .find(&close)
            .and_then(|at| body.get(at + close.len()..));
    }
    let mut escaped = false;
    for (at, character) in text.strip_prefix('"')?.char_indices() {
        match character {
            '\\' if !escaped => escaped = true,
            '"' if !escaped => return text.get(at + 2..),
            _ => escaped = false,
        }
    }
    None
}

/// The text of each skip of `matches` whose item `holds`, sorted, each once.
fn skips_where(matches: &[Match], source: &str, holds: impl Fn((u64, u64)) -> bool) -> Vec<String> {
    let mut found: Vec<String> = matches
        .iter()
        .filter(|skip| skip.is("skip") || skip.is("skip-inner"))
        .filter(|skip| skip.item.is_some_and(&holds))
        .map(|skip| skip_text(slice(source, skip.start, skip.end)))
        .collect();
    found.sort();
    found.dedup();
    found
}

/// The oracles of `test`, and the guards of each that stands under any: a
/// skip is a guard when what it stands on holds the oracle and lies inside
/// the test.
fn oracles(matches: &[Match], source: &str, test: &Match) -> (usize, Vec<String>) {
    let own: Vec<&Match> = matches
        .iter()
        .filter(|oracle| oracle.is("oracle") || oracle.is("expected"))
        .filter(|oracle| test.holds(oracle.start, oracle.end))
        .collect();
    let mut guards: Vec<String> = own
        .iter()
        .map(|oracle| {
            skips_where(matches, source, |(from, to)| {
                let inside = test.holds(from, to) && (from, to) != (test.start, test.end);
                inside && from <= oracle.start && oracle.end <= to
            })
            .join(" ")
        })
        .filter(|guards| !guards.is_empty())
        .collect();
    guards.sort();
    (own.len(), guards)
}

/// The facts of one file, from its matches and its own text.
fn of_file(matches: &[Match], source: &str) -> Facts {
    let skips = |start: u64, end: u64| {
        skips_where(matches, source, |(from, to)| from <= start && end <= to)
    };
    let scopes = |inner: &Match| {
        let mut found: Vec<&Match> = matches
            .iter()
            .filter(|scope| scope.is("scope") && scope.holds(inner.start, inner.end))
            .collect();
        found.sort_by_key(|scope| scope.start);
        found
    };
    let mut tests: Vec<Test> = matches
        .iter()
        .filter(|found| found.is("test"))
        .map(|test| {
            let mut names: Vec<&str> = scopes(test)
                .iter()
                .map(|scope| scope.name.as_str())
                .collect();
            names.push(&test.name);
            let (oracles, guards) = oracles(matches, source, test);
            Test {
                name: names.join("::"),
                line: test.line,
                oracles,
                skips: skips(test.start, test.end),
                guards,
            }
        })
        .collect();
    tests.sort_by_key(|test| test.line);
    let mut declared: Vec<Declared> = matches
        .iter()
        .filter(|found| found.is("declared"))
        .map(|found| Declared {
            name: found.name.clone(),
            line: found.line,
            nested: matches
                .iter()
                .any(|deep| deep.is("deep") && (deep.start, deep.end) == (found.start, found.end)),
            path: matches
                .iter()
                .filter(|path| path.is("path") && path.item == Some((found.start, found.end)))
                .find_map(|path| path.value)
                .map(|(from, to)| slice(source, from, to).trim_matches('"').to_owned()),
            skips: skips(found.start, found.end),
        })
        .collect();
    declared.sort_by_key(|found| found.line);
    Facts { tests, declared }
}

#[cfg(test)]
mod tests;
